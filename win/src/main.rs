#![windows_subsystem = "windows"]
//! Dấu Key cho Windows: khởi động, biểu tượng khay và các chức năng. Xử lý phím nằm ở `typing.rs`.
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
mod typing;
mod rivals;
mod rt;
mod update;
use api::*;
use daukey_core::{Charset, MacroTable, Method};
use config::{name, Config, Rule, F, OFF};
use typing::typing;
use alloc::format;
use core::cell::RefCell;

/// Đánh dấu phím do chính bộ gõ gửi, để hook bỏ qua.
pub const TAG: usize = 0x4247_5456;
const WM_TRAY: u32 = 0x8001;
/// Chạy chức năng `w` ngoài hook, vì Windows gỡ hook xử lý chậm.
const WM_ACTION: u32 = 0x8002;
/// Phím tắt vừa ghi được: `w` = chức năng, `l` = mods << 8 | key.
const WM_CAPTURED: u32 = 0x8003;
const WM_TRAY_ICON: u32 = 0x8004;
/// Luồng phím vừa đổi Anh/Việt.
const WM_TOGGLED: u32 = 0x8005;
/// Trả lại clipboard cũ sau khi dán xong.
const WM_RESTORE: u32 = 0x8006;
/// Tiến trình hỏi bản mới gửi về: `w` = bản chính thức, `l` = kể cả beta.
const WM_VERSION: u32 = 0x8007;
/// Tham số khi tự khởi động cùng Windows: không hiện bảng điều khiển.
const QUIET: &str = "/khay";
/// Tham số khi thay bản đang chạy (chạy lại với quyền quản trị).
const REPLACE: &str = "/thay";

/// Phần của giao diện. Luồng phím (`typing.rs`) giữ bản sao cấu hình riêng và không bao giờ chờ phần này.
pub struct App { taskbar: u32, cfg: Config, table: MacroTable, hwnd: H, job: Option<clip::Job>, icons: [H; 2] }
/// Chỉ luồng chính chạm vào: mọi cửa sổ đều được gọi trên luồng này.
struct Main(RefCell<Option<App>>);
unsafe impl Sync for Main {}
static APP: Main = Main(RefCell::new(None));
pub fn app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.0.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))
}
impl App {
    /// Áp dụng và lưu cấu hình vừa đổi.
    pub fn apply(&mut self) {
        typing::update(&self.cfg);
        self.cfg.save();
        self.tray(1);
    }
    /// Bảng gõ tắt vừa đổi.
    pub fn sync_table(&self) { typing::set_table(self.table.clone()); }
    /// Anh/Việt do luồng phím giữ: chép về trước khi đổi hay lưu cấu hình.
    pub fn sync_viet(&mut self) { if let Some(on) = typing(|t| t.saved_viet()) { self.cfg.set(F::Viet, on); } }
    fn flip(&mut self, f: F) { self.sync_viet(); self.cfg.set(f, !self.cfg.on(f)); self.apply(); }
    fn tray(&self, op: u32) { self.notify(op, None); }
    /// Thông báo cạnh đồng hồ.
    pub fn balloon(&self, title: &str, s: &str) { self.notify(1, Some((title, s))); }
    fn notify(&self, op: u32, note: Option<(&str, &str)>) {
        unsafe {
            let mut d: NOTIFYICONDATA = core::mem::zeroed();
            d.size = core::mem::size_of::<NOTIFYICONDATA>() as u32;
            d.hwnd = self.hwnd;
            d.id = 1;
            d.flags = 7;
            d.msg = WM_TRAY;
            let vi = viet();
            d.icon = self.icons[vi as usize];
            let tip = w(match (vi, self.cfg.on(F::English)) {
                (true, false) => "Dấu Key: tiếng Việt", (false, false) => "Dấu Key: tiếng Anh", (true, true) => "Dấu Key: Vietnamese", _ => "Dấu Key: English" });
            d.tip[..tip.len()].copy_from_slice(&tip);
            if let Some((title, s)) = note {
                d.flags |= 0x10;
                d.iflags = 1;
                let (a, b) = (w(title), w(s));
                d.title[..a.len()].copy_from_slice(&a);
                d.info[..b.len()].copy_from_slice(&b);
            }
            Shell_NotifyIconW(op, &mut d);
        }
    }

}

/// Chế độ đang có tác dụng, cũng là chế độ biểu tượng khay và nút gạt đang hiện.
pub fn viet() -> bool { typing(|t| t.viet) == Some(true) }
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
        0 => { typing(|t| t.toggle()); return; }
        8 => return typing::restore_word(),
        _ => {}
    }
    app(|a| { a.sync_viet(); match i {
        1 => {
            let n = Method::LIST.iter().position(|m| m.0 == a.cfg.method).unwrap_or(0);
            a.cfg.method = Method::LIST[(n + 1) % Method::LIST.len()].0;
            a.apply();
        }
        2 => a.flip(F::Macros),
        3 => {
            let Some((exe, v)) = typing(|t| t.current()) else { return };
            if exe.is_empty() { return; }
            let mut r = Rule { exe, v };
            r.v[0] = if r.v[0] == OFF { 0 } else { OFF };
            a.cfg.set_rule(r);
            a.apply();
        }
        9 => {
            let n = Charset::ALL.iter().position(|c| c.0 == a.cfg.charset).unwrap_or(0);
            a.cfg.charset = Charset::ALL[(n + 1) % Charset::ALL.len()].0;
            a.apply();
        }
        10..=12 => { a.cfg.charset = [Charset::Unicode, Charset::Tcvn3, Charset::Vni][i - 10]; a.apply(); }
        13 => a.flip(F::Shorthand),
        _ => {}
    } });
    panel::changed();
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
    let Some((flags, viet, method, cs, keys)) = app(|a| (a.cfg.flags, viet(), a.cfg.method, a.cfg.charset, a.cfg.keys)) else { return };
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
        add(m, 0, 9, t("Hướng dẫn", "User guide"));
        add(m, 0, 10, t("Thông tin và lịch sử phiên bản...", "About and release history..."));
        add(m, 0, 12, t("Kiểm tra bản mới", "Check for a new version"));
        AppendMenuW(m, 0x800, 0, core::ptr::null());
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
        9 => panel::guide(),
        10 => panel::open(panel::PAGE_ABOUT),
        12 => update::start(true),
        100..=199 => { app(|a| { a.sync_viet(); a.cfg.method = Method::LIST[id - 100].0; a.apply(); }); panel::changed(); }
        200..=299 => { app(|a| { a.sync_viet(); a.cfg.charset = Charset::ALL[id - 200].0; a.apply(); }); panel::changed(); }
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
            0x405 => update::clicked(),
            _ => {}
        },
        WM_ACTION => act(wp),
        WM_CAPTURED => panel::finish_capture(wp, lp),
        WM_TRAY_ICON => { app(|a| a.tray(1)); panel::mode_changed(); }
        WM_TOGGLED => {
            app(|a| {
                a.sync_viet();
                if a.cfg.on(F::Beep) { MessageBeep(if viet() { 0x40 } else { 0 }); }
                a.tray(1);
            });
            panel::mode_changed();
            panel::save_later();
        }
        WM_RESTORE => { SetTimer(h, clip::RESTORE, 600, 0); }
        WM_VERSION => update::result(wp as u32, lp as u32),
        0x113 if wp == update::TIMER => {
            SetTimer(h, update::TIMER, update::DAY, 0);
            if app(|a| a.cfg.on(F::Update)) == Some(true) { update::start(false); }
        }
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

fn run() {
    unsafe {
        let line = GetCommandLineW();
        let args = from_w(core::slice::from_raw_parts(line, (0..32768).take_while(|&i| *line.add(i) != 0).count()));
        let args = args.rsplit('"').next().unwrap_or("").rsplit(' ').next().unwrap_or("");
        if args == update::ARG { return update::child(); }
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
        let cfg = Config::load();
        if !rivals::resolve(cfg.on(F::English)) { return; }
        let inst = GetModuleHandleW(core::ptr::null());
        let class = w("DauKey");
        let wc = WNDCLASS { style: 0, proc_: wndproc, ce: 0, we: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), bg: 16, menu: core::ptr::null(), name: class.as_ptr() };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, 0, 0, inst, 0);
        if cfg.on(F::Admin) && args != REPLACE && IsUserAnAdmin() == 0 {
            // Bản mới chờ bản này nhả khóa. Người dùng từ chối thì chạy với quyền thường.
            if rt::open("runas", &rt::exe_path(), REPLACE) { return; }
        }
        theme::menus(cfg.theme);
        let greet = args != QUIET && (cfg.first_run || cfg.on(F::ShowPanel));
        let a = App { taskbar: RegisterWindowMessageW(w("TaskbarCreated").as_ptr()), table: cfg.macros(), cfg, hwnd, job: None, icons: [icon(2), icon(3)] };
        typing::start(&a.cfg, a.table.clone(), hwnd);
        a.tray(0);
        *APP.0.borrow_mut() = Some(a);
        SetTimer(hwnd, update::TIMER, update::FIRST, 0);
        if greet { panel::open(0); }
        let mut m: MSG = core::mem::zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            let p = panel::hwnd();
            if p != 0 && IsDialogMessageW(p, &m) != 0 { continue; }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        panel::flush();
        app(|a| { a.tray(2); });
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
