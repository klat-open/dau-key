//! Nền sáng hoặc tối cho bảng điều khiển và menu. Nền sáng dùng nguyên cách vẽ của Windows.
use crate::api::*;
use alloc::vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};

static DARK: AtomicBool = AtomicBool::new(false);
/// Nền đang vẽ có tối không.
pub fn dark() -> bool { DARK.load(Relaxed) }
pub fn set_dark(on: bool) { DARK.store(on, Relaxed); }

// Màu dạng 0x00BBGGRR.
const BACK: u32 = 0x20_2020;
const FIELD: u32 = 0x2D_2D2D;
const BUTTON: u32 = 0x3A_3A3A;
const HOT: u32 = 0x4A_4A4A;
const LINE: u32 = 0x60_6060;
const TEXT: u32 = 0xF0_F0F0;
const DIM: u32 = 0xB8_B8B8;
const EDGE: u32 = 0x96_9696; // viền ở nền sáng
const ACCENT: u32 = 0x4A_4AE8; // đỏ của biểu tượng
const BLUE: u32 = 0xD0_5F2F; // xanh của biểu tượng E
const WHITE: u32 = 0xFF_FFFF;

fn brush(c: u32) -> H {
    static MADE: [AtomicIsize; 10] = [const { AtomicIsize::new(0) }; 10];
    let i = [BACK, FIELD, BUTTON, HOT, LINE, TEXT, ACCENT, EDGE, BLUE, WHITE].iter().position(|x| *x == c).unwrap_or(0);
    let b = MADE[i].load(Relaxed);
    if b != 0 { return b; }
    let b = unsafe { CreateSolidBrush(c) };
    MADE[i].store(b, Relaxed);
    b
}

/// `choice`: 0 theo hệ thống, 1 sáng, 2 tối.
pub fn is_dark(choice: usize) -> bool {
    if choice != 0 { return choice == 2; }
    let (mut v, mut n) = (1u32, 4u32);
    // Windows trước bản 10 không có khóa này: nền sáng.
    unsafe {
        RegGetValueW(0x8000_0001u32 as i32 as isize, w("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(),
            w("AppsUseLightTheme").as_ptr(), 0x10, core::ptr::null_mut(), &mut v, &mut n);
    }
    v == 0
}

fn build_number() -> u32 {
    let mut v = [0u32; 69];
    v[0] = 276;
    unsafe { RtlGetVersion(v.as_mut_ptr()); }
    v[3]
}
/// Menu của Windows 10 1903 trở lên theo nền đã chọn. Hàm này Windows chỉ xuất theo số thứ tự.
pub fn menus(choice: usize) {
    if build_number() < 18362 { return; }
    unsafe {
        let m = LoadLibraryW(w("uxtheme.dll").as_ptr());
        let (set, flush) = (GetProcAddress(m, 135), GetProcAddress(m, 136));
        if set == 0 || flush == 0 { return; }
        core::mem::transmute::<usize, unsafe extern "system" fn(i32) -> i32>(set)([1, 3, 2][choice.min(2)]);
        core::mem::transmute::<usize, unsafe extern "system" fn()>(flush)();
    }
}
/// Thanh tiêu đề tối hoặc sáng (Windows 10 1809 trở lên; bản cũ bỏ qua).
pub fn title(h: H, dark: bool) {
    unsafe {
        let m = LoadLibraryW(w("dwmapi.dll").as_ptr());
        let f = GetProcAddress(m, c"DwmSetWindowAttribute".as_ptr() as usize);
        if f == 0 { return; }
        let f = core::mem::transmute::<usize, unsafe extern "system" fn(H, u32, *const i32, u32) -> i32>(f);
        let on = dark as i32;
        if f(h, 20, &on, 4) != 0 { f(h, 19, &on, 4); }
        // Windows 10 chỉ vẽ lại thanh tiêu đề khi cửa sổ đổi trạng thái.
        if build_number() < 22000 && IsWindowVisible(h) != 0 {
            let active = (GetForegroundWindow() == h) as usize;
            SendMessageW(h, 0x86, 1 - active, 0);
            SendMessageW(h, 0x86, active, 0);
        }
    }
}
/// Gắn cách vẽ của Dấu Key cho một ô vừa tạo. Ô không phải tạo lại khi đổi nền.
pub fn control(h: H, class: &str) {
    unsafe {
        match class {
            "COMBOBOX" | "SysTabControl32" => { SetWindowSubclass(h, paint, 1, (class != "COMBOBOX") as usize); }
            "EDIT" | "LISTBOX" => { SetWindowSubclass(h, frame, 1, 0); }
            _ => {}
        }
    }
}
/// Thanh cuộn và chú thích theo nền.
pub fn skin(h: H) {
    let name = w("DarkMode_Explorer");
    unsafe { SetWindowTheme(h, if dark() { name.as_ptr() } else { core::ptr::null() }, core::ptr::null()); }
}
/// Viền mảnh quanh ô chữ và danh sách.
unsafe extern "system" fn frame(h: H, m: u32, wp: usize, lp: isize, _: usize, _: usize) -> isize {
    let res = DefSubclassProc(h, m, wp, lp);
    if m == 0x85 {
        let mut r = RECT::default();
        GetWindowRect(h, &mut r);
        let dc = GetWindowDC(h);
        FrameRect(dc, &RECT { l: 0, t: 0, r: r.r - r.l, b: r.b - r.t }, brush(if dark() { LINE } else { EDGE }));
        ReleaseDC(h, dc);
    }
    res
}

/// Ảnh chụp nền cũ, nằm trên cửa sổ và mờ dần trong lúc nền mới đã vẽ xong ở dưới.
struct Fade { win: H, dc: H, bmp: H, old: H, start: u32, quick: bool }
struct Slot(RefCell<Option<Fade>>);
unsafe impl Sync for Slot {} // chỉ luồng chính dùng
static FADE: Slot = Slot(RefCell::new(None));
pub const FADE_TIMER: usize = 77;
const FADE_MS: u32 = 160;

/// Vẽ ảnh chụp. Windows giữ lại nên lúc mờ dần chỉ phải đổi độ trong, không vẽ lại.
unsafe extern "system" fn photo(h: H, m: u32, wp: usize, lp: isize, _: usize, dc: usize) -> isize {
    match m {
        0x14 => 1,
        0xF => {
            let mut p: PAINTSTRUCT = core::mem::zeroed();
            let to = BeginPaint(h, &mut p);
            BitBlt(to, p.rc.l, p.rc.t, p.rc.r - p.rc.l, p.rc.b - p.rc.t, dc as H, p.rc.l, p.rc.t, 0xCC_0020);
            EndPaint(h, &p);
            0
        }
        _ => DefSubclassProc(h, m, wp, lp),
    }
}
/// Gọi trước khi đổi màu.
pub unsafe fn fade_begin(h: H) {
    fade_end(h);
    // Người dùng tắt hiệu ứng trong Windows thì ảnh chỉ che lúc đang vẽ, không mờ dần.
    let mut on = 1;
    SystemParametersInfoW(0x1042, 0, &mut on, 0);
    if IsWindowVisible(h) == 0 || IsIconic(h) != 0 { return; }
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    let mut at = POINT::default();
    MapWindowPoints(0, h, &mut at, 1);
    let size = POINT { x: r.r, y: r.b };
    let src = GetDCEx(h, 0, 2); // gồm cả các ô bên trong
    let dc = CreateCompatibleDC(src);
    let bmp = CreateCompatibleBitmap(src, size.x, size.y);
    let old = SelectObject(dc, bmp);
    BitBlt(dc, 0, 0, size.x, size.y, src, 0, 0, 0xCC_0020);
    ReleaseDC(h, src);
    // Trong suốt với chuột, không nhận tiêu điểm, không hiện trên thanh tác vụ.
    let win = CreateWindowExW(0x0808_00A0, w("STATIC").as_ptr(), core::ptr::null(), 0x8000_0000, -at.x, -at.y, size.x, size.y, h, 0, 0, 0);
    let f = Fade { win, dc, bmp, old, start: 0, quick: on == 0 };
    SetWindowSubclass(win, photo, 1, dc as usize);
    // Vẽ xong mới cho thấy, để không lóe khung trống.
    SetLayeredWindowAttributes(win, 0, 0, 2);
    ShowWindow(win, 4);
    UpdateWindow(win);
    SetLayeredWindowAttributes(win, 0, 255, 2);
    *FADE.0.borrow_mut() = Some(f);
}
/// Gọi sau khi đã vẽ xong nền mới.
pub unsafe fn fade_go(h: H) {
    let quick = FADE.0.borrow().as_ref().is_some_and(|f| f.quick);
    if quick { return fade_end(h); }
    if let Some(f) = FADE.0.borrow_mut().as_mut() {
        f.start = GetTickCount();
        SetTimer(h, FADE_TIMER, 10, 0);
    }
}
pub unsafe fn fade_step(h: H) {
    let gone = FADE.0.borrow().as_ref().map_or(FADE_MS, |f| {
        let t = GetTickCount().wrapping_sub(f.start).min(FADE_MS);
        let left = FADE_MS - t;
        SetLayeredWindowAttributes(f.win, 0, (255 * left * left / (FADE_MS * FADE_MS)) as u8, 2); // nhanh lúc đầu, chậm dần
        t
    });
    if gone >= FADE_MS { fade_end(h); }
}
pub unsafe fn fade_end(h: H) {
    let Some(f) = FADE.0.borrow_mut().take() else { return };
    KillTimer(h, FADE_TIMER);
    DestroyWindow(f.win);
    SelectObject(f.dc, f.old);
    DeleteObject(f.bmp);
    DeleteDC(f.dc);
}

/// Trả lời các thông điệp hỏi màu của bảng điều khiển. None: để Windows xử lý.
pub unsafe fn answer(h: H, m: u32, wp: usize, lp: isize) -> Option<isize> {
    match m {
        0x14 => {
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            FillRect(wp as H, &r, brush(BACK));
            Some(1)
        }
        // Ô chữ, danh sách, nút, nhãn.
        0x133 | 0x134 | 0x135 | 0x138 => {
            let c = if m == 0x133 || m == 0x134 { FIELD } else { BACK };
            SetTextColor(wp as H, TEXT);
            SetBkColor(wp as H, c);
            Some(brush(c))
        }
        // NM_CUSTOMDRAW của nút và ô đánh dấu.
        0x4E if (*(lp as *const NMHDR)).code == -12 => {
            let d = &*(lp as *const NMCUSTOMDRAW);
            if class_is(d.hdr.from, "Button") { button(d); Some(4) } else { None }
        }
        _ => None,
    }
}
fn class_is(h: H, name: &str) -> bool {
    let mut b = [0u16; 32];
    unsafe { GetClassNameW(h, b.as_mut_ptr(), 32); }
    from_w(&b) == name
}
unsafe fn text(dc: H, s: &str, r: &mut RECT, color: u32, flags: u32) {
    SetBkMode(dc, 1);
    SetTextColor(dc, color);
    DrawTextW(dc, w(s).as_ptr(), -1, r, flags | 0x24); // giữa theo chiều dọc, một dòng
}
fn caption(h: H) -> alloc::string::String {
    unsafe {
        let mut b = vec![0u16; GetWindowTextLengthW(h) as usize + 1];
        GetWindowTextW(h, b.as_mut_ptr(), b.len() as i32);
        from_w(&b)
    }
}
/// Vẽ vào ảnh trong bộ nhớ rồi chép một lần: màn hình không bao giờ thấy lúc nền vừa bị xóa, nên không nháy.
unsafe fn buffered(dc: H, r: &RECT, draw: impl FnOnce(H)) {
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, r.r, r.b);
    let old = SelectObject(mem, bmp);
    draw(mem);
    BitBlt(dc, r.l, r.t, r.r - r.l, r.b - r.t, mem, r.l, r.t, 0xCC_0020);
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
}
unsafe fn button(d: &NMCUSTOMDRAW) {
    let mut r = RECT::default();
    GetClientRect(d.hdr.from, &mut r);
    buffered(d.dc, &r, |dc| draw_button(d, dc, r));
}
unsafe fn draw_button(d: &NMCUSTOMDRAW, dc: H, mut r: RECT) {
    let h = d.hdr.from;
    let (down, focus, hot) = (d.state & 1 != 0, d.state & 0x10 != 0, d.state & 0x40 != 0);
    let old = SelectObject(dc, SendMessageW(h, 0x31, 0, 0));
    if GetWindowLongW(h, -16) & 0xF == 3 {
        FillRect(dc, &r, brush(BACK));
        let n = (r.b * 13 / 20).max(9);
        let y = (r.b - n) / 2;
        let bx = RECT { l: 0, t: y, r: n, b: y + n };
        let on = SendMessageW(h, 0xF0, 0, 0) == 1;
        FillRect(dc, &bx, brush(if on { ACCENT } else if hot { HOT } else { FIELD }));
        if !on { FrameRect(dc, &bx, brush(LINE)); }
        if on {
            let pen = CreatePen(0, (n / 7).max(1), TEXT);
            let o = SelectObject(dc, pen);
            let p = [POINT { x: n / 5, y: y + n / 2 }, POINT { x: n * 2 / 5, y: y + n * 7 / 10 }, POINT { x: n * 4 / 5, y: y + n * 3 / 10 }];
            Polyline(dc, p.as_ptr(), 3);
            SelectObject(dc, o);
            DeleteObject(pen);
        }
        r.l = n + n / 3;
        text(dc, &caption(h), &mut r, TEXT, 0);
        if focus { r.l -= 2; let mut q = RECT { l: r.l, t: 0, r: r.r, b: r.b }; text(dc, &caption(h), &mut q, TEXT, 0x400); q.r = (q.r + 4).min(r.r); q.t = 0; q.b = r.b; DrawFocusRect(dc, &q); }
    } else {
        FillRect(dc, &r, brush(if down { FIELD } else if hot { HOT } else { BUTTON }));
        FrameRect(dc, &r, brush(if focus { TEXT } else { LINE }));
        text(dc, &caption(h), &mut r, TEXT, 1);
    }
    SelectObject(dc, old);
}

/// Thẻ đang có chuột ở trên, -1 là không có.
static HOVER: AtomicIsize = AtomicIsize::new(-1);
/// Chuột sang thẻ khác: chỉ vẽ lại thẻ cũ và thẻ mới, không phải cả hàng.
unsafe fn hover(h: H, now: isize) {
    let old = HOVER.swap(now, Relaxed);
    if old == now { return; }
    if now >= 0 { TrackMouseEvent(&mut TRACKMOUSEEVENT { size: core::mem::size_of::<TRACKMOUSEEVENT>() as u32, flags: 2, hwnd: h, ms: 0 }); }
    for i in [old, now] {
        let mut r = RECT::default();
        if i >= 0 && SendMessageW(h, 0x130A, i as usize, &mut r as *mut _ as isize) != 0 {
            r.b += 8; // tới mép dưới của hàng thẻ
            InvalidateRect(h, &r, 0);
        }
    }
}

/// Vẽ lại ô chọn và thanh thẻ, vì Windows không có bản tối cho chúng.
unsafe extern "system" fn paint(h: H, m: u32, wp: usize, lp: isize, _: usize, tabs: usize) -> isize {
    if !dark() && tabs == 0 { return DefSubclassProc(h, m, wp, lp); }
    match m {
        0x14 => return 1,
        0x200 if tabs == 1 && dark() => {
            // TCHITTESTINFO: tọa độ rồi tới cờ.
            let mut at = [(lp as i16) as i32, (lp >> 16) as i16 as i32, 0];
            hover(h, SendMessageW(h, 0x130D, 0, at.as_mut_ptr() as isize));
        }
        0x2A3 if tabs == 1 => hover(h, -1),
        0xF => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            if tabs == 0 { skip_edit(h, dc); }
            buffered(dc, &r, |dc| {
                let old = SelectObject(dc, SendMessageW(h, 0x31, 0, 0));
                if !dark() {
                    // Nền sáng: Windows tự vẽ thẻ, nhưng cũng vẽ vào ảnh trước.
                    let b = CreateSolidBrush(GetSysColor(15));
                    FillRect(dc, &r, b);
                    DeleteObject(b);
                    DefSubclassProc(h, 0x318, dc as usize, 4);
                } else if tabs == 1 { draw_tabs(h, dc, r) } else { draw_combo(h, dc, r) }
                SelectObject(dc, old);
            });
            EndPaint(h, &ps);
            return 0;
        }
        _ => {}
    }
    let res = DefSubclassProc(h, m, wp, lp);
    // Các thông điệp mà Windows vẽ thẳng, không qua WM_PAINT: tiêu điểm, bấm chuột, đổi mục, bật tắt.
    // Rê chuột không nằm trong số này: nó tới hàng trăm lần mỗi giây.
    if dark() && matches!(m, 7 | 8 | 0xA | 0x14E | 0x14F | 0x130C | 0x201 | 0x202 | 0x100) || (dark() && m == 0x111 && tabs == 0) { InvalidateRect(h, core::ptr::null(), 0); }
    res
}
unsafe fn draw_tabs(h: H, dc: H, all: RECT) {
    FillRect(dc, &all, brush(BACK));
    let (now, hot) = (SendMessageW(h, 0x130B, 0, 0), HOVER.load(Relaxed));
    for i in 0..SendMessageW(h, 0x1304, 0, 0) {
        let mut r = RECT::default();
        SendMessageW(h, 0x130A, i as usize, &mut r as *mut _ as isize);
        let mut b = [0u16; 64];
        let mut it = TCITEM { mask: 1, state: 0, smask: 0, text: b.as_mut_ptr(), max: 64, image: 0, l: 0 };
        SendMessageW(h, 0x133C, i as usize, &mut it as *mut _ as isize);
        r.b = all.b;
        if i == now {
            FillRect(dc, &r, brush(BUTTON));
            FillRect(dc, &RECT { l: r.l, t: r.b - 2, r: r.r, b: r.b }, brush(ACCENT));
        } else if i == hot { FillRect(dc, &r, brush(HOT)); }
        text(dc, &from_w(&b), &mut r, if i == now || i == hot { TEXT } else { DIM }, 1);
        if i == now && GetFocus() == h { let q = RECT { l: r.l + 2, t: r.t + 2, r: r.r - 2, b: r.b - 3 }; DrawFocusRect(dc, &q); }
    }
}
/// Ô nhập bên trong ô chọn tự vẽ lấy.
unsafe fn skip_edit(h: H, dc: H) {
    let edit = GetWindow(h, 5);
    if edit != 0 {
        let mut e = RECT::default();
        GetWindowRect(edit, &mut e);
        MapWindowPoints(0, h, &mut e as *mut RECT as *mut POINT, 2);
        ExcludeClipRect(dc, e.l, e.t, e.r, e.b);
    }
}
unsafe fn draw_combo(h: H, dc: H, mut r: RECT) {
    let edit = GetWindow(h, 5);
    FillRect(dc, &r, brush(FIELD));
    FrameRect(dc, &r, brush(if GetFocus() == h || edit != 0 && GetFocus() == edit { TEXT } else { LINE }));
    let (s, x, y) = (r.b / 7, r.r - r.b / 2, r.b / 2);
    let pen = CreatePen(0, (r.b / 16).max(1), DIM);
    let o = SelectObject(dc, pen);
    Polyline(dc, [POINT { x: x - s, y: y - s / 2 }, POINT { x, y: y + s / 2 }, POINT { x: x + s + 1, y: y - s / 2 - 1 }].as_ptr(), 3);
    SelectObject(dc, o);
    DeleteObject(pen);
    if edit == 0 {
        r.l += r.b / 5;
        r.r -= r.b;
        text(dc, &caption(h), &mut r, TEXT, 0x8000);
    }
}

/// Nút gạt hai nửa. Nửa đang chọn mang màu của biểu tượng cạnh đồng hồ: đỏ là tiếng Việt, xanh là tiếng Anh.
pub unsafe fn toggle(d: &DRAWITEM, first: bool, labels: [&str; 2]) {
    buffered(d.dc, &d.rc, |dc| {
        let old = SelectObject(dc, SendMessageW(d.hwnd, 0x31, 0, 0));
        let r = d.rc;
        let mid = (r.l + r.r) / 2;
        FillRect(dc, &r, brush(if dark() { FIELD } else { WHITE }));
        FrameRect(dc, &r, brush(if dark() { LINE } else { EDGE }));
        for (i, s) in labels.iter().enumerate() {
            let on = (i == 0) == first;
            let mut half = if i == 0 { RECT { r: mid, ..r } } else { RECT { l: mid, ..r } };
            if on { FillRect(dc, &half, brush(if first { ACCENT } else { BLUE })); }
            text(dc, s, &mut half, if on { WHITE } else if dark() { DIM } else { 0x50_5050 }, 1);
            if on && d.state & 0x10 != 0 { DrawFocusRect(dc, &RECT { l: half.l + 3, t: r.t + 3, r: half.r - 3, b: r.b - 3 }); }
        }
        SelectObject(dc, old);
    });
}

/// Vẽ nút biểu tượng: 0 màn hình (theo hệ thống), 1 mặt trời, 2 mặt trăng.
pub unsafe fn icon(d: &DRAWITEM, kind: usize, on: bool, dark: bool) { buffered(d.dc, &d.rc, |dc| draw_icon(d, dc, kind, on, dark)); }
unsafe fn draw_icon(d: &DRAWITEM, dc: H, kind: usize, on: bool, dark: bool) {
    let back = if dark { if on { BUTTON } else { BACK } } else if on { 0xFF_FFFF } else { GetSysColor(15) };
    let ink = match (on, dark) { (true, _) => ACCENT, (_, true) => DIM, _ => 0x50_5050 };
    let r = d.rc;
    let b = CreateSolidBrush(back);
    FillRect(dc, &r, b);
    DeleteObject(b);
    if on { FrameRect(dc, &r, brush(ACCENT)); }
    // Tự khử răng cưa: mỗi điểm ảnh lấy 4 x 4 mẫu trong khung 24 x 24.
    let n = (r.b - r.t) * 18 / 28;
    let (x0, y0) = ((r.l + r.r - n) / 2, (r.t + r.b - n) / 2);
    let k = 24.0 / (n * 4) as f32;
    for y in 0..n {
        for x in 0..n {
            let hit = (0..16).filter(|s| shape(kind, ((x * 4 + s % 4) as f32 + 0.5) * k - 12.0, ((y * 4 + s / 4) as f32 + 0.5) * k - 12.0)).count() as u32;
            if hit == 0 { continue; }
            let mix = |sh: u32| (((back >> sh & 255) * (16 - hit) + (ink >> sh & 255) * hit) / 16) << sh;
            SetPixelV(dc, x0 + x, y0 + y, mix(0) | mix(8) | mix(16));
        }
    }
    if d.state & 0x10 != 0 { DrawFocusRect(dc, &RECT { l: r.l + 2, t: r.t + 2, r: r.r - 2, b: r.b - 2 }); }
}
/// Điểm (x, y), tính từ tâm, có thuộc hình không.
fn shape(kind: usize, x: f32, y: f32) -> bool {
    let disc = |cx: f32, cy: f32, r: f32| (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r;
    let rect = |l: f32, t: f32, r: f32, b: f32| x >= l && x <= r && y >= t && y <= b;
    match kind {
        0 => rect(-10.0, -8.5, 10.0, 5.0) && !rect(-8.0, -6.5, 8.0, 3.0) || rect(-1.5, 5.0, 1.5, 8.0) || rect(-5.5, 7.5, 5.5, 9.5),
        1 => {
            let ray = |along: f32, off: f32| off * off <= 1.0 && (49.0..=110.0).contains(&(along * along));
            let (p, q) = ((x + y) * 0.7071, (x - y) * 0.7071);
            disc(0.0, 0.0, 4.6) || ray(x, y) || ray(y, x) || ray(p, q) || ray(q, p)
        }
        _ => disc(-0.5, 0.5, 9.0) && !disc(4.0, -3.5, 7.8),
    }
}
