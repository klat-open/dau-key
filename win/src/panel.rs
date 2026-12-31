//! Bảng điều khiển: mọi tùy chọn trong một cửa sổ, đổi là lưu và có tác dụng ngay.
use crate::{update, theme, act_page, api::*, app, autostart, clip, config::{Config, Rule, ACTIONS, F, FLAGS, N_COL, THEMES, name, Import, Parts, PARTS, MACRO_PART}, restart_as_admin, rivals, rt, set_autostart, typing::{self, typing}, viet};
use daukey_core::{charset, hotkeys::{Hotkey, SetError}, Charset, Keymap, MacroTable, Method, FUNCS};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};
use core::cell::RefCell;

struct Ui { hwnd: H, font: H, tip: H, page: usize, items: Vec<(usize, H)>, loading: bool, unsaved: bool, made: [bool; PAGES.len()] }
struct Cell(RefCell<Ui>);
unsafe impl Sync for Cell {} // chỉ luồng chính dùng
static UI: Cell = Cell(RefCell::new(Ui { hwnd: 0, font: 0, tip: 0, page: 0, items: Vec::new(), loading: false, unsaved: false, made: [false; PAGES.len()] }));
fn ui<R>(f: impl FnOnce(&mut Ui) -> R) -> R { f(&mut UI.0.borrow_mut()) }
pub fn hwnd() -> H { ui(|u| u.hwnd) }

pub const PAGE_MACROS: usize = 1;
pub const PAGE_CONVERT: usize = 5;
const PAGES: [(&str, &str); 10] = [("Gõ chữ", "Typing"), ("Gõ tắt", "Macros"), ("Tốc ký", "Shorthand"), ("Phím tắt", "Hotkeys"),
    ("Ứng dụng", "Applications"), ("Chuyển mã", "Convert"), ("Kiểu riêng", "Custom"), ("Hệ thống", "System"), ("Nhập / Xuất", "Import / Export"), ("Thông tin", "About")];
pub const PAGE_ABOUT: usize = 9;

const TAB: i32 = 10;
const FLAG: i32 = 1000;
const HOTKEY: i32 = 1100;
const KEYS: i32 = 1200;
const METHOD: i32 = 20;
const CHARSET: i32 = 21;
const KEEP: i32 = 22;
const LIST: i32 = 30;
const SHORT: i32 = 31;
const FULL: i32 = 32;
const ADD: i32 = 33;
const DEL: i32 = 34;
const IMPORT: i32 = 35;
const EXPORT: i32 = 36;
const TRY: i32 = 37;
const MACRO_FILE: i32 = 38;
const MACRO_NAME: i32 = 39;
const APPS: i32 = 40;
const RULES: i32 = 41;
const RULE_SAVE: i32 = 42;
const RULE_DEL: i32 = 43;
/// Bốn ô chọn của cấu hình riêng: chế độ, kiểu gõ, bảng mã, cách gửi.
const RULE: i32 = 44;
const FROM: i32 = 50;
const TO: i32 = 51;
const CASE: i32 = 52;
const SRC: i32 = 53;
const DST: i32 = 54;
const CONV: i32 = 55;
const CONV_CLIP: i32 = 56;
const CONV_FILE: i32 = 57;
const LOAD_KEYS: i32 = 60;
const USE_KEYS: i32 = 61;
const AUTO: i32 = 70;
const ADMIN: i32 = 71;
const RIVALS: i32 = 72;
const FOLDER: i32 = 73;
const RESET: i32 = 74;
const SAVE_ALL: i32 = 75;
const LOAD_ALL: i32 = 76;
const CLEAR: i32 = 77;
const LANGUAGE: i32 = 78;
/// Nút gạt Việt/Anh, thay cho ô đánh dấu của `F::Viet`.
const MODE: i32 = FLAG + F::Viet as i32;
/// Ba nút biểu tượng chọn nền.
const THEME: i32 = 100;
const PART: i32 = 110;
const GUIDE: i32 = 81;
const SOURCE: i32 = 82;
const CHECK_NEW: i32 = 83;
const HISTORY: i32 = 84;
const CLOSE: i32 = 2;
const QUIT: i32 = 80;
const SAVE_TIMER: usize = 78;
const WM_REFRESH: u32 = 0x8010;
/// Cập nhật chữ và nền sau khi nhập cấu hình.
const WM_REBUILD: u32 = 0x8011;

fn t<'a>(vi: &'a str, en: &'a str) -> &'a str { if app(|a| a.cfg.on(F::English)) == Some(true) { en } else { vi } }
fn item(id: i32) -> H { unsafe { GetDlgItem(hwnd(), id) } }
fn msg(id: i32, m: u32, wp: usize, lp: isize) -> isize { unsafe { SendMessageW(item(id), m, wp, lp) } }
fn put(id: i32, s: &str) { unsafe { SetWindowTextW(item(id), w(s).as_ptr()); } }
fn text(id: i32) -> String {
    unsafe {
        let h = item(id);
        let n = GetWindowTextLengthW(h);
        let mut b = vec![0u16; n as usize + 1];
        GetWindowTextW(h, b.as_mut_ptr(), n + 1);
        from_w(&b)
    }
}
pub fn note(s: &str) { unsafe { MessageBoxW(hwnd(), w(s).as_ptr(), w("Dấu Key").as_ptr(), 0x40); } }
pub fn ask(s: &str) -> bool { unsafe { MessageBoxW(hwnd(), w(s).as_ptr(), w("Dấu Key").as_ptr(), 0x24) == 6 } }
/// Đổi cấu hình, lưu và áp dụng ngay.
fn change(f: impl FnOnce(&mut Config)) { app(|a| { a.sync_viet(); f(&mut a.cfg); a.apply(); }); }

fn mode_names() -> [&'static str; 2] { [t("Tiếng Việt", "Vietnamese"), t("Tiếng Anh", "English")] }
/// Chế độ Việt/Anh vừa đổi, từ bất kỳ đâu: chỉ cập nhật nút gạt.
pub fn mode_changed() {
    // Chữ của nút dành cho trình đọc màn hình.
    if hwnd() != 0 && item(MODE) != 0 {
        put(MODE, &format!("{}: {}", t("Chế độ gõ", "Typing mode"), mode_names()[!viet() as usize]));
        unsafe { InvalidateRect(item(MODE), core::ptr::null(), 0); }
    }
}

/// Vẽ lại các ô theo cấu hình hiện tại; gọi được từ bất kỳ đâu.
pub fn changed() { let h = UI.0.try_borrow().map_or(0, |u| u.hwnd); if h != 0 && unsafe { IsWindowVisible(h) } != 0 { unsafe { PostMessageW(h, WM_REFRESH, 0, 0); } } }

pub fn open(page: usize) {
    if hwnd() == 0 { build(); }
    unsafe {
        if IsWindowVisible(hwnd()) == 0 {
            // Đóng chỉ là ẩn, nên lần sau hiện ngay; cập nhật những gì đã đổi trong lúc ẩn.
            if !show(page) { refresh(); }
            ShowWindow(hwnd(), 5);
        } else {
            show(page);
            ShowWindow(hwnd(), 9);
        }
        SetForegroundWindow(hwnd());
    }
}

fn build() {
    unsafe {
        InitCommonControls();
        let inst = GetModuleHandleW(core::ptr::null());
        let class = w("DauKeyPanel");
        RegisterClassW(&WNDCLASS { style: 0, proc_, ce: 0, we: 0, inst, icon: LoadIconW(inst, 1), cursor: LoadCursorW(0, 32512), bg: 16,
            menu: core::ptr::null(), name: class.as_ptr() });
        let dc = GetDC(0);
        let dpi = GetDeviceCaps(dc, 88);
        ReleaseDC(0, dc);
        let px = move |v: i32| v * dpi / 96;
        if ui(|u| u.font) == 0 {
            let f = CreateFontW(-px(12), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe UI").as_ptr());
            ui(|u| u.font = f);
        }
        let mut r = RECT { l: 0, t: 0, r: px(640), b: px(480) };
        const STYLE: u32 = 0x02CA_0000; // tiêu đề, đóng, thu nhỏ; không vẽ nền đè lên các ô
        AdjustWindowRect(&mut r, STYLE, 0);
        let (ww, hh) = (r.r - r.l, r.b - r.t);
        let (x, y) = ((GetSystemMetrics(0) - ww) / 2, (GetSystemMetrics(1) - hh).max(0) / 2);
        let d = CreateWindowExW(0x10000, class.as_ptr(), core::ptr::null(), STYLE, x, y, ww, hh, 0, 0, inst, 0);
        ui(|u| u.hwnd = d);
        theme::set_dark(theme::is_dark(app(|a| a.cfg.theme).unwrap_or(0)));
        theme::title(d, theme::dark());
        fill_window(d, &[99]);
    }
}
/// Tạo các ô của một thẻ khi thẻ được mở lần đầu, để cửa sổ hiện ra nhanh.
fn ensure(page: usize) -> bool {
    if ui(|u| core::mem::replace(&mut u.made[page], true)) { return false; }
    ui(|u| u.loading = true);
    fill_window(hwnd(), &[page]);
    unsafe {
        for h in skinned() { theme::skin(h); }
        // Các nút dưới cùng luôn đứng cuối thứ tự phím Tab.
        for (p, h) in ui(|u| u.items.clone()) { if p == 99 && h != item(TAB) { SetWindowPos(h, 1, 0, 0, 0, 0, 0x13); } }
    }
    refresh();
    true
}
/// Các ô có thanh cuộn, và cửa sổ chú thích.
fn skinned() -> Vec<H> {
    let mut v: Vec<H> = [KEEP, FULL, LIST, TRY, RULES, SRC, DST, HISTORY].into_iter().map(item).collect();
    v.push(ui(|u| u.tip));
    v
}

/// Tạo các ô của những thẻ trong `want`. Danh sách trống: chỉ đổi chữ theo ngôn ngữ trên các ô đã có.
fn fill_window(d: H, want: &[usize]) {
    unsafe {
        let inst = GetModuleHandleW(core::ptr::null());
        let dc = GetDC(0);
        let dpi = GetDeviceCaps(dc, 88);
        ReleaseDC(0, dc);
        let px = move |v: i32| v * dpi / 96;
        let (font, items) = ui(|u| (u.font, u.items.clone()));
        let reuse = want.is_empty();
        let nth = core::cell::Cell::new(0);
        let fresh = RefCell::new(Vec::new());
        SetWindowTextW(d, w(t("Dấu Key - Bảng điều khiển", "Dấu Key - Control panel")).as_ptr());

        let make = |p: usize, class: &str, label: &str, style: u32, ex: u32, id: i32, r: [i32; 4]| {
            // Thứ tự các lệnh tạo cố định nên mỗi ô có một số riêng, dùng lại khi đổi ngôn ngữ.
            let n = nth.replace(nth.get() + 1);
            if reuse {
                let c = items[n].1;
                if c == 0 { return; } // thẻ chưa mở lần nào
                if class == "COMBOBOX" && id != APPS { SendMessageW(c, 0x14B, 0, 0); }
                if !label.is_empty() { SetWindowTextW(c, w(label).as_ptr()); }
                return;
            }
            if !want.contains(&p) {
                ui(|u| if u.items.len() <= n { u.items.push((p, 0)); });
                return;
            }
            // Trang 99: luôn hiện (thanh thẻ và nút dưới cùng).
            let vis = if p == 99 { 0x1000_0000 } else { 0 };
            // Viền mảnh tự vẽ thay viền chìm.
            let (ex, style) = if ex == 0x200 { (0, style | 0x80_0000) } else { (ex, style) };
            let c = CreateWindowExW(ex, w(class).as_ptr(), w(label).as_ptr(), 0x4000_0000 | vis | style, px(r[0]), px(r[1]), px(r[2]), px(r[3]), d, id as H, inst, 0);
            SendMessageW(c, 0x30, font as usize, 1);
            theme::control(c, class);
            fresh.borrow_mut().push(id);
            ui(|u| if n < u.items.len() { u.items[n] = (p, c) } else { u.items.push((p, c)) });
        };
        // Chỉ nạp nội dung cho ô vừa tạo hoặc đang đổi ngôn ngữ, để không nạp hai lần.
        let tell = |id: i32, m: u32, wp: usize, lp: isize| if reuse || fresh.borrow().contains(&id) { SendMessageW(GetDlgItem(d, id), m, wp, lp); };
        let label = |p, s: &str, r| make(p, "STATIC", s, 0, 0, 0, r);
        let button = |p, s: &str, id, r| make(p, "BUTTON", s, 0x1_0000, 0, id, r);
        let check = |p, s: &str, id, r| make(p, "BUTTON", s, 0x1_0003, 0, id, r);
        let flag = |p, f: F, x, y, wd| { let i = f as usize; check(p, t(FLAGS[i].1, FLAGS[i].2), FLAG + i as i32, [x, y, wd, 20]) };
        let edit = |p, id, r| make(p, "EDIT", "", 0x1_0080, 0x200, id, r);
        let area = |p, id, r| make(p, "EDIT", "", 0x21_1044, 0x200, id, r);
        let combo = |p, id, r: [i32; 4]| make(p, "COMBOBOX", "", 0x21_0003, 0, id, r);
        let add = |id: i32, s: &str| { tell(id, 0x143, 0, w(s).as_ptr() as isize); };

        let en = app(|a| a.cfg.on(F::English)).unwrap_or(false);
        make(99, "SysTabControl32", "", 0x1_0000, 0, TAB, [8, 8, 624, 26]);
        tell(TAB, 0x132B, 0, (px(4) | px(3) << 16) as isize);
        for (i, p) in PAGES.iter().enumerate() {
            let s = w(t(p.0, p.1));
            let it = TCITEM { mask: 1, state: 0, smask: 0, text: s.as_ptr(), max: 0, image: 0, l: 0 };
            tell(TAB, if reuse { 0x133D } else { 0x133E }, i, &it as *const _ as isize);
        }

        // Gõ chữ
        label(0, t("Kiểu gõ", "Input method"), [20, 52, 80, 20]);
        combo(0, METHOD, [105, 48, 200, 300]);
        for m in Method::LIST { add(METHOD, name(m.2, en)); }
        label(0, t("Bảng mã", "Charset"), [325, 52, 70, 20]);
        combo(0, CHARSET, [395, 48, 225, 300]);
        for c in Charset::ALL { add(CHARSET, name(c.2, en)); }
        label(0, t("Chế độ gõ", "Typing mode"), [20, 92, 84, 20]);
        make(0, "BUTTON", "", 0x1_000B, 0, MODE, [105, 88, 200, 26]);
        for (i, f) in [F::Spell, F::Restore, F::Modern, F::Free].into_iter().enumerate() { flag(0, f, 20, 120 + 28 * i as i32, 295); }
        for (i, f) in [F::Brackets, F::AutoCap, F::DoubleSpace, F::Loose, F::FixTone].into_iter().enumerate() { flag(0, f, 325, 92 + 28 * i as i32, 300); }
        flag(0, F::Words, 20, 232, 600);
        flag(0, F::Keep, 20, 258, 600);
        area(0, KEEP, [20, 282, 600, 140]);

        // Gõ tắt
        for (i, f) in [F::Macros, F::MacrosAlways, F::MacrosCase].into_iter().enumerate() { flag(1, f, 20, 48 + 24 * i as i32, 280); }
        for (i, f) in [F::Chat, F::Symbols].into_iter().enumerate() { flag(1, f, 310, 48 + 24 * i as i32, 315); }
        label(1, t("Viết tắt", "Short"), [20, 128, 100, 18]);
        label(1, t("Nội dung (nhấn Enter để xuống dòng)", "Expands to (press Enter for a new line)"), [130, 128, 380, 18]);
        edit(1, SHORT, [20, 146, 100, 24]);
        area(1, FULL, [130, 146, 380, 84]);
        button(1, t("Thêm / Sửa", "Add / Update"), ADD, [520, 145, 100, 26]);
        make(1, "LISTBOX", "", 0x21_0181, 0x200, LIST, [20, 240, 490, 184]);
        tell(LIST, 0x192, 1, &72i32 as *const i32 as isize);
        button(1, t("Xóa", "Delete"), DEL, [520, 175, 100, 26]);
        button(1, t("Nhập tệp...", "Import..."), IMPORT, [520, 240, 100, 26]);
        button(1, t("Xuất tệp...", "Export..."), EXPORT, [520, 270, 100, 26]);
        button(1, t("Đổi tệp...", "Other file..."), MACRO_FILE, [520, 312, 100, 26]);
        make(1, "STATIC", "", 0x4000, 0, MACRO_NAME, [520, 344, 105, 18]);

        // Tốc ký
        flag(2, F::Shorthand, 20, 48, 600);
        label(2, t("Gõ rút gọn cả âm tiết, chữ đầy đủ hiện ra ngay:\n\
            •  Phụ âm đầu: f = ph, j = gi, z = d, k = kh, q = qu; g, ng, c trước e, ê, i thành gh, ngh, k\n\
            •  Phụ âm cuối: g = ng, h = nh, k = ch.  Vần c, ch, p, t tự có dấu sắc\n\
            •  Vần ghép, gõ d l v cho t n m:  til = tiên, hol = hoan, luwd = lướt, tyd = tuyết\n\
            •  Vần ghép, gõ đôi chữ cuối:  uogg... = uông, phuwgg = phương, cuii = cuôi, nhiuu = nhiêu, vicc = viếc\n\
            •  Kiểu VNI dùng thêm được f s z j w cho p c ng i u:  ngu7j2 = người, fu7z = phương",
            "Type part of a syllable and the full one appears at once:\n\
            •  Initials: f = ph, j = gi, z = d, k = kh, q = qu; g, ng, c before e, ê, i become gh, ngh, k\n\
            •  Finals: g = ng, h = nh, k = ch.  Rimes in c, ch, p, t get sắc by themselves\n\
            •  Compound rimes, d l v for t n m:  til = tiên, hol = hoan, luwd = lướt, tyd = tuyết\n\
            •  Compound rimes, double the last letter:  phuwgg = phương, cuii = cuôi, nhiuu = nhiêu, vicc = viếc\n\
            •  VNI also accepts f s z j w for p c ng i u:  ngu7j2 = người, fu7z = phương").replace("uogg... = uông, ", "ugg = uông, ").as_str(), [38, 74, 585, 110]);
        label(2, t("Hoặc chỉ bật từng phần:", "Or turn on single parts:"), [20, 200, 400, 18]);
        for (i, f) in [F::QuickStart, F::QuickEnd, F::AutoSac, F::QuickDouble].into_iter().enumerate() { flag(2, f, 20, 222 + 26 * i as i32, 500); }
        label(2, t("Gõ thử ở đây:", "Try it here:"), [20, 340, 200, 18]);
        area(2, TRY, [20, 360, 600, 62]);

        // Phím tắt
        for (i, a) in ACTIONS.iter().enumerate() {
            let (x, y) = (20 + 306 * (i as i32 / 9), 50 + 36 * (i as i32 % 9));
            label(3, t(a.1, a.2), [x, y + 5, 172, 18]);
            button(3, "", HOTKEY + i as i32, [x + 174, y, 120, 26]);
        }
        label(3, t("Bấm vào một ô rồi nhấn tổ hợp mới. Delete: bỏ phím tắt. Esc: hủy. Hai chức năng không thể dùng chung một phím.",
            "Click a button, then press the new keys. Delete: clear. Esc: cancel. Two functions cannot share a hotkey."), [20, 388, 600, 34]);

        // Ứng dụng
        for (f, x, y, wd) in [(F::PerApp, 20, 48, 310), (F::Cjk, 340, 48, 290), (F::Yield, 20, 72, 310), (F::MacrosOff, 340, 72, 290), (F::Clip, 20, 96, 600)] { flag(4, f, x, y, wd); }
        label(4, t("Cấu hình riêng", "Per-application settings"), [20, 126, 300, 18]);
        make(4, "LISTBOX", "", 0x21_0181, 0x200, RULES, [20, 146, 320, 278]);
        tell(RULES, 0x192, 1, &72i32 as *const i32 as isize);
        label(4, t("Ứng dụng (chọn hoặc nhập tên .exe)", "Application (pick or type the .exe)"), [360, 126, 260, 18]);
        make(4, "COMBOBOX", "", 0x21_0042, 0, APPS, [360, 146, 260, 300]);
        for (c, s) in [t("Anh/Việt", "V/E mode"), t("Kiểu gõ", "Input method"), t("Bảng mã", "Charset"), t("Cách gửi chữ", "How to send text")].iter().enumerate() {
            let y = 178 + 47 * c as i32;
            label(4, s, [360, y, 260, 18]);
            combo(4, RULE + c as i32, [360, y + 19, 260, 300]);
            for i in 0..Rule::count(c) { add(RULE + c as i32, Rule::label(c, i, en)); }
            tell(RULE + c as i32, 0x14E, 0, 0);
        }
        button(4, t("Lưu", "Save"), RULE_SAVE, [360, 394, 125, 28]);
        button(4, t("Xóa", "Delete"), RULE_DEL, [495, 394, 125, 28]);

        // Chuyển mã
        label(5, t("Nguồn", "From"), [20, 52, 62, 18]);
        combo(5, FROM, [84, 48, 196, 300]);
        add(FROM, t("Tự nhận biết", "Detect"));
        label(5, t("Đích", "To"), [300, 52, 40, 18]);
        combo(5, TO, [340, 48, 210, 300]);
        for c in Charset::ALL { add(FROM, name(c.2, en)); add(TO, name(c.2, en)); }
        label(5, t("Kiểu chữ", "Case"), [20, 84, 62, 18]);
        combo(5, CASE, [84, 80, 196, 300]);
        for s in [t("Giữ nguyên", "Keep"), t("CHỮ HOA", "UPPERCASE"), t("chữ thường", "lowercase"), t("Hoa Đầu Từ", "Title Case"), t("Hoa đầu câu", "Sentence case")] { add(CASE, s); }
        flag(5, F::StripConv, 340, 82, 200);
        area(5, SRC, [20, 114, 600, 130]);
        button(5, t("Chuyển chữ ở trên", "Convert text above"), CONV, [20, 252, 150, 26]);
        button(5, t("Chuyển clipboard", "Convert clipboard"), CONV_CLIP, [180, 252, 150, 26]);
        button(5, t("Chuyển tệp...", "Convert file..."), CONV_FILE, [340, 252, 150, 26]);
        area(5, DST, [20, 286, 600, 136]);

        // Kiểu gõ riêng
        label(6, t("Nhập các phím cho từng tác dụng. Mỗi phím chỉ dùng cho một tác dụng.", "Enter the keys for each effect. A key can only have one effect."), [20, 50, 600, 18]);
        for (i, f) in FUNCS.iter().enumerate() {
            let (x, y) = (20 + 306 * (i as i32 / 11), 76 + 28 * (i as i32 % 11));
            label(6, name(f.1, en), [x, y + 3, 180, 18]);
            edit(6, KEYS + i as i32, [x + 184, y, 108, 23]);
        }
        button(6, t("Lấy từ kiểu gõ đang chọn", "Copy current method"), LOAD_KEYS, [20, 394, 190, 26]);
        button(6, t("Gõ bằng kiểu này", "Use this method"), USE_KEYS, [220, 394, 150, 26]);

        // Hệ thống
        check(7, t("Khởi động cùng Windows", "Start with Windows"), AUTO, [20, 50, 500, 20]);
        for (i, f) in [F::ShowPanel, F::Admin, F::Beep, F::BeepBad, F::English].into_iter().enumerate() { flag(7, f, 20, 74 + 24 * i as i32, 500); }
        for (i, (s, id)) in [(t("Chạy lại với quyền quản trị", "Restart as administrator"), ADMIN), (t("Kiểm tra bộ gõ khác", "Check other input methods"), RIVALS),
            (t("Mở thư mục cấu hình", "Open settings folder"), FOLDER),
            (t("Đặt lại mặc định", "Reset to defaults"), RESET)].into_iter().enumerate() {
            button(7, s, id, [20 + 250 * (i as i32 % 2), 214 + 38 * (i as i32 / 2), 236, 28]);
        }
        label(7, t("Cần quyền quản trị để gõ trong ứng dụng chạy bằng quyền Admin.", "Administrator rights are needed to type in applications that run as administrator."), [20, 300, 600, 18]);

        // Nhập, xuất
        label(8, t("Chọn các phần cần nhập hoặc xuất. Tất cả nằm trong một tệp, chép sang máy khác dùng được.", "Choose what to import or export. Everything goes into one file you can copy to another computer."), [20, 50, 600, 18]);
        for (i, p) in PARTS.iter().enumerate() { check(8, t(p.0, p.1), PART + i as i32, [20, 78 + 26 * i as i32, 600, 20]); if !reuse { tell(PART + i as i32, 0xF1, 1, 0); } }
        button(8, t("Xuất ra tệp...", "Export to file..."), SAVE_ALL, [20, 246, 190, 32]);
        button(8, t("Nhập từ tệp...", "Import from file..."), LOAD_ALL, [220, 246, 190, 32]);
        check(8, t("Khi nhập, xóa hết mục gõ tắt đang có (không chọn thì gộp thêm vào)", "When importing, remove existing macros first (otherwise they are merged)"), CLEAR, [20, 292, 600, 20]);
        label(8, t("Nhập được cả tệp daukey.ini và tệp gõ tắt của UniKey.\nCấu hình trước khi nhập được giữ trong tệp truoc-khi-nhap.txt ở thư mục cấu hình.",
            "Also reads daukey.ini and UniKey macro files.\nThe settings in use before an import are kept in truoc-khi-nhap.txt in the settings folder."), [20, 326, 600, 40]);

        // Thông tin
        label(9, &format!("Dấu Key {}  •  {}  •  {}", env!("CARGO_PKG_VERSION"), env!("DAUKEY_DATE"), t("Giấy phép MIT", "MIT License")), [20, 52, 420, 18]);
        button(9, t("Trang mã nguồn", "Source code page"), SOURCE, [460, 47, 160, 26]);
        label(9, t("Quyền riêng tư: Dấu Key không lưu và không gửi đi nội dung bạn gõ. Dấu Key chỉ nối mạng khi bạn bật \
            hoặc bấm kiểm tra bản mới, để hỏi GitHub danh sách phiên bản, và không gửi kèm thông tin về bạn. Ứng dụng không tự tải hay tự cài.",
            "Privacy: Dấu Key does not store or send what you type. It only uses the network when you turn on or click the check for new \
            versions, to ask GitHub for the list of versions, and sends no information about you. It never downloads or installs by itself."), [20, 80, 600, 54]);
        for (i, f) in [F::Update, F::Beta].into_iter().enumerate() { flag(9, f, 20, 140 + 24 * i as i32, 430); }
        button(9, t("Kiểm tra ngay", "Check now"), CHECK_NEW, [460, 138, 160, 26]);
        label(9, t("Lịch sử phiên bản", "Release history"), [20, 194, 300, 18]);
        make(9, "EDIT", "", 0x21_0844, 0x200, HISTORY, [20, 214, 600, 210]);
        tell(HISTORY, 0xC, 0, w(t(include_str!(concat!(env!("OUT_DIR"), "/lich-su.vi.txt")), include_str!(concat!(env!("OUT_DIR"), "/lich-su.en.txt")))).as_ptr() as isize);

        button(99, t("Thoát Dấu Key", "Exit Dấu Key"), QUIT, [20, 442, 120, 28]);
        // Nút mang tên ngôn ngữ sẽ chuyển sang.
        button(99, t("English interface", "Giao diện tiếng Việt"), LANGUAGE, [150, 442, 150, 28]);
        for (i, x) in THEMES.iter().enumerate() { make(99, "BUTTON", t(x.1, x.2), 0x1_000B, 0, THEME + i as i32, [314 + 32 * i as i32, 442, 28, 28]); }
        // Chú thích khi rê chuột. Nút biểu tượng cũng mang chữ này để trình đọc màn hình đọc được.
        if want.contains(&99) {
            let tip = CreateWindowExW(8, w("tooltips_class32").as_ptr(), core::ptr::null(), 0x8000_0003, 0, 0, 0, 0, d, 0, inst, 0);
            SendMessageW(tip, 0x30, font as usize, 0);
            ui(|u| u.tip = tip);
        }
        let tip = ui(|u| u.tip);
        let hint = |id: i32, s: &str| {
            let s = w(s);
            let i = TOOLINFO { size: core::mem::size_of::<TOOLINFO>() as u32, flags: 0x11, hwnd: d, id: GetDlgItem(d, id) as usize, rc: RECT::default(), inst: 0, text: s.as_ptr(), l: 0 };
            SendMessageW(tip, if reuse { 0x439 } else { 0x432 }, 0, &i as *const _ as isize);
        };
        if reuse || want.contains(&99) { for (i, x) in THEMES.iter().enumerate() { hint(THEME + i as i32, t(x.1, x.2)); }
        hint(LANGUAGE, t("Đổi giao diện sang tiếng Anh", "Switch the interface to Vietnamese")); }
        if reuse || want.contains(&0) { hint(MODE, t("Bấm để đổi Việt / Anh", "Click to switch")); }
        button(99, t("Hướng dẫn", "User guide"), GUIDE, [414, 442, 90, 28]);
        button(99, t("Đóng", "Close"), CLOSE, [510, 442, 110, 28]);
    }
}

/// true: thẻ vừa được tạo, nội dung đã mới.
fn show(page: usize) -> bool {
    let new = ensure(page);
    let items: Vec<(usize, H)> = ui(|u| { u.page = page; u.items.clone() });
    msg(TAB, 0x130C, page, 0);
    for (p, h) in items { if p != 99 { unsafe { ShowWindow(h, if p == page { 5 } else { 0 }); } } }
    if page == 4 { running(); }
    new
}

/// Danh sách ứng dụng có cửa sổ đang mở.
fn running() {
    unsafe extern "system" fn each(h: H, l: isize) -> i32 {
        if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 {
            let v = &mut *(l as *mut Vec<String>);
            let e = typing::exe_of(h);
            if !e.is_empty() && e != "daukey.exe" && !v.contains(&e) { v.push(e); }
        }
        1
    }
    let mut v: Vec<String> = vec![];
    unsafe { EnumWindows(each, &mut v as *mut _ as isize); }
    v.sort();
    msg(APPS, 0x14B, 0, 0);
    for e in v { msg(APPS, 0x143, 0, w(&e).as_ptr() as isize); }
}

fn refresh() {
    if hwnd() == 0 { return; }
    let Some((flags, m, c, conv, keep, file, custom, keys, cap)) = app(|a| (a.cfg.flags, a.cfg.method, a.cfg.charset, a.cfg.conv,
        a.cfg.keep.join(" "), a.cfg.macro_file.rsplit('\\').next().unwrap_or("").to_string(), a.cfg.custom.clone(), a.cfg.keys, typing(|t| t.capture).flatten())) else { return };
    ui(|u| u.loading = true);
    for (i, f) in flags.iter().enumerate() { msg(FLAG + i as i32, 0xF1, *f as usize, 0); }
    msg(METHOD, 0x14E, Method::LIST.iter().position(|x| x.0 == m).unwrap_or(0), 0);
    msg(CHARSET, 0x14E, Charset::ALL.iter().position(|x| x.0 == c).unwrap_or(0), 0);
    for (id, v) in [(FROM, conv[0]), (TO, conv[1]), (CASE, conv[2])] { msg(id, 0x14E, v, 0); }
    for (id, v) in [(KEEP, keep), (MACRO_NAME, file)] { if text(id) != v { put(id, &v); } }
    for (i, f) in FUNCS.iter().enumerate() { let v = custom.keys(f.2); if text(KEYS + i as i32) != v { put(KEYS + i as i32, &v); } }
    for i in 0..ACTIONS.len() {
        put(HOTKEY + i as i32, &if cap == Some(i) { t("Nhấn phím mới...", "Press keys...").to_string() }
            else { keys.get(i).map(|h| h.to_string()).unwrap_or(t("(chưa đặt)", "(none)").into()) });
    }
    msg(AUTO, 0xF1, autostart() as usize, 0);
    mode_changed();
    fill_macros();
    fill_rules();
    ui(|u| u.loading = false);
}
/// Đổ lại một danh sách, giữ vị trí cuộn.
fn fill(id: i32, page: usize, rows: &[Vec<u16>]) {
    if item(id) == 0 { return; } // thẻ chưa mở
    let top = msg(id, 0x18E, 0, 0);
    msg(id, 0x0B, 0, 0);
    msg(id, 0x184, 0, 0);
    for r in rows { msg(id, 0x180, 0, r.as_ptr() as isize); }
    msg(id, 0x197, top as usize, 0);
    msg(id, 0x0B, 1, 0);
    unsafe { ShowWindow(item(id), if ui(|u| u.page) == page { 5 } else { 0 }); }
}
fn fill_macros() {
    let rows = app(|a| a.table.items.iter().map(|(k, v)| w(&format!("{k}\t{}", v.replace('\n', " ¶ ")))).collect::<Vec<_>>()).unwrap_or_default();
    fill(LIST, PAGE_MACROS, &rows);
}
fn fill_rules() {
    let rows = app(|a| {
        let en = a.cfg.on(F::English);
        a.cfg.apps.iter().map(|r| {
            let own: Vec<&str> = (0..N_COL).filter(|&c| r.v[c] > 0).map(|c| Rule::label(c, r.v[c], en)).collect();
            w(&format!("{}\t{}", r.exe, own.join("; ")))
        }).collect::<Vec<_>>()
    }).unwrap_or_default();
    fill(RULES, 4, &rows);
}
fn edit_macros(f: impl FnOnce(&mut MacroTable) -> bool) -> bool {
    let ok = app(|a| { let ok = f(&mut a.table); if ok { a.cfg.save_macros(&a.table); a.sync_table(); } ok }).unwrap_or(false);
    if ok { fill_macros(); }
    ok
}

/// Hộp chọn tệp của Windows.
fn pick(save: bool, name: &str) -> Option<String> {
    let mut buf = vec![0u16; 1024];
    for (i, c) in name.encode_utf16().enumerate() { buf[i] = c; }
    let filter = w(if ui(|u| u.page) == 5 { "*.txt; *.rtf\0*.txt;*.rtf\0*.*\0*.*\0" } else { "*.txt; *.ini\0*.txt;*.ini\0*.*\0*.*\0" });
    let ext = w("txt");
    unsafe {
        let mut o: OPENFILENAME = core::mem::zeroed();
        o.size = core::mem::size_of::<OPENFILENAME>() as u32;
        o.owner = hwnd();
        o.filter = filter.as_ptr();
        o.file = buf.as_mut_ptr();
        o.n = 1024;
        o.ext = ext.as_ptr();
        o.flags = if save { 0x80806 } else { 0x81804 }; // hỏi trước khi ghi đè; tệp phải tồn tại
        (if save { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) } != 0).then(|| from_w(&buf))
    }
}
/// Đổi giao diện giữa tiếng Việt và tiếng Anh; bảng đang mở được dựng lại.
pub fn switch_language() {
    app(|a| { let on = a.cfg.on(F::English); a.cfg.set(F::English, !on); });
    let h = hwnd();
    if h != 0 { unsafe { restyle(h, true); } }
    save_later();
}
/// Ghi tệp và đổi biểu tượng khay sau khi hiệu ứng đã xong, để không làm khựng.
pub fn save_later() {
    ui(|u| u.unsaved = true);
    let h = hwnd();
    if h != 0 { unsafe { SetTimer(h, SAVE_TIMER, 400, 0); } } else { flush(); }
}
/// Ghi ngay phần đang chờ. Gọi khi đóng bảng và khi thoát.
pub fn flush() {
    if ui(|u| core::mem::take(&mut u.unsaved)) { app(|a| { a.cfg.save(); a.tray(1); }); }
}
fn saved(path: &str, s: &str) {
    if rt::write(path, s.as_bytes()) { note(&format!("{}\n{path}", t("Đã xuất ra tệp:", "Exported to:"))); }
    else { note(t("Không ghi được tệp.", "Cannot write the file.")); }
}
fn parts() -> Parts { core::array::from_fn(|i| msg(PART + i as i32, 0xF0, 0, 0) == 1) }
fn export_all() {
    let parts = parts();
    if !parts.contains(&true) { return note(t("Hãy chọn ít nhất một phần.", "Choose at least one part.")); }
    let Some(path) = pick(true, "daukey-cau-hinh.txt") else { return };
    saved(&path, &app(|a| a.cfg.export(parts, &a.table)).unwrap_or_default());
}
fn import_all() {
    let Some(path) = pick(false, "") else { return };
    let f = Import::read(&rt::read(&path).unwrap_or_default());
    let want = parts();
    let parts: Parts = core::array::from_fn(|i| want[i] && f.has[i]);
    if !parts.contains(&true) { return note(t("Tệp không có phần nào đang được chọn.", "The file has none of the chosen parts.")); }
    let clear = msg(CLEAR, 0xF0, 0, 0) == 1;
    let mut s: String = t("Nhập các phần sau và thay cho cấu hình đang dùng?", "Import these parts over the current settings?").into();
    for (i, p) in PARTS.iter().enumerate().filter(|x| parts[x.0]) {
        s += &format!("\n•  {}", t(p.0, p.1));
        if i == MACRO_PART { s += &format!(": {} {}", f.macros.len(), if clear { t("mục, xóa các mục đang có", "entries, existing ones removed") } else { t("mục, gộp thêm vào", "entries, merged") }); }
    }
    if !ask(&s) { return; }
    app(|a| {
        rt::write(&format!("{}\\truoc-khi-nhap.txt", a.cfg.dir), a.cfg.export([true; PARTS.len()], &a.table).as_bytes());
        a.sync_viet();
        a.cfg = a.cfg.import(&f, parts);
        if parts[MACRO_PART] {
            if clear { a.table = MacroTable::default(); }
            a.table.merge(f.macros);
            a.cfg.save_macros(&a.table);
            a.sync_table();
        }
        a.apply();
    });
    note(t("Đã nhập xong.", "Import finished."));
    // Ngôn ngữ giao diện có thể đã đổi. Dựng lại sau khi hộp thông báo đóng, vì hộp thuộc về cửa sổ này.
    unsafe { PostMessageW(hwnd(), WM_REBUILD, 0, 0); }
}
fn convert_file() {
    let Some(src) = pick(false, "") else { return };
    let Some(bytes) = rt::read_bytes(&src) else { return note(t("Không đọc được tệp.", "Cannot read the file.")) };
    let Some((conv, strip)) = app(|a| (a.cfg.conv, a.cfg.on(F::StripConv))) else { return };
    // Tệp phông chữ cũ không phải UTF-8: mỗi byte là một ký tự.
    let wide = bytes.starts_with(&[0xFF, 0xFE]);
    let old = !wide && core::str::from_utf8(&bytes).is_err();
    let input = if old { bytes.iter().map(|&b| charset::byte_char(b)).collect() } else { rt::read(&src).unwrap_or_default() };
    let rtf = input.trim_start().starts_with("{\\rtf");
    let name = src.rsplit('\\').next().unwrap_or("");
    let base = name.rsplit_once('.').map_or(name, |x| x.0);
    let d = clip::tool(&clip::Data { text: if rtf { String::new() } else { input.clone() }, rtf: rtf.then_some(input) }, conv, strip);
    let Some(dst) = pick(true, &format!("{base}-moi.{}", if rtf { "rtf" } else { "txt" })) else { return };
    let one = |s: &str| s.chars().map(|c| charset::char_byte(c).unwrap_or(b'?')).collect::<Vec<u8>>();
    let data: Vec<u8> = if let Some(r) = d.rtf { one(&r) } else if Charset::ALL[conv[1]].0.is_bytes() { one(&d.text) }
        else { [0xEF, 0xBB, 0xBF].into_iter().chain(d.text.bytes()).collect() };
    note(if rt::write(&dst, &data) { t("Đã chuyển xong.", "Done.") } else { t("Không ghi được tệp.", "Cannot write the file.") });
}
fn read_keys() -> Keymap {
    let mut s = String::new();
    for (i, f) in FUNCS.iter().enumerate() {
        for c in text(KEYS + i as i32).chars().filter(|c| !c.is_whitespace()) { s += &format!("{c}={} ", f.0); }
    }
    Keymap::parse(&s)
}
fn save_keys() {
    let k = read_keys();
    change(|c| c.custom = k);
    refresh();
}

pub fn finish_capture(i: usize, l: isize) {
    if l >= 0 {
        let h = (l != 0).then_some(Hotkey { mods: (l >> 8) as u8, key: l as u8 });
        let r = app(|a| { let r = a.cfg.keys.set(i, h); a.sync_viet(); if r.is_ok() { a.apply(); } r });
        match r {
            Some(Err(SetError::UsedBy(j))) => note(&format!("{} \"{}\".", t("Hãy chọn phím khác. Phím tắt này đang dùng cho", "Already used for"), t(ACTIONS[j].1, ACTIONS[j].2))),
            Some(Err(SetError::Unusable)) => note(t("Phím tắt cần có Ctrl, Alt hoặc Win, hoặc là F1 đến F12.", "A hotkey needs Ctrl, Alt or Win, or is F1 to F12.")),
            _ => {}
        }
    }
    refresh();
}

fn command(id: i32, code: usize) {
    if ui(|u| u.loading) { return; }
    let sel = |id| msg(id, 0x147, 0, 0).max(0) as usize;
    match (id, code) {
        (CLOSE, _) => close(),
        (QUIT, 0) => unsafe { PostQuitMessage(0) },
        // 5 là bấm nhanh hai lần: mỗi lần bấm vẫn là một lần đổi.
        (MODE, 0 | 5) => { typing(|t| t.toggle()); }
        (_, 0) if (FLAG..FLAG + FLAGS.len() as i32).contains(&id) => {
            let i = (id - FLAG) as usize;
            let on = msg(id, 0xF0, 0, 0) == 1;
            change(|c| c.flags[i] = on);
            if i == F::Update as usize && on { update::start(false); }
            if i == F::English as usize { unsafe { PostMessageW(hwnd(), WM_REBUILD, 0, 0); } }
        }
        (_, 0) if (HOTKEY..HOTKEY + ACTIONS.len() as i32).contains(&id) => {
            typing(|t| t.capture = Some((id - HOTKEY) as usize));
            refresh();
            unsafe { SetFocus(hwnd()); }
        }
        (_, 0x200) if (KEYS..KEYS + FUNCS.len() as i32).contains(&id) => save_keys(),
        (METHOD, 1) => { let i = sel(METHOD); change(|c| c.method = Method::LIST[i].0); }
        (CHARSET, 1) => { let i = sel(CHARSET); change(|c| c.charset = Charset::ALL[i].0); }
        (KEEP, 0x200) => { let s = text(KEEP); change(|c| c.set_keep(&s)); }
        // Tên tệp .exe không phải tiếng Việt: để phím đi thẳng khi con trỏ ở ô này.
        (APPS, 3) => { typing(|t| t.plain = true); }
        (APPS, 4) => { typing(|t| t.plain = false); }
        (RULES, 1) => {
            let i = msg(RULES, 0x188, 0, 0);
            if let Some(Some(r)) = app(|a| a.cfg.apps.get(i as usize).cloned()) {
                put(APPS, &r.exe);
                for c in 0..N_COL { msg(RULE + c as i32, 0x14E, r.v[c], 0); }
            }
        }
        (RULE_SAVE | RULE_DEL, 0) => {
            let mut exe = text(APPS).trim().to_lowercase().replace([',', '|'], "");
            if !exe.is_empty() && !exe.ends_with(".exe") { exe += ".exe"; }
            if exe.is_empty() { return note(t("Hãy chọn hoặc nhập tên ứng dụng.", "Pick or type an application.")); }
            let mut v = [0; N_COL];
            if id == RULE_SAVE { for (c, x) in v.iter_mut().enumerate() { *x = sel(RULE + c as i32); } }
            change(|c| c.set_rule(Rule { exe, v }));
            refresh();
        }
        (LIST, 1) => {
            let i = msg(LIST, 0x188, 0, 0);
            if let Some(Some((k, v))) = app(|a| a.table.items.get(i as usize).cloned()) { put(SHORT, &k); put(FULL, &v.replace('\n', "\r\n")); }
        }
        // Enter trong ô nhập gửi lệnh 1.
        (ADD | 1, 0) if ui(|u| u.page) == PAGE_MACROS => {
            let (k, v) = (text(SHORT), text(FULL));
            if edit_macros(|t| t.set(&k, &v)) { put(SHORT, ""); put(FULL, ""); unsafe { SetFocus(item(SHORT)); } }
            else { note(t("Chữ viết tắt không được trống, không có dấu cách, dấu \"=\" hay \":\". Nội dung không được trống.", "The short form must not be empty or contain spaces, \"=\" or \":\". The text must not be empty.")); }
        }
        (DEL, 0) => { let k = text(SHORT).to_lowercase(); if edit_macros(|t| { let n = t.len(); t.remove(&k); t.len() < n }) { put(SHORT, ""); put(FULL, ""); } }
        (IMPORT, 0) => if let Some(s) = pick(false, "").and_then(|p| rt::read(&p)) {
            let new = MacroTable::parse(&s);
            let n = new.len();
            edit_macros(|t| { t.merge(new); n > 0 });
            note(&format!("{} {n}", t("Số mục đã đọc từ tệp:", "Entries read:")));
        },
        (EXPORT, 0) => if let Some(p) = pick(true, "gotat.txt") {
            let s = app(|a| a.table.text()).unwrap_or_default();
            saved(&p, &s);
        },
        (MACRO_FILE, 0) => if let Some(p) = pick(false, "") {
            app(|a| {
                a.cfg.macro_file = p.strip_prefix(&(a.cfg.dir.clone() + "\\")).filter(|f| !f.contains('\\')).unwrap_or(&p).into();
                a.table = a.cfg.macros();
                a.sync_table();
                a.apply();
            });
            refresh();
        },
        (THEME..=102, 0) => {
            let i = (id - THEME) as usize;
            if app(|a| a.cfg.theme) == Some(i) { return; }
            app(|a| a.cfg.theme = i);
            theme::menus(i);
            unsafe { restyle(hwnd(), false); }
            save_later();
        }
        (LANGUAGE, 0) => switch_language(),
        (GUIDE, 0) => guide(),
        (SOURCE, 0) => update::source_page(),
        (CHECK_NEW, 0) => update::start(true),
        (SAVE_ALL, 0) => export_all(),
        (LOAD_ALL, 0) => import_all(),
        (FROM | TO | CASE, 1) => { let v = [sel(FROM), sel(TO), sel(CASE)]; change(|c| c.conv = v); }
        (CONV | CONV_CLIP, 0) => {
            let Some((c, s)) = app(|a| (a.cfg.conv, a.cfg.on(F::StripConv))) else { return };
            if id == CONV { put(DST, &clip::tool(&clip::Data { text: text(SRC), rtf: None }, c, s).text); }
            else if let Some(x) = clip::get() {
                let out = clip::tool(&x, c, s);
                clip::set(&out);
                put(SRC, &x.text); put(DST, &out.text);
            } else { note(t("Clipboard không có chữ.", "The clipboard has no text.")); }
        }
        (CONV_FILE, 0) => convert_file(),
        (LOAD_KEYS, 0) => { change(|c| if c.method != Method::Custom { c.custom = Keymap::parse(&c.method.keymap().text()); }); refresh(); }
        (USE_KEYS, 0) => {
            save_keys();
            change(|c| c.method = Method::Custom);
            refresh();
            note(t("Đang gõ bằng kiểu gõ riêng. Chọn lại kiểu khác ở thẻ \"Gõ chữ\".", "Now using your custom method. Choose another one on the Typing tab."));
        }
        (AUTO, 0) => set_autostart(msg(AUTO, 0xF0, 0, 0) == 1),
        (ADMIN, 0) => restart_as_admin(),
        (RIVALS, 0) => if rivals::find().is_empty() { note(t("Không có bộ gõ nào khác đang chạy.", "No other input method is running.")); } else if !rivals::resolve(app(|a| a.cfg.on(F::English)) == Some(true)) { unsafe { PostQuitMessage(0) } },
        (FOLDER, 0) => { let d = app(|a| a.cfg.dir.clone()).unwrap_or_default(); rt::open("open", &d, ""); }
        (RESET, 0) => if ask(t("Đặt lại mọi tùy chọn và phím tắt? Bảng gõ tắt được giữ nguyên.", "Reset all options and hotkeys? Macros are kept.")) {
            change(|c| { let dir = c.dir.clone(); *c = Config::defaults(); c.dir = dir; });
            refresh();
        },
        _ => {}
    }
}
/// Mở hướng dẫn của đúng phiên bản này, nhúng sẵn trong tệp chạy nên không cần mạng.
pub fn guide() {
    let (name, page) = if app(|a| a.cfg.on(F::English)) == Some(true) { ("en", include_str!(concat!(env!("OUT_DIR"), "/huong-dan.en.html"))) }
        else { ("vi", include_str!(concat!(env!("OUT_DIR"), "/huong-dan.vi.html"))) };
    let dir = rt::env("TEMP").unwrap_or_else(rt::exe_dir);
    let p = format!("{dir}\\DauKey-huong-dan-{}.{name}.html", env!("CARGO_PKG_VERSION"));
    if rt::write(&p, page.as_bytes()) { rt::browse(&p); } else { note(&format!("{} {p}", t("Không ghi được tệp", "Cannot write"))); }
}
fn close() {
    // Ô đang nhập dở được lưu khi mất con trỏ.
    unsafe { SetFocus(hwnd()); }
    typing(|t| t.capture = None);
    flush();
    unsafe { theme::fade_end(hwnd()); ShowWindow(hwnd(), 0); }
}

/// Đổi nền, và cả chữ nếu `words`, ngay trên các ô đang có. Không ô nào bị tạo lại nên nội dung nhập dở còn nguyên.
unsafe fn restyle(h: H, words: bool) {
    theme::fade_begin(h);
    let dark = theme::is_dark(app(|a| a.cfg.theme).unwrap_or(0));
    if dark != theme::dark() {
        theme::set_dark(dark);
        theme::title(h, dark);
        for c in skinned() { theme::skin(c); }
    }
    if words {
        // Ô có gắn cấu hình được lưu khi mất tiêu điểm.
        let focus = GetFocus();
        SetFocus(h);
        let rules: [usize; N_COL] = core::array::from_fn(|c| msg(RULE + c as i32, 0x147, 0, 0).max(0) as usize);
        SendMessageW(h, 0xB, 0, 0); // ngừng vẽ tới khi đổi xong mọi chữ
        ui(|u| u.loading = true);
        fill_window(h, &[]);
        for (c, i) in rules.iter().enumerate() { msg(RULE + c as i32, 0x14E, *i, 0); }
        refresh();
        if focus != 0 { SetFocus(focus); }
        SendMessageW(h, 0xB, 1, 0);
    }
    RedrawWindow(h, core::ptr::null(), 0, 0x585); // nền, viền và mọi ô, vẽ xong mới trở về
    theme::fade_go(h);
}

unsafe extern "system" fn proc_(h: H, m: u32, wp: usize, lp: isize) -> isize {
    if theme::dark() { if let Some(r) = theme::answer(h, m, wp, lp) { return r; } }
    match m {
        0x2B => {
            let i = &*(lp as *const DRAWITEM);
            if i.id as i32 == MODE { theme::toggle(i, viet(), mode_names()); return 1; }
            let kind = (i.id as i32 - THEME) as usize;
            theme::icon(i, kind, app(|a| a.cfg.theme) == Some(kind), theme::dark());
            return 1;
        }
        // Người dùng đổi nền của Windows.
        0x1A if app(|a| theme::is_dark(a.cfg.theme)).is_some_and(|d| d != theme::dark()) => restyle(h, false),
        0x113 if wp == theme::FADE_TIMER => theme::fade_step(h),
        0x113 if wp == SAVE_TIMER => { KillTimer(h, SAVE_TIMER); flush(); }
        // Cửa sổ di chuyển hay thu nhỏ thì bỏ hiệu ứng.
        3 | 5 => { theme::fade_end(h); return DefWindowProcW(h, m, wp, lp); }
        0x111 => command((wp & 0xFFFF) as i32, wp >> 16),
        0x4E if lp != 0 && (*(lp as *const NMHDR)).code == -551 => { let p = msg(TAB, 0x130B, 0, 0); show(p.max(0) as usize); }
        0x10 => close(),
        // Đổi sang cửa sổ khác thì thôi chờ phím tắt mới.
        6 if wp & 0xFFFF == 0 => { if typing(|t| t.capture.take().is_some()) == Some(true) { changed(); } return DefWindowProcW(h, m, wp, lp); }
        WM_REFRESH => refresh(),
        WM_REBUILD => restyle(h, true),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}
/// Mở trang ứng với một chức năng có phím tắt.
pub fn open_for(action: usize) { open(act_page(action)); }
