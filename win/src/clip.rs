//! Clipboard và các thao tác trên vùng chữ đang chọn.
use crate::{api::*, app, config::F, TAG};
use daukey_core::{charset::{convert, Case}, Action, Charset, Engine};
use alloc::{string::String, vec::Vec};

pub fn get() -> Option<String> {
    unsafe {
        if IsClipboardFormatAvailable(13) == 0 || OpenClipboard(0) == 0 { return None; }
        let h = GetClipboardData(13);
        let mut out = None;
        if h != 0 {
            let p = GlobalLock(h);
            if !p.is_null() {
                let max = GlobalSize(h) / 2;
                let mut n = 0;
                while n < max && *p.add(n) != 0 { n += 1; }
                out = Some(String::from_utf16_lossy(core::slice::from_raw_parts(p, n)));
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
        out
    }
}
pub fn set(s: &str) -> bool {
    let t = w(s);
    unsafe {
        if OpenClipboard(app(|a| a.hwnd).unwrap_or(0)) == 0 { return false; }
        EmptyClipboard();
        let h = GlobalAlloc(2, t.len() * 2);
        let p = GlobalLock(h) as *mut u16;
        let ok = !p.is_null();
        if ok {
            core::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len());
            GlobalUnlock(h);
            SetClipboardData(13, h);
        }
        CloseClipboard();
        ok
    }
}
/// Clipboard đang giữ thứ không phải chữ (ảnh, tệp): đừng đụng vào.
pub fn busy() -> bool { unsafe { IsClipboardFormatAvailable(13) == 0 && CountClipboardFormats() > 0 } }

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Convert, Upper, Lower, Strip, Retype }
pub struct Job { kind: Kind, seq: u32, tries: u32, old: Option<String> }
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
fn change(kind: Kind, t: &str) -> String {
    let u = Charset::Unicode;
    match kind {
        Kind::Upper => convert(t, Some(u), u, Case::Upper, false),
        Kind::Lower => convert(t, Some(u), u, Case::Lower, false),
        Kind::Strip => convert(t, Some(u), u, Case::Keep, true),
        Kind::Retype => app(|a| retype(t, a.cfg.options())).unwrap_or_default(),
        Kind::Convert => app(|a| tool(t, a.cfg.conv, a.cfg.on(F::StripConv))).unwrap_or_default(),
    }
}
/// Chuyển mã theo lựa chọn trong công cụ chuyển mã.
pub fn tool(t: &str, c: [usize; 3], strip: bool) -> String {
    let case = [Case::Keep, Case::Upper, Case::Lower, Case::Title, Case::Sentence][c[2]];
    let from = c[0].checked_sub(1).map(|i| Charset::ALL[i].0);
    convert(t, from, Charset::ALL[c[1]].0, case, strip)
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
        if let Some(t) = app(|a| a.clip_old.take()).flatten().flatten() { set(&t); }
        return;
    }
    let Some(Some((kind, copied, late))) = app(|a| a.job.as_mut().map(|j| {
        j.tries += 1;
        (j.kind, unsafe { GetClipboardSequenceNumber() } != j.seq, j.tries > 20)
    })) else { unsafe { KillTimer(hwnd, POLL); } return };
    if !copied && !late { return; }
    unsafe { KillTimer(hwnd, POLL); }
    let old = app(|a| a.job.take()).flatten().and_then(|j| j.old);
    let Some(t) = get().filter(|t| !t.is_empty()) else { unsafe { MessageBeep(0x30); } return };
    if copied {
        set(&change(kind, &t));
        ctrl(0x56);
        app(|a| a.clip_old = Some(old));
        unsafe { SetTimer(hwnd, RESTORE, 600, 0); }
    } else if kind == Kind::Convert {
        // Không có vùng chọn: đổi ngay nội dung clipboard.
        set(&change(kind, &t));
        unsafe { MessageBeep(0x40); }
    } else { unsafe { MessageBeep(0x30); } }
}
