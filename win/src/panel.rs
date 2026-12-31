//! Bảng điều khiển: mọi tùy chọn trong một cửa sổ, đổi là lưu và có tác dụng ngay.
use crate::{act_page, api::*, app, autostart, clip, config::{words, Config, ACTIONS, F, FLAGS}, exe_of, restart_as_admin, rivals, rt, set_autostart};
use daukey_core::{charset, hotkeys::{Hotkey, SetError}, Charset, Keymap, MacroTable, Method, FUNCS};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};
use core::cell::RefCell;

struct Ui { hwnd: H, page: usize, items: Vec<(usize, H)>, loading: bool }
struct Cell(RefCell<Ui>);
unsafe impl Sync for Cell {} // chỉ luồng chính dùng
static UI: Cell = Cell(RefCell::new(Ui { hwnd: 0, page: 0, items: Vec::new(), loading: false }));
fn ui<R>(f: impl FnOnce(&mut Ui) -> R) -> R { f(&mut UI.0.borrow_mut()) }
pub fn hwnd() -> H { ui(|u| u.hwnd) }

pub const PAGE_MACROS: usize = 1;
pub const PAGE_CONVERT: usize = 5;
const PAGES: [(&str, &str); 8] = [("Gõ chữ", "Typing"), ("Gõ tắt", "Macros"), ("Tốc ký", "Shorthand"), ("Phím tắt", "Hotkeys"),
    ("Ứng dụng", "Applications"), ("Chuyển mã", "Convert"), ("Kiểu gõ riêng", "Custom method"), ("Hệ thống", "System")];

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
const APPS: i32 = 40;
const EXCLUDE: i32 = 41;
const SUGGEST: i32 = 42;
const ADD_EX: i32 = 43;
const ADD_SU: i32 = 44;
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
const CLOSE: i32 = 2;
const QUIT: i32 = 80;
const WM_REFRESH: u32 = 0x8010;
/// Dựng lại cửa sổ bằng ngôn ngữ khác.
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
fn note(s: &str) { unsafe { MessageBoxW(hwnd(), w(s).as_ptr(), w("Dấu Key").as_ptr(), 0x40); } }
fn ask(s: &str) -> bool { unsafe { MessageBoxW(hwnd(), w(s).as_ptr(), w("Dấu Key").as_ptr(), 0x24) == 6 } }
/// Đổi cấu hình, lưu và áp dụng ngay.
fn change(f: impl FnOnce(&mut Config)) { app(|a| { f(&mut a.cfg); a.apply(); }); }

/// Vẽ lại các ô theo cấu hình hiện tại; gọi được từ bất kỳ đâu.
pub fn changed() { let h = UI.0.try_borrow().map_or(0, |u| u.hwnd); if h != 0 { unsafe { PostMessageW(h, WM_REFRESH, 0, 0); } } }

pub fn open(page: usize) {
    if hwnd() != 0 {
        show(page);
        unsafe { ShowWindow(hwnd(), 9); SetForegroundWindow(hwnd()); }
        return;
    }
    build();
    show(page);
    refresh();
    unsafe { ShowWindow(hwnd(), 5); SetForegroundWindow(hwnd()); }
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
        let font = CreateFontW(-px(12), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe UI").as_ptr());
        let mut r = RECT { l: 0, t: 0, r: px(640), b: px(480) };
        const STYLE: u32 = 0x00CA_0000; // tiêu đề, đóng, thu nhỏ
        AdjustWindowRect(&mut r, STYLE, 0);
        let (ww, hh) = (r.r - r.l, r.b - r.t);
        let (x, y) = ((GetSystemMetrics(0) - ww) / 2, (GetSystemMetrics(1) - hh).max(0) / 2);
        let d = CreateWindowExW(0x10000, class.as_ptr(), w(t("Dấu Key - Bảng điều khiển", "Dấu Key - Control panel")).as_ptr(), STYLE, x, y, ww, hh, 0, 0, inst, 0);
        ui(|u| { u.hwnd = d; u.items.clear(); });

        let make = |p: usize, class: &str, label: &str, style: u32, ex: u32, id: i32, r: [i32; 4]| {
            // Trang 99: luôn hiện (thanh thẻ và nút dưới cùng).
            let vis = if p == 99 { 0x1000_0000 } else { 0 };
            let c = CreateWindowExW(ex, w(class).as_ptr(), w(label).as_ptr(), 0x4000_0000 | vis | style, px(r[0]), px(r[1]), px(r[2]), px(r[3]), d, id as H, inst, 0);
            SendMessageW(c, 0x30, font as usize, 1);
            ui(|u| u.items.push((p, c)));
        };
        let label = |p, s: &str, r| make(p, "STATIC", s, 0, 0, 0, r);
        let button = |p, s: &str, id, r| make(p, "BUTTON", s, 0x1_0000, 0, id, r);
        let check = |p, s: &str, id, r| make(p, "BUTTON", s, 0x1_0003, 0, id, r);
        let flag = |p, f: F, x, y, wd| { let i = f as usize; check(p, t(FLAGS[i].1, FLAGS[i].2), FLAG + i as i32, [x, y, wd, 20]) };
        let edit = |p, id, r| make(p, "EDIT", "", 0x1_0080, 0x200, id, r);
        let area = |p, id, r| make(p, "EDIT", "", 0x21_1044, 0x200, id, r);
        let combo = |p, id, r: [i32; 4]| make(p, "COMBOBOX", "", 0x21_0003, 0, id, r);
        let add = |id: i32, s: &str| { SendMessageW(GetDlgItem(d, id), 0x143, 0, w(s).as_ptr() as isize); };

        make(99, "SysTabControl32", "", 0x1_0000, 0, TAB, [8, 8, 624, 26]);
        for (i, p) in PAGES.iter().enumerate() {
            let s = w(t(p.0, p.1));
            let it = TCITEM { mask: 1, state: 0, smask: 0, text: s.as_ptr(), max: 0, image: 0, l: 0 };
            SendMessageW(GetDlgItem(d, TAB), 0x133E, i, &it as *const _ as isize);
        }

        // Gõ chữ
        label(0, t("Kiểu gõ", "Input method"), [20, 52, 80, 20]);
        combo(0, METHOD, [105, 48, 200, 300]);
        for m in Method::LIST { add(METHOD, m.2); }
        label(0, t("Bảng mã", "Charset"), [325, 52, 70, 20]);
        combo(0, CHARSET, [395, 48, 225, 300]);
        for c in Charset::ALL { add(CHARSET, c.2); }
        for (i, f) in [F::Viet, F::Spell, F::Restore, F::Modern, F::Free].into_iter().enumerate() { flag(0, f, 20, 92 + 28 * i as i32, 295); }
        for (i, f) in [F::Brackets, F::AutoCap, F::DoubleSpace, F::Loose].into_iter().enumerate() { flag(0, f, 325, 92 + 28 * i as i32, 300); }
        flag(0, F::Keep, 20, 246, 600);
        area(0, KEEP, [20, 272, 600, 150]);

        // Gõ tắt
        for (i, f) in [F::Macros, F::MacrosAlways, F::MacrosCase].into_iter().enumerate() { flag(1, f, 20, 48 + 24 * i as i32, 400); }
        label(1, t("Viết tắt", "Short"), [20, 128, 100, 18]);
        label(1, t("Nội dung (\\n là xuống dòng)", "Expands to (\\n = new line)"), [130, 128, 300, 18]);
        edit(1, SHORT, [20, 146, 100, 24]);
        edit(1, FULL, [130, 146, 380, 24]);
        button(1, t("Thêm / Sửa", "Add / Update"), ADD, [520, 145, 100, 26]);
        make(1, "LISTBOX", "", 0x21_0181, 0x200, LIST, [20, 180, 490, 244]);
        SendMessageW(GetDlgItem(d, LIST), 0x192, 1, &72i32 as *const i32 as isize);
        button(1, t("Xóa", "Delete"), DEL, [520, 180, 100, 26]);
        button(1, t("Nhập tệp...", "Import..."), IMPORT, [520, 226, 100, 26]);
        button(1, t("Xuất tệp...", "Export..."), EXPORT, [520, 256, 100, 26]);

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
        for (i, f) in [F::PerApp, F::Clip].into_iter().enumerate() { flag(4, f, 20, 48 + 26 * i as i32, 600); }
        label(4, t("Ứng dụng đang chạy", "Running applications"), [20, 112, 150, 18]);
        combo(4, APPS, [170, 108, 220, 300]);
        button(4, t("Loại trừ", "Exclude"), ADD_EX, [400, 107, 100, 26]);
        button(4, t("Hủy gợi ý", "Autofill fix"), ADD_SU, [510, 107, 110, 26]);
        label(4, t("Không gõ tiếng Việt trong các ứng dụng này:", "Do not type Vietnamese in these applications:"), [20, 148, 600, 18]);
        area(4, EXCLUDE, [20, 168, 600, 96]);
        label(4, t("Ứng dụng có tự điền (Excel, trình duyệt): hủy gợi ý trước khi bỏ dấu", "Applications with autofill (Excel, browsers): cancel the suggestion first"), [20, 278, 600, 18]);
        area(4, SUGGEST, [20, 298, 600, 124]);

        // Chuyển mã
        label(5, t("Nguồn", "From"), [20, 52, 62, 18]);
        combo(5, FROM, [84, 48, 196, 300]);
        add(FROM, t("Tự nhận biết", "Detect"));
        label(5, t("Đích", "To"), [300, 52, 40, 18]);
        combo(5, TO, [340, 48, 210, 300]);
        for c in Charset::ALL { add(FROM, c.2); add(TO, c.2); }
        label(5, t("Kiểu chữ", "Case"), [20, 84, 62, 18]);
        combo(5, CASE, [84, 80, 196, 300]);
        for s in [t("Giữ nguyên", "Keep"), t("CHỮ HOA", "UPPERCASE"), t("chữ thường", "lowercase"), t("Hoa Đầu Từ", "Title Case"), t("Hoa đầu câu", "Sentence case")] { add(CASE, s); }
        flag(5, F::StripConv, 340, 82, 200);
        area(5, SRC, [20, 114, 600, 130]);
        button(5, t("Chuyển chữ ở trên", "Convert text above"), CONV, [20, 252, 150, 26]);
        button(5, t("Chuyển clipboard", "Convert clipboard"), CONV_CLIP, [180, 252, 150, 26]);
        button(5, t("Chuyển tệp .txt...", "Convert .txt file..."), CONV_FILE, [340, 252, 150, 26]);
        area(5, DST, [20, 286, 600, 136]);

        // Kiểu gõ riêng
        label(6, t("Nhập các phím cho từng tác dụng. Mỗi phím chỉ dùng cho một tác dụng.", "Enter the keys for each effect. A key can only have one effect."), [20, 50, 600, 18]);
        for (i, f) in FUNCS.iter().enumerate() {
            let (x, y) = (20 + 306 * (i as i32 / 11), 76 + 28 * (i as i32 % 11));
            label(6, f.1, [x, y + 3, 180, 18]);
            edit(6, KEYS + i as i32, [x + 184, y, 108, 23]);
        }
        button(6, t("Lấy từ kiểu gõ đang chọn", "Copy current method"), LOAD_KEYS, [20, 394, 190, 26]);
        button(6, t("Gõ bằng kiểu này", "Use this method"), USE_KEYS, [220, 394, 150, 26]);

        // Hệ thống
        check(7, t("Khởi động cùng Windows", "Start with Windows"), AUTO, [20, 50, 500, 20]);
        for (i, f) in [F::ShowPanel, F::Beep, F::English].into_iter().enumerate() { flag(7, f, 20, 78 + 28 * i as i32, 500); }
        button(7, t("Chạy lại với quyền quản trị", "Restart as administrator"), ADMIN, [20, 180, 230, 28]);
        label(7, t("Cần khi gõ trong ứng dụng chạy bằng quyền Admin.", "Needed to type in applications that run as administrator."), [262, 186, 360, 18]);
        button(7, t("Kiểm tra bộ gõ khác", "Check other input methods"), RIVALS, [20, 216, 230, 28]);
        button(7, t("Mở thư mục cấu hình", "Open settings folder"), FOLDER, [20, 252, 230, 28]);
        label(7, t("Chép daukey.ini và gotat.txt để sao lưu.", "Copy daukey.ini and gotat.txt to back up."), [262, 258, 360, 18]);
        button(7, t("Đặt lại mặc định", "Reset to defaults"), RESET, [20, 288, 230, 28]);
        label(7, "Dấu Key 0.1.0  •  MIT License", [20, 400, 400, 18]);

        button(99, t("Thoát Dấu Key", "Exit Dấu Key"), QUIT, [20, 442, 120, 28]);
        button(99, t("Đóng", "Close"), CLOSE, [510, 442, 110, 28]);
    }
}

fn show(page: usize) {
    let items: Vec<(usize, H)> = ui(|u| { u.page = page; u.items.clone() });
    msg(TAB, 0x130C, page, 0);
    for (p, h) in items { if p != 99 { unsafe { ShowWindow(h, if p == page { 5 } else { 0 }); } } }
    if page == 4 { running(); }
}

/// Danh sách ứng dụng có cửa sổ đang mở.
fn running() {
    unsafe extern "system" fn each(h: H, l: isize) -> i32 {
        if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 {
            let v = &mut *(l as *mut Vec<String>);
            let e = exe_of(h);
            if !e.is_empty() && !e.contains(' ') && e != "daukey.exe" && !v.contains(&e) { v.push(e); }
        }
        1
    }
    let mut v: Vec<String> = vec![];
    unsafe { EnumWindows(each, &mut v as *mut _ as isize); }
    v.sort();
    msg(APPS, 0x14B, 0, 0);
    for e in v { msg(APPS, 0x143, 0, w(&e).as_ptr() as isize); }
    msg(APPS, 0x14E, 0, 0);
}

fn refresh() {
    if hwnd() == 0 { return; }
    let Some((flags, m, c, conv, keep, exc, sug, custom, keys, cap)) = app(|a| (a.cfg.flags, a.cfg.method, a.cfg.charset, a.cfg.conv,
        a.cfg.keep.join(" "), a.cfg.exclude.join(" "), a.cfg.suggest.join(" "), a.cfg.custom.clone(), a.cfg.keys, a.capture)) else { return };
    ui(|u| u.loading = true);
    for (i, f) in flags.iter().enumerate() { msg(FLAG + i as i32, 0xF1, *f as usize, 0); }
    msg(METHOD, 0x14E, Method::LIST.iter().position(|x| x.0 == m).unwrap_or(0), 0);
    msg(CHARSET, 0x14E, Charset::ALL.iter().position(|x| x.0 == c).unwrap_or(0), 0);
    for (id, v) in [(FROM, conv[0]), (TO, conv[1]), (CASE, conv[2])] { msg(id, 0x14E, v, 0); }
    for (id, v) in [(KEEP, keep), (EXCLUDE, exc), (SUGGEST, sug)] { if text(id) != v { put(id, &v); } }
    for (i, f) in FUNCS.iter().enumerate() { let v = custom.keys(f.2); if text(KEYS + i as i32) != v { put(KEYS + i as i32, &v); } }
    for i in 0..ACTIONS.len() {
        put(HOTKEY + i as i32, &if cap == Some(i) { t("Nhấn phím mới...", "Press keys...").to_string() }
            else { keys.get(i).map(|h| h.to_string()).unwrap_or(t("(chưa đặt)", "(none)").into()) });
    }
    msg(AUTO, 0xF1, autostart() as usize, 0);
    fill_macros();
    ui(|u| u.loading = false);
}
fn fill_macros() {
    let rows = app(|a| a.eng.table.items.iter().map(|(k, v)| w(&format!("{k}\t{}", v.replace('\n', "\\n")))).collect::<Vec<_>>()).unwrap_or_default();
    let top = msg(LIST, 0x18E, 0, 0);
    msg(LIST, 0x0B, 0, 0);
    msg(LIST, 0x184, 0, 0);
    for r in &rows { msg(LIST, 0x180, 0, r.as_ptr() as isize); }
    msg(LIST, 0x197, top as usize, 0);
    msg(LIST, 0x0B, 1, 0);
    unsafe { ShowWindow(item(LIST), if ui(|u| u.page) == PAGE_MACROS { 5 } else { 0 }); }
}
fn edit_macros(f: impl FnOnce(&mut MacroTable) -> bool) -> bool {
    let ok = app(|a| { let ok = f(&mut a.eng.table); if ok { a.cfg.save_macros(&a.eng.table); } ok }).unwrap_or(false);
    if ok { fill_macros(); }
    ok
}

/// Hộp chọn tệp của Windows.
fn pick(save: bool, name: &str) -> Option<String> {
    let mut buf = vec![0u16; 1024];
    for (i, c) in name.encode_utf16().enumerate() { buf[i] = c; }
    let filter = w("Text (*.txt)\0*.txt\0*.*\0*.*\0");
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
fn convert_file() {
    let Some(src) = pick(false, "") else { return };
    let Some(bytes) = rt::read_bytes(&src) else { return note(t("Không đọc được tệp.", "Cannot read the file.")) };
    let Some((conv, strip)) = app(|a| (a.cfg.conv, a.cfg.on(F::StripConv))) else { return };
    // Tệp phông chữ cũ không phải UTF-8: mỗi byte là một ký tự.
    let wide = bytes.starts_with(&[0xFF, 0xFE]);
    let old = !wide && core::str::from_utf8(&bytes).is_err();
    let input = if old { bytes.iter().map(|&b| charset::byte_char(b)).collect() } else { rt::read(&src).unwrap_or_default() };
    let out = clip::tool(&input, conv, strip);
    let base = src.rsplit('\\').next().unwrap_or("").trim_end_matches(".txt").to_string();
    let Some(dst) = pick(true, &format!("{base}-moi.txt")) else { return };
    let data: Vec<u8> = if Charset::ALL[conv[1]].0.is_bytes() { out.chars().map(|c| charset::char_byte(c).unwrap_or(b'?')).collect() }
        else { [0xEF, 0xBB, 0xBF].into_iter().chain(out.bytes()).collect() };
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
        let r = app(|a| { let r = a.cfg.keys.set(i, h); if r.is_ok() { a.apply(); } r });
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
        (_, 0) if (FLAG..FLAG + FLAGS.len() as i32).contains(&id) => {
            let i = (id - FLAG) as usize;
            let on = msg(id, 0xF0, 0, 0) == 1;
            change(|c| c.flags[i] = on);
            if i == F::English as usize { unsafe { PostMessageW(hwnd(), WM_REBUILD, 0, 0); } }
        }
        (_, 0) if (HOTKEY..HOTKEY + ACTIONS.len() as i32).contains(&id) => {
            app(|a| a.capture = Some((id - HOTKEY) as usize));
            refresh();
            unsafe { SetFocus(hwnd()); }
        }
        (_, 0x200) if (KEYS..KEYS + FUNCS.len() as i32).contains(&id) => save_keys(),
        (METHOD, 1) => { let i = sel(METHOD); change(|c| c.method = Method::LIST[i].0); }
        (CHARSET, 1) => { let i = sel(CHARSET); change(|c| c.charset = Charset::ALL[i].0); }
        (KEEP, 0x200) => { let s = text(KEEP); change(|c| c.set_keep(&s)); }
        (EXCLUDE, 0x200) => { let s = words(&text(EXCLUDE)); change(|c| c.exclude = s); }
        (SUGGEST, 0x200) => { let s = words(&text(SUGGEST)); change(|c| c.suggest = s); }
        (ADD_EX | ADD_SU, 0) => {
            let e = words(&text(APPS));
            change(|c| { let l = if id == ADD_EX { &mut c.exclude } else { &mut c.suggest }; for x in e { if !l.contains(&x) { l.push(x); } } });
            refresh();
        }
        (LIST, 1) => {
            let i = msg(LIST, 0x188, 0, 0);
            if let Some(Some((k, v))) = app(|a| a.eng.table.items.get(i as usize).cloned()) { put(SHORT, &k); put(FULL, &v.replace('\n', "\\n")); }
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
            let s = app(|a| a.eng.table.text()).unwrap_or_default();
            if !rt::write(&p, s.as_bytes()) { note(t("Không ghi được tệp.", "Cannot write the file.")); }
        },
        (FROM | TO | CASE, 1) => { let v = [sel(FROM), sel(TO), sel(CASE)]; change(|c| c.conv = v); }
        (CONV | CONV_CLIP, 0) => {
            let Some((c, s)) = app(|a| (a.cfg.conv, a.cfg.on(F::StripConv))) else { return };
            if id == CONV { put(DST, &clip::tool(&text(SRC), c, s)); }
            else if let Some(x) = clip::get() {
                let out = clip::tool(&x, c, s);
                clip::set(&out);
                put(SRC, &x); put(DST, &out);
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
        (RIVALS, 0) => if rivals::find().is_empty() { note(t("Không có bộ gõ nào khác đang chạy.", "No other input method is running.")); } else if !rivals::resolve() { unsafe { PostQuitMessage(0) } },
        (FOLDER, 0) => { let d = app(|a| a.cfg.dir.clone()).unwrap_or_default(); rt::open("open", &d, ""); }
        (RESET, 0) => if ask(t("Đặt lại mọi tùy chọn và phím tắt? Bảng gõ tắt được giữ nguyên.", "Reset all options and hotkeys? Macros are kept.")) {
            change(|c| { let dir = c.dir.clone(); *c = Config::defaults(); c.dir = dir; });
            refresh();
        },
        _ => {}
    }
}
fn close() {
    // Ô đang nhập dở được lưu khi mất con trỏ.
    unsafe { SetFocus(hwnd()); }
    app(|a| a.capture = None);
    let h = ui(|u| core::mem::take(&mut u.hwnd));
    unsafe { DestroyWindow(h); }
}

unsafe extern "system" fn proc_(h: H, m: u32, wp: usize, lp: isize) -> isize {
    match m {
        0x111 => command((wp & 0xFFFF) as i32, wp >> 16),
        0x4E if lp != 0 && (*(lp as *const NMHDR)).code == -551 => { let p = msg(TAB, 0x130B, 0, 0); show(p.max(0) as usize); }
        0x10 => close(),
        // Đổi sang cửa sổ khác thì thôi chờ phím tắt mới.
        6 if wp & 0xFFFF == 0 => { if app(|a| a.capture.take().is_some()) == Some(true) { changed(); } return DefWindowProcW(h, m, wp, lp); }
        WM_REFRESH => refresh(),
        WM_REBUILD => { let p = ui(|u| u.page); close(); open(p); }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}
/// Mở trang ứng với một chức năng có phím tắt.
pub fn open_for(action: usize) { open(act_page(action)); }
