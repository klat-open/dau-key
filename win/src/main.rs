#![windows_subsystem = "windows"]
//! Dấu Key cho Windows: hook bàn phím và SendInput.
//!
//! Không dùng thư viện chuẩn của Rust: thư viện đó đòi Windows 10 trở lên
//! và làm tệp chạy lớn hơn nhiều.
#![no_std]
#![no_main]
extern crate alloc;
mod api;
mod clip;
mod config;
mod panel;
mod theme;
mod rivals;
mod rt;
use api::*;
use daukey_core::{hotkeys::{self, Hotkey}, Action, Charset, Engine, Method};
use config::{name, Config, Rule, F, OFF, SUGGEST_FIX};
use alloc::{format, string::String, vec::Vec};
use core::cell::RefCell;

/// Đánh dấu phím do chính bộ gõ gửi, để hook bỏ qua.
pub const TAG: usize = 0x4247_5456;
const WM_TRAY: u32 = 0x8001;
/// Chạy chức năng `w` ngoài hook, vì Windows gỡ hook xử lý chậm.
const WM_ACTION: u32 = 0x8002;
/// Phím tắt vừa ghi được: `w` = chức năng, `l` = mods << 8 | key.
const WM_CAPTURED: u32 = 0x8003;
const WM_TRAY_ICON: u32 = 0x8004;
/// Tham số khi tự khởi động cùng Windows: không hiện bảng điều khiển.
const QUIET: &str = "/khay";
/// Tham số khi thay bản đang chạy (chạy lại với quyền quản trị).
const REPLACE: &str = "/thay";

pub struct App { taskbar: u32, eng: Engine, cfg: Config, hwnd: H, fg: H, exe: String, rule: Rule, viet: bool, plain: bool, chord: u8, capture: Option<usize>,
    /// Chế độ Anh/Việt đã nhớ cho từng ứng dụng.
    modes: Vec<(String, bool)>, job: Option<clip::Job>, clip_old: Option<Option<clip::Data>>, icons: [H; 2], hooks: [H; 2] }
/// Chỉ luồng chính chạm vào: hook và cửa sổ đều được gọi trên luồng này.
struct Main(RefCell<Option<App>>);
unsafe impl Sync for Main {}
static APP: Main = Main(RefCell::new(None));
pub fn app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.0.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))
}
fn down(vk: i32) -> bool { unsafe { GetAsyncKeyState(vk) < 0 } }

fn mod_of(vk: u32) -> Option<u8> {
    Some(match vk {
        0x11 | 0xA2 | 0xA3 => hotkeys::CTRL, 0x10 | 0xA0 | 0xA1 => hotkeys::SHIFT,
        0x12 | 0xA4 | 0xA5 => hotkeys::ALT, 0x5B | 0x5C => hotkeys::WIN, _ => return None,
    })
}

/// Tên tệp chạy của cửa sổ. Ứng dụng Windows Store nằm trong khung chung nên phải tìm cửa sổ con của tiến trình khác.
pub fn exe_of(hwnd: H) -> String {
    unsafe extern "system" fn other(h: H, l: isize) -> i32 {
        let p = &mut *(l as *mut (u32, H));
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid != p.0 { p.1 = h; return 0; }
        1
    }
    let e = process_of(hwnd);
    if e != "applicationframehost.exe" { return e; }
    let mut found = (0, 0);
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut found.0);
        EnumChildWindows(hwnd, other, &mut found as *mut _ as isize);
    }
    if found.1 != 0 { process_of(found.1) } else { e }
}
fn process_of(hwnd: H) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let h = OpenProcess(0x1000, 0, pid);
        if h == 0 { return String::new(); }
        let mut buf = [0u16; 520];
        let mut n = 520;
        QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(h);
        from_w(&buf).rsplit('\\').next().unwrap_or("").to_lowercase()
    }
}

/// Gửi một lần duy nhất, để phím người dùng gõ tiếp không chen vào giữa.
fn deliver(del: usize, ins: &str, suggest: bool, paste: bool, after: Option<(u16, u16, u32)>) {
    let mut v = Vec::with_capacity(del * 2 + ins.len() * 2 + 4);
    let mut del = del;
    let unit = |v: &mut Vec<INPUT>, u: u16| {
        v.push(key_input(0, u, 4, TAG));
        v.push(key_input(0, u, 6, TAG));
    };
    if suggest && del > 0 {
        // Ký tự tạm thay thế phần gợi ý đang bôi đen, rồi bị xóa cùng các ký tự cũ.
        unit(&mut v, 0x202F);
        del += 1;
    }
    for _ in 0..del { tap(&mut v, 8, TAG); }
    if paste {
        // Shift+Insert dán được cả trong cửa sổ dòng lệnh.
        clip::release_mods(&mut v);
        v.push(key_input(0x10, 0, 0, TAG));
        v.push(key_input(0x2D, 0, 1, TAG));
        v.push(key_input(0x2D, 0, 3, TAG));
        v.push(key_input(0x10, 0, 2, TAG));
    } else {
        for u in ins.encode_utf16() { if u == 10 { tap(&mut v, 13, TAG) } else { unit(&mut v, u) } }
    }
    if let Some((vk, scan, ext)) = after {
        v.push(key_input(vk, scan, ext, TAG));
        v.push(key_input(vk, scan, ext | 2, TAG));
    }
    send(&v);
}

impl App {
    /// true: nuốt phím gốc.
    fn on_key(&mut self, k: &KBDLL) -> bool {
        let vk = k.vk;
        let mut mods = 0;
        for (v, m) in [(0x11, hotkeys::CTRL), (0x10, hotkeys::SHIFT), (0x12, hotkeys::ALT), (0x5B, hotkeys::WIN), (0x5C, hotkeys::WIN)] {
            if down(v) { mods |= m; }
        }
        // Phím bổ trợ: nhớ tổ hợp lớn nhất, chỉ kích hoạt khi nhả ra mà chưa bấm phím khác.
        if let Some(m) = mod_of(vk) { self.chord = mods | m; return false; }
        if vk == 0x14 { return false; }
        self.chord = 0;
        let hk = Hotkey { mods, key: vk as u8 };
        if let Some(i) = self.capture {
            // Esc: hủy. Delete: bỏ phím tắt.
            let l = match (vk, mods) { (0x1B, 0) => -1, (0x2E, 0) => 0, _ => (mods as isize) << 8 | vk as isize };
            self.captured(i, l);
            return true;
        }
        if let Some(i) = self.cfg.keys.find(hk) { self.post(WM_ACTION, i, 0); return true; }
        self.focus();
        if self.rule.v[0] == OFF || self.plain { return false; }
        if down(0x11) || down(0x12) || down(0x5B) || down(0x5C) { self.eng.reset(); return false; }
        let shift = down(0x10);
        let mut brk = false;
        let act = match vk {
            0x41..=0x5A => {
                let caps = unsafe { GetKeyState(0x14) } & 1 != 0;
                let c = vk as u8 as char;
                self.eng.key(if shift ^ caps { c } else { c.to_ascii_lowercase() })
            }
            0x30..=0x39 if !shift => self.eng.key(vk as u8 as char),
            8 => self.eng.backspace(),
            _ if punct(vk, shift).is_some() => {
                let c = punct(vk, shift).unwrap_or(' ');
                match self.eng.punct(c) { Some(a) => a, None => { brk = true; self.eng.word_break(c) } }
            }
            _ => { self.eng.reset(); return false; }
        };
        if brk && self.eng.misspelt && self.cfg.on(F::BeepBad) { unsafe { MessageBeep(0x30); } }
        match act {
            Action::Pass => false,
            Action::Replace { del, ins } => {
                let after = brk.then_some((vk as u16, k.scan as u16, k.flags & 1));
                let clip = match self.rule.v[3] { 0 => self.cfg.on(F::Clip), s => s == 3 };
                let paste = clip && !ins.is_empty() && self.paste(&ins);
                deliver(del, &ins, self.rule.v[3] == SUGGEST_FIX, paste, after);
                true
            }
        }
    }

    fn on_mod_up(&mut self) {
        let hk = Hotkey { mods: core::mem::take(&mut self.chord), key: 0 };
        if hk.mods == 0 { return; }
        if let Some(i) = self.capture {
            if hk.usable() { self.captured(i, (hk.mods as isize) << 8); }
        } else if let Some(i) = self.cfg.keys.find(hk) { self.post(WM_ACTION, i, 0); }
    }
    fn captured(&mut self, i: usize, l: isize) { self.capture = None; self.post(WM_CAPTURED, i, l); }
    fn post(&self, m: u32, w: usize, l: isize) { unsafe { PostMessageW(self.hwnd, m, w, l); } }

    /// Cửa sổ đang gõ đã đổi: đọc lại hồ sơ ứng dụng.
    fn focus(&mut self) {
        let fg = unsafe { GetForegroundWindow() };
        if fg == self.fg { return; }
        let mut b = [0u16; 64];
        unsafe { GetClassNameW(fg, b.as_mut_ptr(), 64); }
        // Bấm vào khay hệ thống không tính là đổi ứng dụng.
        if matches!(from_w(&b).as_str(), "Shell_TrayWnd" | "NotifyIconOverflowWindow" | "TopLevelWindowForOverflowXamlIsland" | "DauKey") { return; }
        self.fg = fg;
        self.eng.reset();
        self.exe = exe_of(fg);
        let old = self.viet;
        self.profile();
        if self.viet != old { self.post(WM_TRAY_ICON, 0, 0); }
    }
    /// Tính lại tùy chọn cho ứng dụng đang gõ.
    fn profile(&mut self) {
        self.rule = self.cfg.rule(&self.exe);
        let own = match self.rule.v[0] { 1 => Some(true), 2 => Some(false), _ => None };
        self.viet = self.cfg.on(F::Viet);
        if own.is_some() || self.cfg.on(F::PerApp) {
            self.viet = self.modes.iter().find(|m| m.0 == self.exe).map(|m| m.1).or(own).unwrap_or(self.viet);
        }
        self.eng.opt = self.cfg.options(&self.rule);
        self.eng.opt.vietnamese = self.viet;
    }
    /// Đặt `ins` vào clipboard để dán. false: clipboard đang giữ ảnh hoặc tệp, hãy gửi như thường.
    fn paste(&mut self, ins: &str) -> bool {
        if self.clip_old.is_none() {
            if clip::busy() { return false; }
            self.clip_old = Some(clip::get());
        }
        if !clip::set_text(&ins.replace('\n', "\r\n")) { return false; }
        unsafe { SetTimer(self.hwnd, clip::RESTORE, 600, 0); }
        true
    }

    /// Áp dụng và lưu cấu hình vừa đổi.
    pub fn apply(&mut self) {
        self.eng.reset();
        self.profile();
        self.eng.keep = self.cfg.keep.clone();
        self.eng.extra = self.cfg.extra();
        self.cfg.save();
        self.tray(1);
    }
    fn flip(&mut self, f: F) { self.cfg.set(f, !self.cfg.on(f)); self.apply(); }
    /// Đổi Anh/Việt. Ứng dụng có chế độ riêng thì không ảnh hưởng tới ứng dụng khác.
    fn toggle(&mut self) {
        let on = !self.viet;
        let own = matches!(self.rule.v[0], 1 | 2);
        if own || self.cfg.on(F::PerApp) {
            let exe = self.exe.clone();
            self.modes.retain(|m| m.0 != exe);
            self.modes.push((exe, on));
        }
        if !own { self.cfg.set(F::Viet, on); }
        if self.cfg.on(F::Beep) { unsafe { MessageBeep(if on { 0x40 } else { 0 }); } }
        self.apply();
    }
    fn restore_word(&mut self) {
        if let Action::Replace { del, ins } = self.eng.restore_raw() {
            let mut v = Vec::new();
            clip::release_mods(&mut v);
            if !v.is_empty() { send(&v); }
            deliver(del, &ins, false, false, None);
        }
    }

    fn tray(&self, op: u32) {
        unsafe {
            let mut d: NOTIFYICONDATA = core::mem::zeroed();
            d.size = core::mem::size_of::<NOTIFYICONDATA>() as u32;
            d.hwnd = self.hwnd;
            d.id = 1;
            d.flags = 7;
            d.msg = WM_TRAY;
            let vi = self.viet;
            d.icon = self.icons[vi as usize];
            let tip = w(match (vi, self.cfg.on(F::English)) {
                (true, false) => "Dấu Key: tiếng Việt", (false, false) => "Dấu Key: tiếng Anh", (true, true) => "Dấu Key: Vietnamese", _ => "Dấu Key: English" });
            d.tip[..tip.len()].copy_from_slice(&tip);
            Shell_NotifyIconW(op, &mut d);
        }
    }

    /// Windows có thể gỡ hook mà không báo, nên cài lại định kỳ.
    fn rehook(&mut self) {
        unsafe {
            for h in self.hooks { if h != 0 { UnhookWindowsHookEx(h); } }
            let m = GetModuleHandleW(core::ptr::null());
            self.hooks = [SetWindowsHookExW(13, kbd, m, 0), SetWindowsHookExW(14, mouse, m, 0)];
        }
    }
}

unsafe extern "system" fn kbd(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 {
        let k = *(lp as *const KBDLL);
        if k.extra != TAG {
            if wp == 0x100 || wp == 0x104 {
                if app(|a| a.on_key(&k)) == Some(true) { return 1; }
            } else if mod_of(k.vk).is_some() { app(|a| a.on_mod_up()); }
        }
    }
    CallNextHookEx(0, code, wp, lp)
}
/// Ký tự của phím dấu câu, theo bàn phím US.
fn punct(vk: u32, shift: bool) -> Option<char> {
    let two = |a, b| Some(if shift { b } else { a });
    match vk {
        0x20 => Some(' '), 0x0D => Some('\n'), 0x09 => Some('\t'),
        0x30..=0x39 => ")!@#$%^&*(".chars().nth(vk as usize - 0x30),
        0x60..=0x69 => char::from_digit(vk - 0x60, 10),
        0x6A => Some('*'), 0x6B => Some('+'), 0x6C => Some(','), 0x6D => Some('-'), 0x6E => Some('.'), 0x6F => Some('/'),
        0xBA => two(';', ':'), 0xBB => two('=', '+'), 0xBC => two(',', '<'), 0xBD => two('-', '_'), 0xBE => two('.', '>'), 0xBF => two('/', '?'),
        0xC0 => two('`', '~'), 0xDB => two('[', '{'), 0xDC | 0xE2 => two('\\', '|'), 0xDD => two(']', '}'), 0xDE => two('\'', '"'),
        _ => None,
    }
}

/// Trang của bảng điều khiển ứng với một chức năng.
pub fn act_page(i: usize) -> usize { match i { 4 => panel::PAGE_MACROS, 6 => panel::PAGE_CONVERT, _ => 0 } }
/// Chức năng theo thứ tự trong `ACTIONS`.
fn act(i: usize) {
    match i {
        4..=6 => return panel::open_for(i),
        7 => return clip::start(clip::Kind::Convert),
        14 => return clip::start(clip::Kind::Upper),
        15 => return clip::start(clip::Kind::Lower),
        16 => return clip::start(clip::Kind::Strip),
        17 => return clip::start(clip::Kind::Retype),
        _ => {}
    }
    app(|a| match i {
        0 => a.toggle(),
        1 => {
            let n = Method::LIST.iter().position(|m| m.0 == a.cfg.method).unwrap_or(0);
            a.cfg.method = Method::LIST[(n + 1) % Method::LIST.len()].0;
            a.apply();
        }
        2 => a.flip(F::Macros),
        3 => {
            a.focus();
            let exe = a.exe.clone();
            if exe.is_empty() { return; }
            let mut r = Rule { exe, v: a.rule.v };
            r.v[0] = if r.v[0] == OFF { 0 } else { OFF };
            a.cfg.set_rule(r);
            a.apply();
        }
        8 => a.restore_word(),
        9 => {
            let n = Charset::ALL.iter().position(|c| c.0 == a.cfg.charset).unwrap_or(0);
            a.cfg.charset = Charset::ALL[(n + 1) % Charset::ALL.len()].0;
            a.apply();
        }
        10..=12 => { a.cfg.charset = [Charset::Unicode, Charset::Tcvn3, Charset::Vni][i - 10]; a.apply(); }
        13 => a.flip(F::Shorthand),
        _ => {}
    });
    if i != 8 { panel::changed(); }
}

unsafe extern "system" fn mouse(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 && matches!(wp, 0x201 | 0x204 | 0x207) { app(|a| { a.eng.reset(); a.chord = 0; }); }
    CallNextHookEx(0, code, wp, lp)
}

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
fn run_key<R>(f: impl FnOnce(H, W) -> R) -> R {
    unsafe {
        let mut k = 0;
        RegCreateKeyExW(0x8000_0001u32 as i32 as isize, w(RUN).as_ptr(), 0, core::ptr::null(), 0, 0x2001F, 0, &mut k, core::ptr::null_mut());
        let r = f(k, w("DauKey").as_ptr());
        RegCloseKey(k);
        r
    }
}
pub fn autostart() -> bool {
    run_key(|k, n| unsafe { RegQueryValueExW(k, n, 0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == 0 })
}
pub fn set_autostart(on: bool) {
    run_key(|k, n| unsafe {
        if on {
            let p = w(&format!("\"{}\" {QUIET}", rt::exe_path()));
            RegSetValueExW(k, n, 0, 1, p.as_ptr() as *const u8, p.len() as u32 * 2);
        } else { RegDeleteValueW(k, n); }
    });
}

pub fn restart_as_admin() {
    // Người dùng có thể từ chối hộp thoại của Windows: khi đó bản này chạy tiếp.
    if rt::open("runas", &rt::exe_path(), REPLACE) { unsafe { PostQuitMessage(0) } }
}

fn menu(hwnd: H) {
    let Some((flags, viet, method, cs, keys)) = app(|a| (a.cfg.flags, a.viet, a.cfg.method, a.cfg.charset, a.cfg.keys)) else { return };
    let on = |f: F| if flags[f as usize] { 8 } else { 0 };
    let t = |vi: &'static str, en: &'static str| if flags[F::English as usize] { en } else { vi };
    let hk = |s: &str, i: usize| keys.get(i).map_or(s.into(), |h| format!("{s}\t{h}"));
    let id = unsafe {
        let add = |m: H, f: u32, id: usize, t: &str| { AppendMenuW(m, f, id, w(t).as_ptr()); };
        let m = CreatePopupMenu();
        let (ms, cset) = (CreatePopupMenu(), CreatePopupMenu());
        add(m, 0, 11, &hk(t("Bảng điều khiển...", "Control panel..."), 5));
        AppendMenuW(m, 0x800, 0, core::ptr::null());
        add(m, if viet { 8 } else { 0 }, 1, &hk(t("Gõ tiếng Việt", "Type Vietnamese"), 0));
        for (i, x) in Method::LIST.iter().enumerate() { add(ms, if x.0 == method { 8 } else { 0 }, 100 + i, name(x.2, flags[F::English as usize])); }
        for (i, x) in Charset::ALL.iter().enumerate() { add(cset, if x.0 == cs { 8 } else { 0 }, 200 + i, &name(x.2, flags[F::English as usize]).replace('&', "&&")); }
        add(m, 0x10, ms as usize, t("Kiểu gõ", "Input method"));
        add(m, 0x10, cset as usize, t("Bảng mã", "Charset"));
        AppendMenuW(m, 0x800, 0, core::ptr::null());
        add(m, on(F::Macros), 2, &hk(t("Gõ tắt", "Macros"), 2));
        add(m, on(F::Shorthand), 3, &hk(t("Tốc ký", "Shorthand"), 13));
        add(m, 0, 4, &hk(t("Bảng gõ tắt...", "Macro table..."), 4));
        add(m, 0, 5, &hk(t("Chuyển mã...", "Converter..."), 6));
        AppendMenuW(m, 0x800, 0, core::ptr::null());
        add(m, if autostart() { 8 } else { 0 }, 6, t("Khởi động cùng Windows", "Start with Windows"));
        add(m, 0, 8, t("English interface", "Giao diện tiếng Việt"));
        add(m, 0, 7, t("Thoát", "Exit"));
        SetMenuDefaultItem(m, 0, 1);
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(m, 0x100, p.x, p.y, 0, hwnd, core::ptr::null());
        DestroyMenu(m);
        id as usize
    };
    match id {
        1 => act(0), 2 => act(2), 3 => act(13), 4 => act(4), 5 => act(6), 11 => act(5),
        6 => { set_autostart(!autostart()); panel::changed(); }
        7 => unsafe { PostQuitMessage(0) },
        8 => panel::switch_language(),
        100..=199 => { app(|a| { a.cfg.method = Method::LIST[id - 100].0; a.apply(); }); panel::changed(); }
        200..=299 => { app(|a| { a.cfg.charset = Charset::ALL[id - 200].0; a.apply(); }); panel::changed(); }
        _ => {}
    }
}

unsafe extern "system" fn wndproc(h: H, m: u32, wp: usize, lp: isize) -> isize {
    match m {
        WM_TRAY => match lp as u32 & 0xFFFF {
            0x202 => act(0),
            // Bấm đúp: hai lần nhả chuột đã đổi chế độ đi rồi về, nên chỉ cần mở bảng.
            0x203 => panel::open(0),
            0x205 => menu(h),
            _ => {}
        },
        WM_ACTION => act(wp),
        WM_CAPTURED => panel::finish_capture(wp, lp),
        WM_TRAY_ICON => { app(|a| a.tray(1)); panel::changed(); }
        0x113 if wp == 1 => { app(|a| a.rehook()); }
        0x113 => clip::timer(h, wp),
        0x10 => PostQuitMessage(0), // bộ cài yêu cầu thoát
        // Explorer vừa khởi động lại: đặt lại biểu tượng.
        _ if m >= 0xC000 && app(|a| a.hwnd == h && a.taskbar == m) == Some(true) => { app(|a| a.tray(0)); }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}

/// Biểu tượng nhúng trong tệp chạy, lấy đúng cỡ khay hệ thống theo độ phân giải màn hình.
fn icon(id: usize) -> H {
    unsafe {
        let s = GetSystemMetrics(49);
        LoadImageW(GetModuleHandleW(core::ptr::null()), id, 1, s, s, 0)
    }
}

unsafe extern "system" fn on_focus(_: H, _: u32, _: H, _: i32, _: i32, _: u32, _: u32) { app(|a| a.focus()); }

fn run() {
    unsafe {
        let line = GetCommandLineW();
        let args = from_w(core::slice::from_raw_parts(line, (0..32768).take_while(|&i| *line.add(i) != 0).count()));
        let args = args.rsplit('"').next().unwrap_or("").rsplit(' ').next().unwrap_or("");
        let mut mutex = CreateMutexW(0, 0, w("DauKey").as_ptr());
        for _ in 0..50 {
            if GetLastError() != 183 || args != REPLACE { break; }
            CloseHandle(mutex);
            Sleep(100);
            mutex = CreateMutexW(0, 0, w("DauKey").as_ptr());
        }
        if GetLastError() == 183 {
            // Đã chạy: mở bảng điều khiển của bản đang chạy.
            let h = FindWindowW(w("DauKey").as_ptr(), w("DauKey").as_ptr());
            if h != 0 { AllowSetForegroundWindow(u32::MAX); PostMessageW(h, WM_ACTION, 5, 0); }
            return;
        }
        if !rivals::resolve(Config::load().on(F::English)) { return; }
        let inst = GetModuleHandleW(core::ptr::null());
        let class = w("DauKey");
        let wc = WNDCLASS { style: 0, proc_: wndproc, ce: 0, we: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), bg: 16, menu: core::ptr::null(), name: class.as_ptr() };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, 0, 0, inst, 0);
        let cfg = Config::load();
        if cfg.on(F::Admin) && args != REPLACE && IsUserAnAdmin() == 0 {
            // Bản mới chờ bản này nhả khóa. Người dùng từ chối thì chạy với quyền thường.
            if rt::open("runas", &rt::exe_path(), REPLACE) { return; }
        }
        theme::menus(cfg.theme);
        let mut eng = Engine::new(cfg.options(&Rule::default()));
        eng.table = cfg.macros();
        eng.extra = cfg.extra();
        eng.keep = cfg.keep.clone();
        let greet = args != QUIET && (cfg.first_run || cfg.on(F::ShowPanel));
        let mut a = App { taskbar: RegisterWindowMessageW(w("TaskbarCreated").as_ptr()), eng, cfg, hwnd, fg: 0, exe: String::new(), rule: Rule::default(), viet: true, plain: false,
            chord: 0, capture: None, modes: Vec::new(), job: None, clip_old: None, icons: [icon(2), icon(3)], hooks: [0; 2] };
        a.profile();
        a.rehook();
        a.tray(0);
        *APP.0.borrow_mut() = Some(a);
        SetTimer(hwnd, 1, 30_000, 0);
        SetWinEventHook(3, 3, 0, on_focus, 0, 0, 0);
        if greet { panel::open(0); }
        let mut m: MSG = core::mem::zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            let p = panel::hwnd();
            if p != 0 && IsDialogMessageW(p, &m) != 0 { continue; }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        panel::flush();
        app(|a| { a.tray(2); for h in a.hooks { UnhookWindowsHookEx(h); } });
    }
}

/// Điểm vào của tệp chạy (thay cho phần khởi động của thư viện C).
#[no_mangle]
pub unsafe extern "C" fn mainCRTStartup() -> ! {
    run();
    ExitProcess(0)
}

// Thư viện `alloc` dựng sẵn tham chiếu các tên này; với panic = "abort" chúng không bao giờ được gọi.
#[no_mangle] pub extern "C" fn rust_eh_personality() {}
#[no_mangle] pub extern "C" fn _Unwind_Resume() -> ! { unsafe { ExitProcess(102) } }
