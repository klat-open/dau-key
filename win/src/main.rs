#![windows_subsystem = "windows"]
//! Dấu Key cho Windows: hook bàn phím và SendInput.
//!
//! Không dùng thư viện chuẩn của Rust: thư viện đó đòi Windows 10 trở lên
//! và làm tệp chạy lớn hơn nhiều.
#![no_std]
#![no_main]
extern crate alloc;
mod api;
mod config;
mod rivals;
mod rt;
use api::*;
use daukey_core::{hotkeys::{self, Hotkey, SetError}, Action, Engine, MacroTable, Method};
use config::{Config, ACTIONS};
use alloc::{format, string::{String, ToString}, vec::Vec};
use core::cell::RefCell;

/// Đánh dấu phím do chính bộ gõ gửi, để hook bỏ qua.
const TAG: usize = 0x4247_5456;
const WM_TRAY: u32 = 0x8001;
/// Chạy chức năng `w` ngoài hook, vì Windows gỡ hook xử lý chậm.
const WM_ACTION: u32 = 0x8002;
const OPEN_DIALOG: usize = 99;
/// Phím tắt vừa ghi được: `w` = chức năng, `l` = mods << 8 | key.
const WM_CAPTURED: u32 = 0x8003;

struct App { eng: Engine, cfg: Config, hwnd: H, fg: H, suggest: bool, excluded: bool, chord: u8, capture: Option<usize>, dlg: H, rows: [H; 5], icons: [H; 2], hooks: [H; 2] }
/// Chỉ luồng chính chạm vào: hook và cửa sổ đều được gọi trên luồng này.
struct Main(RefCell<Option<App>>);
unsafe impl Sync for Main {}
static APP: Main = Main(RefCell::new(None));
fn app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.0.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))
}
fn down(vk: i32) -> bool { unsafe { GetAsyncKeyState(vk) < 0 } }

fn mod_of(vk: u32) -> Option<u8> {
    Some(match vk {
        0x11 | 0xA2 | 0xA3 => hotkeys::CTRL, 0x10 | 0xA0 | 0xA1 => hotkeys::SHIFT,
        0x12 | 0xA4 | 0xA5 => hotkeys::ALT, 0x5B | 0x5C => hotkeys::WIN, _ => return None,
    })
}

fn exe_of(hwnd: H) -> String {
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
fn deliver(del: usize, ins: &str, suggest: bool, after: Option<(u16, u16, u32)>) {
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
    for u in ins.encode_utf16() { if u == 10 { tap(&mut v, 13, TAG) } else { unit(&mut v, u) } }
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
        let fg = unsafe { GetForegroundWindow() };
        if fg != self.fg {
            self.fg = fg;
            self.eng.reset();
            let exe = exe_of(fg);
            self.suggest = self.cfg.suggest.contains(&exe);
            self.excluded = self.cfg.exclude.contains(&exe);
        }
        if self.excluded { return false; }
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
            0x20 | 0x30..=0x39 | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2 | 0x6A..=0x6F => { brk = true; self.eng.word_break(true) }
            0x0D | 0x09 => { brk = true; self.eng.word_break(false) }
            _ => { self.eng.reset(); return false; }
        };
        match act {
            Action::Pass => false,
            Action::Replace { del, ins } => {
                let after = brk.then_some((vk as u16, k.scan as u16, k.flags & 1));
                deliver(del, &ins, self.suggest, after);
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

    /// Chức năng theo thứ tự trong `ACTIONS`.
    fn act(&mut self, i: usize) {
        self.eng.reset();
        let o = &mut self.eng.opt;
        match i {
            0 => o.vietnamese ^= true,
            1 => o.method = if o.method == Method::Telex { Method::Vni } else { Method::Telex },
            2 => o.macros ^= true,
            3 => {
                let exe = exe_of(unsafe { GetForegroundWindow() });
                if exe.is_empty() { return; }
                let n = self.cfg.exclude.len();
                self.cfg.exclude.retain(|e| *e != exe);
                if self.cfg.exclude.len() == n { self.cfg.exclude.push(exe); }
                self.fg = 0;
            }
            _ => { self.cfg.macros(); rt::open("notepad.exe", &format!("\"{}\"", self.cfg.macro_path())); return; }
        }
        self.save();
    }
    fn save(&mut self) { self.cfg.save(&self.eng.opt); self.tray(1); }

    fn tray(&self, op: u32) {
        unsafe {
            let mut d: NOTIFYICONDATA = core::mem::zeroed();
            d.size = core::mem::size_of::<NOTIFYICONDATA>() as u32;
            d.hwnd = self.hwnd;
            d.id = 1;
            d.flags = 7;
            d.msg = WM_TRAY;
            let vi = self.eng.opt.vietnamese;
            d.icon = self.icons[vi as usize];
            let tip = w(if vi { "Dấu Key: tiếng Việt" } else { "Dấu Key: tiếng Anh" });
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
unsafe extern "system" fn mouse(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 && matches!(wp, 0x201 | 0x204 | 0x207) { app(|a| a.eng.reset()); }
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
fn autostart() -> bool {
    run_key(|k, n| unsafe { RegQueryValueExW(k, n, 0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == 0 })
}
fn set_autostart(on: bool) {
    run_key(|k, n| unsafe {
        if on {
            let p = w(&format!("\"{}\"", rt::exe_path()));
            RegSetValueExW(k, n, 0, 1, p.as_ptr() as *const u8, p.len() as u32 * 2);
        } else { RegDeleteValueW(k, n); }
    });
}

fn menu(hwnd: H) {
    let Some((o, keys)) = app(|a| (a.eng.opt.clone(), a.cfg.keys)) else { return };
    let hk = |i: usize| keys.get(i).map(|h| format!("\t{h}")).unwrap_or_default();
    let ck = |b: bool| if b { 8 } else { 0 };
    let id = unsafe {
        let m = CreatePopupMenu();
        let add = |f: u32, id: usize, t: &str| { AppendMenuW(m, f, id, w(t).as_ptr()); };
        add(ck(o.vietnamese), 1, &format!("Gõ tiếng Việt{}", hk(0)));
        add(0x800, 0, "");
        add(ck(o.method == Method::Telex), 2, "Telex");
        add(ck(o.method == Method::Vni), 3, "VNI");
        add(0x800, 0, "");
        add(ck(o.macros), 4, &format!("Bật gõ tắt{}", hk(2)));
        add(ck(o.quick_consonants), 5, "Gõ tắt phụ âm (cc = ch, nn = ng)");
        add(0, 6, &format!("Sửa bảng gõ tắt...{}", hk(4)));
        add(0, 11, "Cài đặt phím tắt...");
        add(0, 7, "Nạp lại cấu hình");
        add(ck(o.modern_tone), 8, "Đặt dấu kiểu mới (hoà)");
        add(0x800, 0, "");
        add(ck(autostart()), 9, "Khởi động cùng Windows");
        add(0, 10, "Thoát");
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(m, 0x100, p.x, p.y, 0, hwnd, core::ptr::null());
        DestroyMenu(m);
        id
    };
    match id {
        6 => { app(|a| a.act(4)); }
        11 => open_dialog(),
        9 => set_autostart(!autostart()),
        10 => unsafe { PostQuitMessage(0) },
        _ => { app(|a| {
            a.eng.reset();
            let o = &mut a.eng.opt;
            match id {
                1 => o.vietnamese ^= true,
                2 => o.method = Method::Telex,
                3 => o.method = Method::Vni,
                4 => o.macros ^= true,
                5 => o.quick_consonants ^= true,
                7 => { a.cfg = Config::load(); a.eng.opt = a.cfg.opt.clone(); a.eng.table = MacroTable::parse(&a.cfg.macros()); a.fg = 0; a.tray(1); return; }
                8 => o.modern_tone ^= true,
                _ => return,
            }
            a.save();
        }); }
    }
}

/// Cửa sổ đặt phím tắt: bấm vào một dòng rồi nhấn tổ hợp phím mới.
fn open_dialog() {
    if let Some(d) = app(|a| a.dlg).filter(|&d| d != 0) { unsafe { SetForegroundWindow(d); } return; }
    unsafe {
        let make = |class: &str, text: &str, style: u32, x, y, wd, ht, parent, id: H| {
            let c = CreateWindowExW(0, w(class).as_ptr(), w(text).as_ptr(), style, x, y, wd, ht, parent, id, 0, 0);
            SendMessageW(c, 0x30, GetStockObject(17) as usize, 1);
            c
        };
        let d = make("DauKey", "Phím tắt - Dấu Key", 0x10C8_0000, 200, 200, 470, 270, 0, 0);
        let mut rows = [0; 5];
        for (i, a) in ACTIONS.iter().enumerate() {
            let y = 14 + 32 * i as i32;
            make("STATIC", a.1, 0x5000_0000, 14, y + 5, 235, 20, d, 0);
            rows[i] = make("BUTTON", "", 0x5000_0000, 255, y, 185, 26, d, 100 + i as H);
        }
        make("STATIC", "Bấm vào một dòng rồi nhấn phím mới. Delete: bỏ phím tắt. Esc: hủy.", 0x5000_0000, 14, 184, 430, 20, d, 0);
        app(|a| { a.dlg = d; a.rows = rows; });
        SetForegroundWindow(d);
    }
    refresh_dialog();
}
fn refresh_dialog() {
    let Some((d, rows, keys, cap)) = app(|a| (a.dlg, a.rows, a.cfg.keys, a.capture)) else { return };
    if d == 0 { return; }
    for (i, &r) in rows.iter().enumerate() {
        let t = if cap == Some(i) { "Nhấn phím mới...".into() }
            else { keys.get(i).map(|h| h.to_string()).unwrap_or("(chưa đặt)".into()) };
        unsafe { SetWindowTextW(r, w(&t).as_ptr()); }
    }
}
fn finish_capture(i: usize, l: isize) {
    if l >= 0 {
        let h = (l != 0).then_some(Hotkey { mods: (l >> 8) as u8, key: l as u8 });
        let r = app(|a| { let r = a.cfg.keys.set(i, h); if r.is_ok() { a.save(); } r });
        let msg = match r {
            Some(Err(SetError::UsedBy(j))) => format!("Phím tắt này đang dùng cho \"{}\". Hãy chọn phím khác.", ACTIONS[j].1),
            Some(Err(SetError::Unusable)) => "Phím tắt cần có Ctrl, Alt hoặc Win, hoặc là F1 đến F12.".into(),
            _ => String::new(),
        };
        if !msg.is_empty() { unsafe { MessageBoxW(app(|a| a.dlg).unwrap_or(0), w(&msg).as_ptr(), w("Dấu Key").as_ptr(), 0x30); } }
    }
    refresh_dialog();
}

unsafe extern "system" fn wndproc(h: H, m: u32, wp: usize, lp: isize) -> isize {
    match m {
        WM_TRAY => match lp as u32 & 0xFFFF {
            0x202 => { app(|a| a.act(0)); }
            0x205 => menu(h),
            _ => {}
        },
        WM_ACTION if wp == OPEN_DIALOG => open_dialog(),
        WM_ACTION => { app(|a| a.act(wp)); }
        WM_CAPTURED => finish_capture(wp, lp),
        0x111 if (100..105).contains(&(wp & 0xFFFF)) => {
            let i = (wp & 0xFFFF) - 100;
            app(|a| a.capture = Some(i));
            refresh_dialog();
            if let Some(d) = app(|a| a.dlg) { SetFocus(d); }
        }
        0x10 if app(|a| a.dlg == h) == Some(true) => { app(|a| { a.dlg = 0; a.capture = None; }); DestroyWindow(h); }
        0x113 => { app(|a| a.rehook()); }
        0x10 => PostQuitMessage(0), // bộ cài yêu cầu thoát
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}

/// Vẽ biểu tượng "V"/"E" lúc chạy, không cần tệp .ico.
fn icon(t: &str, color: u32) -> H {
    unsafe {
        let screen = GetDC(0);
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, 32, 32);
        let old = SelectObject(dc, bmp);
        let mut r = RECT { l: 0, t: 0, r: 32, b: 32 };
        let br = CreateSolidBrush(color);
        FillRect(dc, &r, br);
        DeleteObject(br);
        let font = CreateFontW(-26, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 4, 0, w("Segoe UI").as_ptr());
        SelectObject(dc, font);
        SetTextColor(dc, 0xFFFFFF);
        SetBkMode(dc, 1);
        DrawTextW(dc, w(t).as_ptr(), -1, &mut r, 0x25);
        SelectObject(dc, old);
        let mask = CreateBitmap(32, 32, 1, 1, [0u8; 128].as_ptr());
        let i = CreateIconIndirect(&ICONINFO { icon: 1, x: 0, y: 0, mask, color: bmp });
        for o in [bmp, mask, font] { DeleteObject(o); }
        DeleteDC(dc);
        ReleaseDC(0, screen);
        i
    }
}

fn run() {
    unsafe {
        CreateMutexW(0, 0, w("DauKey").as_ptr());
        if GetLastError() == 183 {
            // Đã chạy: mở cửa sổ phím tắt của bản đang chạy.
            let h = FindWindowW(w("DauKey").as_ptr(), w("DauKey").as_ptr());
            if h != 0 { PostMessageW(h, WM_ACTION, OPEN_DIALOG, 0); }
            return;
        }
        if !rivals::resolve() { return; }
        let inst = GetModuleHandleW(core::ptr::null());
        let class = w("DauKey");
        let wc = WNDCLASS { style: 0, proc_: wndproc, ce: 0, we: 0, inst, icon: 0, cursor: LoadCursorW(0, 32512), bg: 16, menu: core::ptr::null(), name: class.as_ptr() };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, 0, 0, inst, 0);
        let cfg = Config::load();
        let mut eng = Engine::new(cfg.opt.clone());
        eng.table = MacroTable::parse(&cfg.macros());
        let mut a = App { eng, cfg, hwnd, fg: 0, suggest: false, excluded: false, chord: 0, capture: None, dlg: 0, rows: [0; 5],
            icons: [icon("E", 0x808080), icon("V", 0x2020C8)], hooks: [0; 2] };
        a.rehook();
        a.tray(0);
        *APP.0.borrow_mut() = Some(a);
        SetTimer(hwnd, 1, 30_000, 0);
        let mut m: MSG = core::mem::zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 { TranslateMessage(&m); DispatchMessageW(&m); }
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
