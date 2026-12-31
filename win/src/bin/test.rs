//! Công cụ gõ thử: gõ văn bản mẫu như bàn phím thật rồi đếm ký tự sai.
//!   daukey-test tu-kiem [ms]    gõ vào ô chữ của chính công cụ
//!   daukey-test goi-y [ms]      như trên, ô chữ có gợi ý tự điền giống Excel
//!   daukey-test go "phím" "kết quả"         gõ một chuỗi bất kỳ vào ô chữ của công cụ
//!   daukey-test nhieu-dong "phím" "dòng 1|dòng 2"  như go, trong ô nhiều dòng
//!   daukey-test do-nen         đo thời gian đổi nền của bảng điều khiển đang mở
//!   daukey-test vung-chon F9 "chữ" "kết quả"  chọn hết rồi nhấn Ctrl+Shift+F9
//!   daukey-test dinh-dang F9    chuyển mã vùng chọn có định dạng trong ô RichEdit
//!   daukey-test van-ban [ms]    gõ vào ứng dụng đang mở (có 5 giây để bấm vào đó)
//!   daukey-test excel [ms]      gõ từng ô Excel, bắt đầu từ một cột trống
#[path = "../api.rs"] mod api;
use api::*;
use std::{thread::sleep, time::{Duration, Instant}};

const LINES: &[(&str, &str)] = &[
    ("Coongj hoaf xax hooij chur nghiax Vieetj Nam", "Cộng hòa xã hội chủ nghĩa Việt Nam"),
    ("DDuwowngf ddi khos khawn vif ngawn soong cachs nuis", "Đường đi khó khăn vì ngăn sông cách núi"),
    ("DDuwowngf ddeens truwowngf", "Đường đến trường"),
    ("nguwowif nguwowif ddeeuf quyeets taam chieens thawngs", "người người đều quyết tâm chiến thắng"),
    ("nguwowif ta khuyeen nhuwngx ddieeuf huwux ichs", "người ta khuyên những điều hữu ích"),
    ("aasm aapj uowcs muwown thuowr", "ấm ập ước mươn thuở"),
    ("vn vn ko dc ko dc vn", "Việt Nam Việt Nam không được không được Việt Nam"),
    ("window text google 2026 ok", "window text google 2026 ok"),
];

fn pump(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        unsafe {
            let mut m: MSG = core::mem::zeroed();
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 { TranslateMessage(&m); DispatchMessageW(&m); }
        }
        if Instant::now() >= end { return; }
        sleep(Duration::from_millis(1));
    }
}
fn stroke(vk: u16, with: Option<u16>, ms: u64) {
    let mut v = vec![];
    if let Some(m) = with { v.push(key_input(m, 0, 0, 0)); }
    tap(&mut v, vk, 0);
    if let Some(m) = with { v.push(key_input(m, 0, 2, 0)); }
    if ms == 0 && with.is_none() { send(&v); } else { for i in v { send(&[i]); } }
    pump(ms);
}
fn typed(text: &str, ms: u64) {
    const PLAIN: &str = ";=,-./`[\\]'0123456789";
    const SHIFT: &str = ":+<_>?~{|}\")!@#$%^&*(";
    const VK: [u16; 21] = [0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF, 0xC0, 0xDB, 0xDC, 0xDD, 0xDE, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39];
    for c in text.chars() {
        let (vk, shift) = match c {
            ' ' => (0x20, false),
            '<' if text.contains("<<") => (8, false), // khi chuỗi có "<<", mỗi "<" là một Backspace
            c if c.is_ascii_alphabetic() => (c.to_ascii_uppercase() as u16, c.is_ascii_uppercase()),
            c => match (PLAIN.find(c), SHIFT.find(c)) { (Some(i), _) => (VK[i], false), (_, Some(i)) => (VK[i], true), _ => continue },
        };
        stroke(vk, shift.then_some(0x10), ms);
    }
}

static mut EDIT: H = 0;
static mut BUSY: bool = false;
static mut LAST: i32 = 0;
/// Ô chữ giả lập tự điền: khi chữ dài ra, chèn phần gợi ý và bôi đen nó.
unsafe extern "system" fn proc_(h: H, m: u32, wp: usize, lp: isize) -> isize {
    if m == 0x111 && (wp >> 16) == 0x300 && !BUSY {
        let n = GetWindowTextLengthW(lp);
        let mut b = vec![0u16; n as usize + 1];
        GetWindowTextW(lp, b.as_mut_ptr(), n + 1);
        let letter = n > 0 && char::from_u32(b[n as usize - 1] as u32).is_some_and(|c| c.is_alphabetic());
        if n > LAST && letter {
            BUSY = true;
            SendMessageW(lp, 0xC2, 0, w("~goi y").as_ptr() as isize);
            SendMessageW(lp, 0xB1, (n + 6) as usize, n as isize);
            BUSY = false;
        }
        LAST = n;
        return 0;
    }
    DefWindowProcW(h, m, wp, lp)
}
fn own_window(suggest: bool) {
    unsafe {
        let c = w("DauKeyTest");
        let p = if suggest { proc_ } else { DefWindowProcW };
        RegisterClassW(&WNDCLASS { style: 0, proc_: p, ce: 0, we: 0, inst: 0, icon: 0, cursor: 0, bg: 6, menu: core::ptr::null(), name: c.as_ptr() });
        let top = CreateWindowExW(0, c.as_ptr(), w("Thử bộ gõ").as_ptr(), 0x10CF_0000, 50, 50, 800, 200, 0, 0, 0, 0);
        EDIT = CreateWindowExW(0, w("EDIT").as_ptr(), w("").as_ptr(), 0x5080_0080, 5, 5, 770, 30, top, 0, 0, 0);
        SetForegroundWindow(top);
        SetFocus(EDIT);
    }
    pump(500);
}
fn read_edit() -> String {
    unsafe {
        let n = GetWindowTextLengthW(EDIT);
        let mut b = vec![0u16; n as usize + 1];
        GetWindowTextW(EDIT, b.as_mut_ptr(), n + 1);
        from_w(&b).replace("~goi y", "")
    }
}
fn clipboard() -> String {
    unsafe {
        for _ in 0..20 {
            if OpenClipboard(0) != 0 {
                let h = GetClipboardData(13);
                let mut s = String::new();
                if h != 0 {
                    let p = GlobalLock(h);
                    let mut n = 0;
                    while *p.add(n) != 0 { n += 1; }
                    s = String::from_utf16_lossy(core::slice::from_raw_parts(p, n));
                    GlobalUnlock(h);
                }
                CloseClipboard();
                return s;
            }
            sleep(Duration::from_millis(50));
        }
    }
    String::new()
}
/// Khoảng cách Levenshtein: số ký tự sai.
fn wrong(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for j in 0..b.len() {
            let v = (diag + (x != b[j]) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            diag = row[j + 1];
            row[j + 1] = v;
        }
    }
    row[b.len()]
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = a.get(1).map(String::as_str).unwrap_or("tu-kiem");
    let ms: u64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(20);
    let (mut bad, mut total) = (0, 0);
    let mut check = |got: &str, want: &str| {
        let n = wrong(got, want);
        bad += n;
        total += want.chars().count();
        if n > 0 { println!("SAI {n}: cần \"{want}\"\n        được \"{got}\""); }
    };
    match mode {
        "tu-kiem" | "goi-y" => {
            own_window(mode == "goi-y");
            for (k, want) in LINES {
                unsafe { BUSY = true; SetWindowTextW(EDIT, w("").as_ptr()); LAST = 0; BUSY = false; }
                stroke(0x23, None, 50); // End: báo bộ gõ quên từ cũ
                typed(k, ms);
                stroke(0x20, None, 300);
                check(read_edit().trim_end(), want);
            }
        }
        // Đổi Anh/Việt bằng Ctrl+Shift, và Ctrl+Shift+phím khác không được đổi.
        "phim-tat" => {
            own_window(false);
            for (extra, want) in [(false, "vieetj"), (false, "việt"), (true, "việt")] {
                unsafe { SetWindowTextW(EDIT, w("").as_ptr()); }
                let mut v = vec![key_input(0x11, 0, 0, 0), key_input(0x10, 0, 0, 0)];
                if extra { tap(&mut v, 0x7B, 0); }
                v.extend([key_input(0x10, 0, 2, 0), key_input(0x11, 0, 2, 0)]);
                for i in v { send(&[i]); }
                pump(300);
                typed("vieetj ", ms);
                pump(300);
                check(read_edit().trim_end(), want);
            }
        }
        "go" => {
            own_window(false);
            typed(&a[2], 5);
            pump(300);
            check(read_edit().trim_end(), &a[3]);
        }
        // Như "go", trong ô nhiều dòng; "|" là xuống dòng.
        "nhieu-dong" => {
            own_window(false);
            unsafe {
                EDIT = CreateWindowExW(0, w("EDIT").as_ptr(), w("").as_ptr(), 0x5080_1044, 5, 40, 770, 90, GetForegroundWindow(), 0, 0, 0);
                SetFocus(EDIT);
            }
            typed(&a[2], 5);
            pump(1000);
            check(read_edit().trim_end().replace("\r\n", "|").as_str(), &a[3]);
        }
        // Mỗi lần đổi nền chiếm luồng giao diện bao lâu. Lệnh gửi đồng bộ nên đo được cả phần vẽ.
        "do-nen" => {
            let h = unsafe { FindWindowW(w("DauKeyPanel").as_ptr(), core::ptr::null()) };
            if h == 0 { println!("Hãy mở bảng điều khiển của Dấu Key trước."); return; }
            let raw: Option<u32> = a.get(2).and_then(|x| u32::from_str_radix(x, 16).ok());
            let mut v: Vec<f64> = (0..20).map(|i| {
                let t = Instant::now();
                unsafe { match raw { Some(m) => SendMessageW(h, m, 0, 0), None => SendMessageW(h, 0x111, 101 + i % 2, 0) }; }
                let d = t.elapsed().as_secs_f64() * 1000.0;
                sleep(Duration::from_millis(250));
                d
            }).collect();
            if raw.is_none() { unsafe { SendMessageW(h, 0x111, 100, 0); } }
            v.sort_by(f64::total_cmp);
            println!("20 lần đổi nền: nhanh nhất {:.1} ms, giữa {:.1} ms, chậm nhất {:.1} ms", v[0], v[10], v[19]);
            return;
        }
        "vung-chon" => {
            own_window(false);
            let f: u16 = a[2][1..].parse().unwrap_or(9);
            unsafe {
                // Clipboard cũ phải còn nguyên sau khi đổi vùng chọn.
                SetWindowTextW(EDIT, w("clipboard cu").as_ptr());
                SendMessageW(EDIT, 0xB1, 0, -1);
                SendMessageW(EDIT, 0x301, 0, 0);
                SetWindowTextW(EDIT, w(&a[3]).as_ptr());
                SendMessageW(EDIT, 0xB1, 0, -1);
            }
            pump(200);
            let mut v = vec![key_input(0x11, 0, 0, 0), key_input(0x10, 0, 0, 0)];
            tap(&mut v, 0x6F + f, 0);
            v.extend([key_input(0x10, 0, 2, 0), key_input(0x11, 0, 2, 0)]);
            for i in v { send(&[i]); }
            pump(1800);
            check(&read_edit(), &a[4]);
            check(&clipboard(), "clipboard cu");
        }
        "dinh-dang" => {
            unsafe {
                LoadLibraryW(w("riched20.dll").as_ptr());
                own_window(false);
                let top = GetForegroundWindow();
                EDIT = CreateWindowExW(0, w("RichEdit20W").as_ptr(), w("").as_ptr(), 0x5080_0004, 5, 40, 770, 90, top, 0, 0, 0);
// EM_SETTEXTEX nhận RTF dạng byte.
                let rtf = c"{\\rtf1\\ansi{\\fonttbl{\\f0 VNI-Times;}}\\f0 Vie\\'e4t {\\i Nam \\'f1e\\'efp}}";
                SendMessageW(EDIT, 0x461, &[0u32; 2] as *const _ as usize, rtf.as_ptr() as isize);
                SetFocus(EDIT);
                SendMessageW(EDIT, 0xB1, 0, -1);
            }
            pump(200);
            let mut v = vec![key_input(0x11, 0, 0, 0), key_input(0x10, 0, 0, 0)];
            tap(&mut v, 0x78, 0);
            v.extend([key_input(0x10, 0, 2, 0), key_input(0x11, 0, 2, 0)]);
            for i in v { send(&[i]); }
            pump(1800);
            check(read_edit().trim_end(), "Việt Nam đẹp");
            // Chữ đậm và phông mới phải còn khi sao chép ra lại.
            let rtf = unsafe {
                SendMessageW(EDIT, 0xB1, 0, -1);
                SendMessageW(EDIT, 0x301, 0, 0);
                OpenClipboard(0);
                let h = GetClipboardData(RegisterClipboardFormatW(w("Rich Text Format").as_ptr()));
                let p = if h != 0 { GlobalLock(h) as *const u8 } else { core::ptr::null() };
                let s = if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p as _).to_string_lossy().into_owned() };
                CloseClipboard();
                s
            };
            let part = rtf.split("Vi\\u7879?t ").nth(1).unwrap_or("");
            check(if part.starts_with("\\i") { "Nam nghiêng" } else { &rtf }, "Nam nghiêng");
            let font = rtf.split("{\\f0").nth(1).and_then(|x| x.split(';').next()).unwrap_or("");
            check(font.trim_start_matches(|c| c != ' '), " Times New Roman");
        }
        _ => {
            println!("Bấm vào ứng dụng cần thử trong 5 giây. Dùng tài liệu trống.");
            sleep(Duration::from_secs(5));
            let excel = mode == "excel";
            for (k, _) in LINES { typed(k, ms); stroke(0x0D, None, ms.max(20)); }
            sleep(Duration::from_millis(500));
            stroke(if excel { 0x20 } else { 0x41 }, Some(0x11), 200);
            let seq = unsafe { GetClipboardSequenceNumber() };
            stroke(0x43, Some(0x11), 300);
            // Ứng dụng chậm có thể còn đang xử lý các phím đã gõ.
            for _ in 0..100 {
                if unsafe { GetClipboardSequenceNumber() } != seq { break; }
                sleep(Duration::from_millis(100));
            }
            sleep(Duration::from_millis(300));
            let got = clipboard();
            let mut g = got.lines();
            for (_, want) in LINES { check(g.next().unwrap_or("").trim_end(), want); }
        }
    }
    println!("{mode}, {ms} ms/phím: sai {bad} trên {total} ký tự");
    std::process::exit((bad > 0) as i32);
}
