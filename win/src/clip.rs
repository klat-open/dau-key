//! Clipboard và các thao tác trên vùng chữ đang chọn.
use crate::{api::*, app, config::F, typing::typing, TAG};
use daukey_core::{charset::{byte_char, char_byte, convert, Case}, rtf::convert_rtf, Action, Charset, Engine};
use alloc::{string::String, vec::Vec};

/// Nội dung clipboard: chữ và, nếu có, bản có định dạng.
#[derive(Clone, Default)]
pub struct Data { pub text: String, pub rtf: Option<String> }

fn rtf_format() -> u32 { unsafe { RegisterClipboardFormatW(w("Rich Text Format").as_ptr()) } }
pub fn get() -> Option<Data> {
    unsafe {
        if IsClipboardFormatAvailable(13) == 0 || OpenClipboard(0) == 0 { return None; }
        let bytes = |f: u32| {
            let h = GetClipboardData(f);
            let p = if h != 0 { GlobalLock(h) as *const u8 } else { core::ptr::null() };
            if p.is_null() { return None; }
            let v = core::slice::from_raw_parts(p, GlobalSize(h)).to_vec();
            GlobalUnlock(h);
            Some(v)
        };
        let out = bytes(13).map(|v| Data {
            text: from_w(&v.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
            // RTF là ASCII; byte lạ được giữ như ký tự Windows-1252.
            rtf: bytes(rtf_format()).map(|v| v.iter().take_while(|&&b| b != 0).map(|&b| byte_char(b)).collect()),
        });
        CloseClipboard();
        out
    }
}
pub fn set_text(owner: H, s: &str) -> bool { put_on(owner, &Data { text: s.into(), rtf: None }) }
pub fn set(d: &Data) -> bool { put_on(app(|a| a.hwnd).unwrap_or(0), d) }
/// `owner`: cửa sổ của chính luồng đang gọi.
fn put_on(owner: H, d: &Data) -> bool {
    let text: Vec<u8> = w(&d.text).iter().flat_map(|u| u.to_le_bytes()).collect();
    let rtf = d.rtf.as_ref().map(|r| r.chars().map(|c| char_byte(c).unwrap_or(b'?')).chain(Some(0)).collect::<Vec<u8>>());
    unsafe {
        if OpenClipboard(owner) == 0 { return false; }
        EmptyClipboard();
        let put = |f: u32, v: &[u8]| {
            let h = GlobalAlloc(2, v.len());
            let p = GlobalLock(h) as *mut u8;
            if p.is_null() { return false; }
            core::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
            GlobalUnlock(h);
            SetClipboardData(f, h) != 0
        };
        let ok = put(13, &text);
        if let Some(r) = rtf { put(rtf_format(), &r); }
        CloseClipboard();
        ok
    }
}
/// Clipboard đang giữ thứ không phải chữ (ảnh, tệp): đừng đụng vào.
pub fn busy() -> bool { unsafe { IsClipboardFormatAvailable(13) == 0 && CountClipboardFormats() > 0 } }

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Convert, Upper, Lower, Strip, Retype }
pub struct Job { kind: Kind, seq: u32, tries: u32, old: Option<Data> }
const POLL: usize = 2;
pub const RESTORE: usize = 3;

/// Nhả các phím bổ trợ đang giữ, để phím gửi đi không thành tổ hợp khác.
pub fn release_mods(v: &mut Vec<INPUT>) {
    for vk in [0xA0u16, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C] {
        if unsafe { GetAsyncKeyState(vk as i32) } < 0 { v.push(key_input(vk, 0, if matches!(vk, 0xA3 | 0xA5 | 0x5B | 0x5C) { 3 } else { 2 }, TAG)); }
    }
}
fn ctrl(key: u16) {
    let mut v = Vec::new();
    release_mods(&mut v);
    v.push(key_input(0x11, 0, 0, TAG));
    tap(&mut v, key, TAG);
    v.push(key_input(0x11, 0, 2, TAG));
    send(&v);
}

/// Chép vùng chọn, đổi rồi dán lại. Kết quả của lệnh chép được chờ bằng bộ đếm giờ.
pub fn start(kind: Kind) {
    if busy() && kind != Kind::Convert { unsafe { MessageBeep(0x30); } return; }
    let old = get();
    let seq = unsafe { GetClipboardSequenceNumber() };
    if let Some(h) = app(|a| { a.job = Some(Job { kind, seq, tries: 0, old }); a.hwnd }) {
        ctrl(0x43);
        unsafe { SetTimer(h, POLL, 40, 0); }
    }
}
fn change(kind: Kind, d: &Data) -> Data {
    let u = Charset::Unicode;
    let both = |case, strip| Data { text: convert(&d.text, Some(u), u, case, strip), rtf: d.rtf.as_ref().and_then(|r| convert_rtf(r, Some(u), u, case, strip)) };
    match kind {
        Kind::Upper => both(Case::Upper, false),
        Kind::Lower => both(Case::Lower, false),
        Kind::Strip => both(Case::Keep, true),
        Kind::Retype => Data { text: typing(|t| t.eng.opt.clone()).map(|o| retype(&d.text, o)).unwrap_or_default(), rtf: None },
        Kind::Convert => app(|a| tool(d, a.cfg.conv, a.cfg.on(F::StripConv))).unwrap_or_default(),
    }
}
/// Chuyển mã theo lựa chọn trong công cụ chuyển mã, giữ định dạng nếu có.
pub fn tool(d: &Data, c: [usize; 3], strip: bool) -> Data {
    let case = [Case::Keep, Case::Upper, Case::Lower, Case::Title, Case::Sentence][c[2]];
    let from = c[0].checked_sub(1).map(|i| Charset::ALL[i].0);
    let to = Charset::ALL[c[1]].0;
    Data { text: convert(&d.text, from, to, case, strip), rtf: d.rtf.as_ref().and_then(|r| convert_rtf(r, from, to, case, strip)) }
}
/// Chữ gõ nhầm khi đang ở chế độ tiếng Anh: gõ lại từng phím qua lõi.
fn retype(t: &str, mut o: daukey_core::Options) -> String {
    o.vietnamese = true;
    o.macros = false;
    let mut e = Engine::new(o);
    let mut out: Vec<char> = Vec::new();
    for c in t.chars() {
        let (act, brk) = if c.is_alphanumeric() { (e.key(c), false) }
            else if let Some(a) = e.punct(c) { (a, false) } else { (e.word_break(c), true) };
        match act {
            Action::Pass => out.push(c),
            Action::Replace { del, ins } => { out.truncate(out.len().saturating_sub(del)); out.extend(ins.chars()); if brk { out.push(c); } }
        }
    }
    if let Action::Replace { del, ins } = e.word_break('\t') { out.truncate(out.len().saturating_sub(del)); out.extend(ins.chars()); }
    out.into_iter().collect()
}

pub fn timer(hwnd: H, id: usize) {
    if id == RESTORE {
        unsafe { KillTimer(hwnd, RESTORE); }
        if let Some(t) = typing(|t| t.clip_old.take()).flatten().flatten() { set(&t); }
        return;
    }
    let Some(Some((kind, copied, late))) = app(|a| a.job.as_mut().map(|j| {
        j.tries += 1;
        (j.kind, unsafe { GetClipboardSequenceNumber() } != j.seq, j.tries > 20)
    })) else { unsafe { KillTimer(hwnd, POLL); } return };
    if !copied && !late { return; }
    unsafe { KillTimer(hwnd, POLL); }
    let old = app(|a| a.job.take()).flatten().and_then(|j| j.old);
    let Some(t) = get().filter(|t| !t.text.is_empty()) else { unsafe { MessageBeep(0x30); } return };
    if copied {
        set(&change(kind, &t));
        ctrl(0x56);
        typing(|t| t.clip_old = Some(old));
        unsafe { SetTimer(hwnd, RESTORE, 600, 0); }
    } else if kind == Kind::Convert {
        // Không có vùng chọn: đổi ngay nội dung clipboard.
        set(&change(kind, &t));
        unsafe { MessageBeep(0x40); }
    } else { unsafe { MessageBeep(0x30); } }
}
