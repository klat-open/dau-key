//! Luồng phím: hook bàn phím, bộ xử lý tiếng Việt và SendInput.
//!
//! Windows bắt mọi phím của cả máy chờ hook trả lời, nên luồng này chỉ làm việc ngắn:
//! không đọc ghi tệp, không vẽ, không tạo cửa sổ hiện ra màn hình, không gọi vào giao diện.
//! Chuột không dùng hook mà nhận tin qua Raw Input: Windows gửi tin rồi đi tiếp, không phải chờ.
use crate::{api::*, clip, config::{Config, Rule, ENGLISH, F, OFF, SUGGEST_FIX}, TAG, WM_ACTION, WM_CAPTURED, WM_RESTORE, WM_TOGGLED, WM_TRAY_ICON};
use daukey_core::{hotkeys::{self, Hotkey}, Action, Engine, MacroTable};
use alloc::{string::String, vec::Vec};
use core::{cell::UnsafeCell, sync::atomic::{AtomicU32, Ordering::SeqCst}};

const WM_RESTORE_WORD: u32 = 0x8020;

pub struct Typing {
    pub eng: Engine, cfg: Config, fg: H, exe: String, rule: Rule, pub viet: bool, chord: u8,
    /// Ô đang nhập không phải tiếng Việt: để phím đi thẳng.
    pub plain: bool,
    /// Chức năng đang chờ phím tắt mới.
    pub capture: Option<usize>,
    /// Chế độ Anh/Việt đã nhớ cho từng ứng dụng.
    modes: Vec<(String, bool)>,
    pub clip_old: Option<Option<clip::Data>>,
    /// Cửa sổ của giao diện và của luồng phím.
    ui: H, win: H, hook: H,
}
struct Shared { lock: UnsafeCell<usize>, owner: AtomicU32, v: UnsafeCell<Option<Typing>> }
unsafe impl Sync for Shared {}
static KEYS: Shared = Shared { lock: UnsafeCell::new(0), owner: AtomicU32::new(0), v: UnsafeCell::new(None) };

/// Dùng chung giữa hai luồng. Bên trong `f` chỉ được chép giá trị: hook có thể đang chờ.
/// Luồng giao diện không được gọi SendInput hay SendMessage trong `f`, vì hai luồng sẽ chờ nhau.
pub fn typing<R>(f: impl FnOnce(&mut Typing) -> R) -> Option<R> {
    unsafe {
        let me = GetCurrentThreadId();
        if KEYS.owner.load(SeqCst) == me { return None; }
        AcquireSRWLockExclusive(KEYS.lock.get());
        KEYS.owner.store(me, SeqCst);
        let r = (*KEYS.v.get()).as_mut().map(f);
        KEYS.owner.store(0, SeqCst);
        ReleaseSRWLockExclusive(KEYS.lock.get());
        r
    }
}
/// Chuyển cấu hình mới sang luồng phím. Phần nặng làm trước khi khóa, bản cũ hủy sau khi mở khóa.
pub fn update(cfg: &Config) {
    let mut new = (cfg.clone(), cfg.extra(), cfg.keep.clone());
    typing(|t| {
        core::mem::swap(&mut t.cfg, &mut new.0);
        core::mem::swap(&mut t.eng.extra, &mut new.1);
        core::mem::swap(&mut t.eng.keep, &mut new.2);
        t.eng.reset();
        t.profile();
    });
}
pub fn set_table(mut m: MacroTable) { typing(|t| core::mem::swap(&mut t.eng.table, &mut m)); }
/// Gửi phím nên phải chạy trên luồng phím.
pub fn restore_word() { if let Some(h) = typing(|t| t.win) { unsafe { PostMessageW(h, WM_RESTORE_WORD, 0, 0); } } }

pub fn start(cfg: &Config, table: MacroTable, ui: H) {
    let mut eng = Engine::new(cfg.options(&Rule::default()));
    eng.table = table;
    eng.extra = cfg.extra();
    eng.keep = cfg.keep.clone();
    eng.english = ENGLISH;
    let mut t = Typing { eng, cfg: cfg.clone(), fg: 0, exe: String::new(), rule: Rule::default(), viet: true, chord: 0, plain: false,
        capture: None, modes: Vec::new(), clip_old: None, ui, win: 0, hook: 0 };
    t.profile();
    unsafe {
        *KEYS.v.get() = Some(t); // luồng phím chưa chạy
        CloseHandle(CreateThread(0, 0, thread, 0, 0, core::ptr::null_mut()));
    }
}
unsafe extern "system" fn thread(_: usize) -> u32 {
    // Luôn được chạy trước, kể cả khi máy đang bận.
    SetThreadPriority(GetCurrentThread(), 15);
    let class = w("DauKeyKeys");
    let inst = GetModuleHandleW(core::ptr::null());
    RegisterClassW(&WNDCLASS { style: 0, proc_, ce: 0, we: 0, inst, icon: 0, cursor: 0, bg: 0, menu: core::ptr::null(), name: class.as_ptr() });
    let win = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, -3, 0, inst, 0); // chỉ nhận tin
    typing(|t| t.win = win);
    // Chuột: nhận cả khi ứng dụng khác đang mở.
    RegisterRawInputDevices(&RAWINPUTDEVICE { page: 1, usage: 2, flags: 0x100, hwnd: win }, 1, core::mem::size_of::<RAWINPUTDEVICE>() as u32);
    rehook();
    SetTimer(win, 1, 30_000, 0);
    SetWinEventHook(3, 3, 0, on_focus, 0, 0, 0);
    let mut m: MSG = core::mem::zeroed();
    while GetMessageW(&mut m, 0, 0, 0) > 0 { DispatchMessageW(&m); }
    0
}
/// Windows có thể gỡ hook mà không báo, nên cài lại định kỳ.
unsafe fn rehook() {
    let new = SetWindowsHookExW(13, kbd, GetModuleHandleW(core::ptr::null()), 0);
    let old = typing(|t| core::mem::replace(&mut t.hook, new)).unwrap_or(0);
    if old != 0 { UnhookWindowsHookEx(old); }
}
unsafe extern "system" fn proc_(h: H, m: u32, wp: usize, lp: isize) -> isize {
    match m {
        0xFF => {
            // Tiêu đề RAWINPUT rồi tới RAWMOUSE; cờ nút bấm ở byte thứ 4.
            let head = core::mem::size_of::<usize>() * 2 + 8;
            let mut b = [0u64; 8]; // căn 8 byte
            let mut n = 64;
            GetRawInputData(lp, 0x1000_0003, b.as_mut_ptr() as *mut u32, &mut n, head as u32);
            if *(b.as_ptr() as *const u32).add(head / 4 + 1) & 0x15 != 0 { typing(|t| { t.eng.reset(); t.chord = 0; }); }
        }
        0x113 => { rehook(); return 0; }
        WM_RESTORE_WORD => { typing(|t| t.restore_word()); return 0; }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}
unsafe extern "system" fn on_focus(_: H, _: u32, _: H, _: i32, _: i32, _: u32, _: u32) { typing(|t| t.focus()); }
unsafe extern "system" fn kbd(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 {
        let k = *(lp as *const KBDLL);
        if k.extra != TAG {
            if wp == 0x100 || wp == 0x104 {
                if typing(|t| t.on_key(&k)) == Some(true) { return 1; }
            } else if mod_of(k.vk).is_some() { typing(|t| t.on_mod_up()); }
        }
    }
    CallNextHookEx(0, code, wp, lp)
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

impl Typing {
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
        self.focus();
        if let Some(i) = self.hotkey(hk) { self.action(i); return true; }
        if self.plain || self.rule.v[0] == OFF && !(self.cfg.on(F::Macros) && self.cfg.on(F::MacrosOff)) { return false; }
        if self.cfg.on(F::Cjk) && cjk(self.fg) { self.eng.reset(); return false; }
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
        } else {
            self.focus();
            if let Some(i) = self.hotkey(hk) { self.action(i); }
        }
    }
    /// Phím tắt có tác dụng ở cửa sổ đang mở. Ứng dụng đã loại trừ được nhận mọi phím,
    /// trừ phím "Loại trừ ứng dụng đang mở", vì phím đó còn dùng để bỏ loại trừ.
    fn hotkey(&self, hk: Hotkey) -> Option<usize> {
        self.cfg.keys.find(hk).filter(|&i| i == 3 || self.rule.v[0] != OFF || !self.cfg.on(F::Yield))
    }
    fn captured(&mut self, i: usize, l: isize) { self.capture = None; self.post(WM_CAPTURED, i, l); }
    fn post(&self, m: u32, w: usize, l: isize) { unsafe { PostMessageW(self.ui, m, w, l); } }
    /// Đổi Anh/Việt có tác dụng ngay với phím kế tiếp; việc khác để giao diện làm.
    fn action(&mut self, i: usize) {
        match i {
            0 => self.toggle(),
            8 => unsafe { PostMessageW(self.win, WM_RESTORE_WORD, 0, 0); }
            _ => self.post(WM_ACTION, i, 0),
        }
    }

    /// Ứng dụng đang gõ và cấu hình riêng của nó.
    pub fn current(&mut self) -> (String, [usize; 4]) { self.focus(); (self.exe.clone(), self.rule.v) }
    /// Giá trị Anh/Việt để lưu, không tính chế độ riêng của ứng dụng.
    pub fn saved_viet(&self) -> bool { self.cfg.on(F::Viet) }
    /// Đổi Anh/Việt. Ứng dụng có chế độ riêng thì không ảnh hưởng tới ứng dụng khác.
    pub fn toggle(&mut self) {
        let on = !self.viet;
        let own = matches!(self.rule.v[0], 1 | 2);
        if own || self.cfg.on(F::PerApp) {
            let exe = self.exe.clone();
            self.modes.retain(|m| m.0 != exe);
            self.modes.push((exe, on));
        }
        if !own { self.cfg.set(F::Viet, on); }
        self.eng.reset();
        self.profile();
        self.post(WM_TOGGLED, 0, 0);
    }
    fn restore_word(&mut self) {
        if let Action::Replace { del, ins } = self.eng.restore_raw() {
            let mut v = Vec::new();
            clip::release_mods(&mut v);
            if !v.is_empty() { send(&v); }
            deliver(del, &ins, false, false, None);
        }
    }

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
        if self.rule.v[0] == OFF {
            // Chỉ còn gõ tắt, nếu được bật.
            let o = &mut self.eng.opt;
            (o.vietnamese, o.macros_always, o.auto_cap, o.double_space) = (false, true, false, false);
        }
    }
    /// Đặt `ins` vào clipboard để dán. false: clipboard đang giữ ảnh hoặc tệp, hãy gửi như thường.
    fn paste(&mut self, ins: &str) -> bool {
        if self.clip_old.is_none() {
            if clip::busy() { return false; }
            self.clip_old = Some(clip::get());
        }
        if !clip::set_text(self.win, &ins.replace('\n', "\r\n")) { return false; }
        self.post(WM_RESTORE, 0, 0);
        true
    }
}
/// Cửa sổ đang dùng bàn phím Trung, Nhật hoặc Hàn.
fn cjk(h: H) -> bool {
    let lang = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(h, core::ptr::null_mut())) } & 0x3FF;
    matches!(lang, 0x04 | 0x11 | 0x12)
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
