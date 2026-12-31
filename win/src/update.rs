//! Báo khi có bản mới. Đây là chỗ duy nhất dùng mạng.
//!
//! Việc hỏi GitHub chạy ở một tiến trình riêng (`daukey.exe /ban-moi`), nên tiến trình gõ không bao giờ nối mạng.
//! Tiến trình đó chỉ gửi về hai số phiên bản; không tải và không cài gì.
use crate::{api::*, app, config::F, panel, rt, WM_VERSION};
use daukey_core::release::{newest, Version};
use alloc::{format, string::String, vec::Vec};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};

/// Nơi đăng mã nguồn và bản phát hành.
const REPO: &str = "klat-open/dau-key";
const HOST: &str = "api.github.com";
/// Tham số của tiến trình hỏi bản mới.
pub const ARG: &str = "/ban-moi";
pub const TIMER: usize = 90;
pub const FIRST: u32 = 60_000;
pub const DAY: u32 = 86_400_000;
const FAILED: u32 = u32::MAX;

/// Người dùng vừa bấm "Kiểm tra ngay" và đang chờ kết quả.
static ASKED: AtomicBool = AtomicBool::new(false);
/// Bản mới đã báo ở thông báo cạnh đồng hồ.
static FOUND: AtomicU32 = AtomicU32::new(0);

fn t<'a>(vi: &'a str, en: &'a str) -> &'a str { if app(|a| a.cfg.on(F::English)) == Some(true) { en } else { vi } }

/// Hỏi GitHub ở tiến trình riêng; kết quả về bằng tin `WM_VERSION`.
pub fn start(asked: bool) {
    if asked && ASKED.swap(true, SeqCst) { return; }
    let mut line = w(&format!("\"{}\" {ARG}", rt::exe_path()));
    unsafe {
        let mut si: STARTUPINFO = core::mem::zeroed();
        si.size = core::mem::size_of::<STARTUPINFO>() as u32;
        si.b[7] = 0x80; // con trỏ chuột không đổi sang hình chờ
        let mut pi = [0isize; 3]; // hai handle rồi hai số 32 bit
        if CreateProcessW(core::ptr::null(), line.as_mut_ptr(), 0, 0, 0, 0x4000, 0, core::ptr::null(), &si, pi.as_mut_ptr()) != 0 {
            CloseHandle(pi[0]);
            CloseHandle(pi[1]);
        } else { result(FAILED, FAILED); }
    }
}

/// `stable`: bản chính thức mới nhất; `any`: mới nhất kể cả beta. 0: chưa có.
pub fn result(stable: u32, any: u32) {
    let asked = ASKED.swap(false, SeqCst);
    let Some((beta, seen)) = app(|a| (a.cfg.on(F::Beta), a.cfg.seen)) else { return };
    let new = if beta { any } else { stable };
    let now = env!("CARGO_PKG_VERSION");
    if new != FAILED && Version::parse(now).is_some_and(|v| v.0 < new) {
        let v = Version(new).text();
        if asked {
            let s = if t("", "e").is_empty() { format!("Đã có Dấu Key {v}. Bạn đang dùng bản {now}.\n\nMở trang tải về?") }
                else { format!("Dấu Key {v} is available. You have {now}.\n\nOpen the download page?") };
            if panel::ask(&s) { release_page(new); }
        } else if new != seen {
            // Mỗi bản chỉ báo một lần.
            FOUND.store(new, SeqCst);
            app(|a| { a.cfg.seen = new; });
            panel::save_later();
            let (title, s) = (format!("{} {v}", t("Đã có Dấu Key", "New version: Dấu Key")), t("Bấm vào đây để mở trang tải về.", "Click here to open the download page."));
            app(|a| a.balloon(&title, s));
        }
    } else if asked {
        panel::note(&match new {
            FAILED => String::from(t("Không kiểm tra được bản mới. Hãy xem lại kết nối mạng rồi thử lại.", "Could not check for a new version. Check your connection and try again.")),
            0 => String::from(t("Chưa có bản phát hành nào trên GitHub.", "There are no releases on GitHub yet.")),
            _ => format!("{} ({now}).", t("Bạn đang dùng bản mới nhất", "You have the latest version")),
        });
    }
}
/// Bấm vào thông báo cạnh đồng hồ.
pub fn clicked() { let v = FOUND.load(SeqCst); if v != 0 { release_page(v); } }
fn release_page(v: u32) { rt::browse(&format!("https://github.com/{REPO}/releases/tag/v{}", Version(v).text())); }
pub fn source_page() { rt::browse(&format!("https://github.com/{REPO}")); }

/// Phần chạy trong tiến trình riêng.
pub fn child() {
    let (a, b) = match unsafe { fetch() } {
        Some(s) => { let r = newest(&s); (r.0.map_or(0, |v| v.0), r.1.map_or(0, |v| v.0)) }
        None => (FAILED, FAILED),
    };
    unsafe {
        let h = FindWindowW(w("DauKey").as_ptr(), w("DauKey").as_ptr());
        if h != 0 { PostMessageW(h, WM_VERSION, a as usize, b as isize); }
    }
}

/// Nội dung danh sách bản phát hành. Thư viện mạng chỉ được nạp tại đây.
unsafe fn fetch() -> Option<String> {
    let m = LoadLibraryW(w("winhttp.dll").as_ptr());
    macro_rules! f { ($n:literal, $($t:ty),*) => {{
        let p = GetProcAddress(m, $n.as_ptr() as usize);
        if p == 0 { return None; }
        core::mem::transmute::<usize, unsafe extern "system" fn($($t),*) -> isize>(p)
    }} }
    let open = f!(c"WinHttpOpen", W, u32, usize, usize, u32);
    let option = f!(c"WinHttpSetOption", H, u32, *const u32, u32);
    let timeouts = f!(c"WinHttpSetTimeouts", H, i32, i32, i32, i32);
    let connect = f!(c"WinHttpConnect", H, W, u32, u32);
    let request = f!(c"WinHttpOpenRequest", H, W, W, usize, usize, usize, u32);
    let send = f!(c"WinHttpSendRequest", H, W, u32, usize, u32, u32, usize);
    let receive = f!(c"WinHttpReceiveResponse", H, usize);
    let query = f!(c"WinHttpQueryHeaders", H, u32, usize, *mut u32, *mut u32, usize);
    let read = f!(c"WinHttpReadData", H, *mut u8, u32, *mut u32);
    // Tên chung, không kèm phiên bản hay thông tin máy. 4: theo proxy của hệ thống (Windows 8.1 trở lên).
    let agent = w("DauKey");
    let s = match open(agent.as_ptr(), 4, 0, 0, 0) { 0 => open(agent.as_ptr(), 0, 0, 0, 0), s => s };
    if s == 0 { return None; }
    // TLS 1.2 và 1.3; Windows cũ không biết 1.3, và Windows 7 không tự bật 1.2.
    if option(s, 84, &0x2800, 4) as i32 == 0 { option(s, 84, &0x800, 4); }
    timeouts(s, 10_000, 10_000, 10_000, 10_000);
    let c = connect(s, w(HOST).as_ptr(), 443, 0);
    let r = request(c, w("GET").as_ptr(), w(&format!("/repos/{REPO}/releases?per_page=30")).as_ptr(), 0, 0, 0, 0x80_0000);
    if r == 0 || send(r, w("Accept: application/vnd.github+json").as_ptr(), u32::MAX, 0, 0, 0, 0) as i32 == 0 || receive(r, 0) as i32 == 0 { return None; }
    let (mut code, mut n) = (0u32, 4u32);
    query(r, 0x2000_0013, 0, &mut code, &mut n, 0);
    // Repo chưa có bản phát hành, hoặc chưa công khai.
    if code == 404 { return Some(String::new()); }
    if code != 200 { return None; }
    let mut out: Vec<u8> = Vec::new();
    let mut buf = [0u8; 4096];
    while out.len() < 4 << 20 {
        let mut n = 0;
        if read(r, buf.as_mut_ptr(), 4096, &mut n) as i32 == 0 { return None; }
        if n == 0 { break; }
        out.extend_from_slice(&buf[..n as usize]);
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}
