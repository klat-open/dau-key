//! Phần nền tối thiểu thay cho thư viện chuẩn: bộ nhớ, tệp, biến môi trường.
use crate::api::*;
use alloc::{format, string::String, vec, vec::Vec};
use core::alloc::{GlobalAlloc, Layout};

struct Heap;
unsafe impl GlobalAlloc for Heap {
    // HeapAlloc căn 8 byte (32-bit) hoặc 16 byte (64-bit), đủ cho mọi kiểu dùng ở đây.
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { HeapAlloc(GetProcessHeap(), 0, l.size()) }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) { HeapFree(GetProcessHeap(), 0, p); }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 { HeapReAlloc(GetProcessHeap(), 0, p, n) }
}
#[global_allocator] static HEAP: Heap = Heap;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { unsafe { ExitProcess(101) } }

pub fn exe_path() -> String {
    let mut b = vec![0u16; 1024];
    unsafe { GetModuleFileNameW(0, b.as_mut_ptr(), 1024); }
    from_w(&b)
}
pub fn exe_dir() -> String { exe_path().rsplit_once('\\').map(|x| x.0.into()).unwrap_or_default() }
pub fn env(k: &str) -> Option<String> {
    let mut b = vec![0u16; 1024];
    let n = unsafe { GetEnvironmentVariableW(w(k).as_ptr(), b.as_mut_ptr(), 1024) };
    (n > 0 && n < 1024).then(|| from_w(&b))
}
pub fn exists(p: &str) -> bool { unsafe { GetFileAttributesW(w(p).as_ptr()) != u32::MAX } }
pub fn mkdir(p: &str) { unsafe { CreateDirectoryW(w(p).as_ptr(), 0); } }
/// Đọc tệp chữ: UTF-8 hoặc UTF-16 có BOM.
pub fn read(p: &str) -> Option<String> {
    let b = read_bytes(p)?;
    Some(if b.starts_with(&[0xFF, 0xFE]) {
        String::from_utf16_lossy(&b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())
    } else { String::from_utf8_lossy(b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&b)).into_owned() })
}
pub fn read_bytes(p: &str) -> Option<Vec<u8>> {
    unsafe {
        let h = CreateFileW(w(p).as_ptr(), 0x8000_0000, 3, 0, 3, 0, 0);
        if h == -1 { return None; }
        let len = GetFileSize(h, core::ptr::null_mut()).min(16 << 20);
        let mut b: Vec<u8> = vec![0; len as usize];
        let mut n = 0;
        ReadFile(h, b.as_mut_ptr(), len, &mut n, 0);
        CloseHandle(h);
        b.truncate(n as usize);
        Some(b)
    }
}
/// Ghi ra tệp tạm rồi thay thế, để mất điện giữa chừng không làm hỏng cấu hình.
pub fn write(p: &str, s: &[u8]) -> bool {
    unsafe {
        let tmp = w(&format!("{p}.tmp"));
        let h = CreateFileW(tmp.as_ptr(), 0x4000_0000, 0, 0, 2, 0x80, 0);
        if h == -1 { return false; }
        let mut n = 0;
        let ok = WriteFile(h, s.as_ptr(), s.len() as u32, &mut n, 0) != 0 && n as usize == s.len();
        CloseHandle(h);
        ok && MoveFileExW(tmp.as_ptr(), w(p).as_ptr(), 1) != 0
    }
}
/// Mở trang web hoặc tệp bằng trình duyệt. Khi chạy với quyền quản trị thì nhờ Explorer, để trình duyệt chạy với quyền thường.
pub fn browse(url: &str) {
    if unsafe { IsUserAnAdmin() } != 0 { open("open", "explorer.exe", &alloc::format!("\"{url}\"")); } else { open("open", url, ""); }
}
/// `verb`: "open", hoặc "runas" để xin quyền quản trị.
pub fn open(verb: &str, exe: &str, args: &str) -> bool {
    unsafe { ShellExecuteW(0, w(verb).as_ptr(), w(exe).as_ptr(), w(args).as_ptr(), core::ptr::null(), 1) > 32 }
}
