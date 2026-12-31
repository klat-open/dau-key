//! Phát hiện bộ gõ khác đang chạy và đóng chúng khi người dùng đồng ý.
use crate::api::*;
use alloc::{format, string::String, vec, vec::Vec};

/// Tên tệp chạy (chữ thường, không có .exe), so khớp phần đầu.
const KNOWN: &[(&str, &str)] = &[
    ("unikey", "UniKey"), ("evkey", "EVKey"), ("openkey", "OpenKey"), ("gotiengviet", "GoTiengViet"),
    ("vietkey", "Vietkey"), ("vknt", "Vietkey"), ("winvnkey", "WinVNKey"), ("ngosen", "Ngó Sen"),
];

pub struct Rival { pub pid: u32, pub name: &'static str, pub exe: String }

pub fn find() -> Vec<Rival> {
    let mut out = vec![];
    unsafe {
        let me = GetCurrentProcessId();
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap == -1 { return out; }
        let mut e: PROCESSENTRY32W = core::mem::zeroed();
        e.size = core::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        while ok != 0 {
            let exe = from_w(&e.exe);
            let low = exe.to_lowercase();
            if e.pid != me {
                if let Some(k) = KNOWN.iter().find(|k| low.starts_with(k.0)) {
                    out.push(Rival { pid: e.pid, name: k.1, exe });
                }
            }
            ok = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
    }
    out
}

unsafe extern "system" fn ask_close(h: H, l: isize) -> i32 {
    let (pid, msg) = *(l as *const (u32, u32));
    let mut p = 0;
    let t = GetWindowThreadProcessId(h, &mut p);
    if p == pid {
        if msg == 0x12 { PostThreadMessageW(t, msg, 0, 0); } else { PostMessageW(h, msg, 0, 0); }
    }
    1
}

/// Yêu cầu thoát nhẹ nhàng: WM_CLOSE, rồi WM_QUIT. Không bao giờ tự ép dừng.
fn close_gently(pid: u32) -> bool {
    unsafe {
        let h = OpenProcess(0x0010_0000, 0, pid); // SYNCHRONIZE
        if h == 0 { return false; }
        let mut gone = WaitForSingleObject(h, 0) == 0;
        for msg in [0x10u32, 0x12] {
            if gone { break; }
            let arg = (pid, msg);
            EnumWindows(ask_close, &arg as *const _ as isize);
            gone = WaitForSingleObject(h, 1500) == 0;
        }
        CloseHandle(h);
        gone
    }
}

fn force(pid: u32) -> bool {
    unsafe {
        let h = OpenProcess(0x0010_0001, 0, pid);
        if h == 0 { return false; }
        let ok = TerminateProcess(h, 0) != 0 && WaitForSingleObject(h, 1500) == 0;
        CloseHandle(h);
        ok
    }
}

fn names(r: &[Rival]) -> String {
    r.iter().map(|r| format!("  •  {} ({})", r.name, r.exe)).collect::<Vec<_>>().join("\n")
}
fn ask(text: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(0, w(text).as_ptr(), w("Dấu Key").as_ptr(), flags | 0x40000 | 0x10000) }
}

/// Trả về false nếu người dùng chọn không khởi động.
pub fn resolve(en: bool) -> bool {
    let t = |vi: &'static str, e: &'static str| if en { e } else { vi };
    let found = find();
    if found.is_empty() { return true; }
    // Yes / No / Cancel
    match ask(&format!("{}\n\n{}\n\n{}", t("Đang có bộ gõ khác chạy:", "Another input method is running:"), names(&found),
        t("Hai bộ gõ chạy cùng lúc sẽ làm chữ bị lặp hoặc mất dấu.\n\nYes: đóng các bộ gõ này rồi tiếp tục\nNo: giữ nguyên và vẫn tiếp tục\nCancel: thoát Dấu Key",
          "Two input methods at once cause repeated letters or lost marks.\n\nYes: close them and continue\nNo: leave them and continue\nCancel: exit Dấu Key")), 0x33) {
        6 => {}
        7 => return true,
        _ => return false,
    }
    let left: Vec<Rival> = found.into_iter().filter(|r| !close_gently(r.pid)).collect();
    if left.is_empty() { return true; }
    if ask(&format!("{}\n\n{}\n\n{}", t("Chưa đóng được:", "Still running:"), names(&left),
        t("Buộc dừng các chương trình này? Cài đặt chưa lưu của chúng có thể bị mất.", "Force them to stop? Their unsaved settings may be lost.")), 0x134) == 6 {
        let stuck: Vec<Rival> = left.into_iter().filter(|r| !force(r.pid)).collect();
        if !stuck.is_empty() {
            ask(&format!("{}\n\n{}\n\n{}", t("Windows không cho phép đóng:", "Windows did not allow closing:"), names(&stuck),
                t("Có thể chúng chạy với quyền Admin. Hãy tự thoát chúng từ khay hệ thống.", "They may be running as administrator. Please exit them from the system tray.")), 0x30);
        }
    }
    true
}
