//! Nền sáng hoặc tối cho bảng điều khiển và menu. Nền sáng dùng nguyên cách vẽ của Windows.
use crate::api::*;
use alloc::vec;
use core::sync::atomic::{AtomicIsize, Ordering::Relaxed};

// Màu dạng 0x00BBGGRR.
const BACK: u32 = 0x20_2020;
const FIELD: u32 = 0x2D_2D2D;
const BUTTON: u32 = 0x3A_3A3A;
const HOT: u32 = 0x4A_4A4A;
const LINE: u32 = 0x60_6060;
const TEXT: u32 = 0xF0_F0F0;
const DIM: u32 = 0xB8_B8B8;
const ACCENT: u32 = 0x4A_4AE8; // đỏ của biểu tượng

fn brush(c: u32) -> H {
    static MADE: [AtomicIsize; 7] = [const { AtomicIsize::new(0) }; 7];
    let i = [BACK, FIELD, BUTTON, HOT, LINE, TEXT, ACCENT].iter().position(|x| *x == c).unwrap_or(0);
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
/// Thanh tiêu đề tối (Windows 10 1809 trở lên; bản cũ bỏ qua).
pub fn title(h: H) {
    unsafe {
        let m = LoadLibraryW(w("dwmapi.dll").as_ptr());
        let f = GetProcAddress(m, c"DwmSetWindowAttribute".as_ptr() as usize);
        if f == 0 { return; }
        let f = core::mem::transmute::<usize, unsafe extern "system" fn(H, u32, *const i32, u32) -> i32>(f);
        if f(h, 20, &1, 4) != 0 { f(h, 19, &1, 4); }
    }
}
/// Gắn cách vẽ tối cho một ô vừa tạo.
pub fn control(h: H, class: &str) {
    unsafe {
        match class {
            "COMBOBOX" | "SysTabControl32" => { SetWindowSubclass(h, paint, 1, (class != "COMBOBOX") as usize); }
            "EDIT" | "LISTBOX" => { SetWindowTheme(h, w("DarkMode_Explorer").as_ptr(), core::ptr::null()); }
            _ => {}
        }
    }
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
unsafe fn button(d: &NMCUSTOMDRAW) {
    let (h, dc) = (d.hdr.from, d.dc);
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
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

/// Vẽ lại ô chọn và thanh thẻ, vì Windows không có bản tối cho chúng.
unsafe extern "system" fn paint(h: H, m: u32, wp: usize, lp: isize, _: usize, tabs: usize) -> isize {
    match m {
        0x14 => return 1,
        0xF => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let old = SelectObject(dc, SendMessageW(h, 0x31, 0, 0));
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            if tabs == 1 { draw_tabs(h, dc, r) } else { draw_combo(h, dc, r) }
            SelectObject(dc, old);
            EndPaint(h, &ps);
            return 0;
        }
        _ => {}
    }
    let res = DefSubclassProc(h, m, wp, lp);
    // Các thông điệp mà Windows vẽ thẳng, không qua WM_PAINT: tiêu điểm, chuột, đổi mục, bật tắt.
    if matches!(m, 7 | 8 | 0xA | 0x14E | 0x14F | 0x130C | 0x200..=0x202 | 0x100 | 0x2A3) || (m == 0x111 && tabs == 0) { InvalidateRect(h, core::ptr::null(), 0); }
    res
}
unsafe fn draw_tabs(h: H, dc: H, all: RECT) {
    FillRect(dc, &all, brush(BACK));
    let now = SendMessageW(h, 0x130B, 0, 0);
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
        }
        text(dc, &from_w(&b), &mut r, if i == now { TEXT } else { DIM }, 1);
        if i == now && GetFocus() == h { let q = RECT { l: r.l + 2, t: r.t + 2, r: r.r - 2, b: r.b - 3 }; DrawFocusRect(dc, &q); }
    }
}
unsafe fn draw_combo(h: H, dc: H, mut r: RECT) {
    let edit = GetWindow(h, 5);
    if edit != 0 {
        let mut e = RECT::default();
        GetWindowRect(edit, &mut e);
        MapWindowPoints(0, h, &mut e as *mut RECT as *mut POINT, 2);
        ExcludeClipRect(dc, e.l, e.t, e.r, e.b);
    }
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
