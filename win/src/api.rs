//! Khai báo Win32 tối thiểu, viết tay để không kéo thêm thư viện.
#![allow(unused_imports, non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]
extern crate alloc;
use alloc::{string::String, vec::Vec};
pub type H = isize;
pub type W = *const u16;

#[repr(C)] #[derive(Clone, Copy)] pub struct KBDLL { pub vk: u32, pub scan: u32, pub flags: u32, pub time: u32, pub extra: usize }
#[repr(C)] #[derive(Clone, Copy)] pub struct KEYBDINPUT { pub vk: u16, pub scan: u16, pub flags: u32, pub time: u32, pub extra: usize }
/// INPUT có phần union lớn bằng MOUSEINPUT.
#[cfg(target_pointer_width = "64")]
#[repr(C)] #[derive(Clone, Copy)] pub struct INPUT { pub kind: u32, pub ki: KEYBDINPUT, pub pad: [u32; 2] }
#[cfg(target_pointer_width = "32")]
#[repr(C)] #[derive(Clone, Copy)] pub struct INPUT { pub kind: u32, pub ki: KEYBDINPUT, pub pad: [u32; 2] }
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)] pub struct MSG { pub hwnd: H, pub msg: u32, pub w: usize, pub l: isize, pub time: u32, pub pt: POINT }
#[repr(C)] pub struct WNDCLASS { pub style: u32, pub proc_: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    pub ce: i32, pub we: i32, pub inst: H, pub icon: H, pub cursor: H, pub bg: H, pub menu: W, pub name: W }
#[repr(C)] pub struct NOTIFYICONDATA { pub size: u32, pub hwnd: H, pub id: u32, pub flags: u32, pub msg: u32, pub icon: H,
    pub tip: [u16; 128], pub state: u32, pub mask: u32, pub info: [u16; 256], pub ver: u32, pub title: [u16; 64],
    pub iflags: u32, pub guid: [u8; 16], pub balloon: H }
#[repr(C)] pub struct PROCESSENTRY32W { pub size: u32, pub usage: u32, pub pid: u32, pub heap: usize, pub module: u32,
    pub threads: u32, pub parent: u32, pub pri: i32, pub flags: u32, pub exe: [u16; 260] }
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct RECT { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }

pub type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
pub type EnumProc = unsafe extern "system" fn(H, isize) -> i32;

#[repr(C)] pub struct TCITEM { pub mask: u32, pub state: u32, pub smask: u32, pub text: W, pub max: i32, pub image: i32, pub l: isize }
#[repr(C)] pub struct NMHDR { pub from: H, pub id: usize, pub code: i32 }
#[repr(C)] pub struct DRAWITEM { pub kind: u32, pub id: u32, pub item: u32, pub action: u32, pub state: u32, pub hwnd: H, pub dc: H, pub rc: RECT, pub data: usize }
/// Bản không có trường cuối, dùng được với mọi phiên bản comctl32.
#[repr(C)] pub struct TOOLINFO { pub size: u32, pub flags: u32, pub hwnd: H, pub id: usize, pub rc: RECT, pub inst: H, pub text: W, pub l: isize }
#[repr(C)] pub struct NMCUSTOMDRAW { pub hdr: NMHDR, pub stage: u32, pub dc: H, pub rc: RECT, pub item: usize, pub state: u32, pub l: isize }
#[repr(C)] #[derive(Default)] pub struct PAINTSTRUCT { pub dc: H, pub erase: i32, pub rc: RECT, pub restore: i32, pub inc: i32, pub res: [u8; 32] }
pub type SubclassProc = unsafe extern "system" fn(H, u32, usize, isize, usize, usize) -> isize;
#[repr(C)] pub struct OPENFILENAME { pub size: u32, pub owner: H, pub inst: H, pub filter: W, pub cf: *mut u16, pub cfn: u32, pub fi: u32,
    pub file: *mut u16, pub n: u32, pub title: *mut u16, pub nt: u32, pub dir: W, pub caption: W, pub flags: u32, pub fo: u16, pub fe: u16,
    pub ext: W, pub data: isize, pub hook: usize, pub templ: W, pub r1: usize, pub r2: u32, pub ex: u32 }
#[repr(C)] pub struct STARTUPINFO { pub size: u32, pub a: [usize; 3], pub b: [u32; 8], pub c: [u16; 2], pub d: [usize; 4] }
#[repr(C)] pub struct RAWINPUTDEVICE { pub page: u16, pub usage: u16, pub flags: u32, pub hwnd: H }
#[repr(C)] pub struct TRACKMOUSEEVENT { pub size: u32, pub flags: u32, pub hwnd: H, pub ms: u32 }
pub type WinEventProc = unsafe extern "system" fn(H, u32, H, i32, i32, u32, u32);
#[link(name = "comctl32")] extern "system" {
    pub fn InitCommonControls();
    pub fn SetWindowSubclass(h: H, f: SubclassProc, id: usize, data: usize) -> i32;
    pub fn DefSubclassProc(h: H, m: u32, w: usize, l: isize) -> isize;
}
#[link(name = "uxtheme")] extern "system" { pub fn SetWindowTheme(h: H, app: W, ids: W) -> i32; }
#[link(name = "ntdll")] extern "system" { pub fn RtlGetVersion(v: *mut u32) -> i32; }
#[link(name = "comdlg32")] extern "system" {
    pub fn GetOpenFileNameW(o: *mut OPENFILENAME) -> i32;
    pub fn GetSaveFileNameW(o: *mut OPENFILENAME) -> i32;
}

#[link(name = "user32")] extern "system" {
    pub fn SetWindowsHookExW(id: i32, f: HookProc, m: H, t: u32) -> H;
    pub fn RegisterRawInputDevices(d: *const RAWINPUTDEVICE, n: u32, size: u32) -> i32;
    pub fn GetRawInputData(h: isize, cmd: u32, p: *mut u32, n: *mut u32, head: u32) -> u32;
    pub fn UnhookWindowsHookEx(h: H) -> i32;
    pub fn CallNextHookEx(h: H, c: i32, w: usize, l: isize) -> isize;
    pub fn SendInput(n: u32, p: *const INPUT, size: i32) -> u32;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn FindWindowW(c: W, n: W) -> H;
    pub fn GetForegroundWindow() -> H;
    pub fn SetForegroundWindow(h: H) -> i32;
    pub fn GetWindowThreadProcessId(h: H, pid: *mut u32) -> u32;
    pub fn GetKeyboardLayout(thread: u32) -> H;
    pub fn GetMessageW(m: *mut MSG, h: H, a: u32, b: u32) -> i32;
    pub fn PeekMessageW(m: *mut MSG, h: H, a: u32, b: u32, r: u32) -> i32;
    pub fn TranslateMessage(m: *const MSG) -> i32;
    pub fn DispatchMessageW(m: *const MSG) -> isize;
    pub fn PostQuitMessage(c: i32);
    pub fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
    pub fn PostThreadMessageW(t: u32, m: u32, w: usize, l: isize) -> i32;
    pub fn SendMessageW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn RegisterClassW(c: *const WNDCLASS) -> u16;
    pub fn RegisterWindowMessageW(n: W) -> u32;
    pub fn CreateWindowExW(ex: u32, c: W, n: W, s: u32, x: i32, y: i32, w: i32, h: i32, p: H, m: H, i: H, d: isize) -> H;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn DestroyWindow(h: H) -> i32;
    pub fn LoadIconW(i: H, n: usize) -> H;
    pub fn LoadImageW(i: H, n: usize, t: u32, w: i32, h: i32, f: u32) -> H;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn LoadCursorW(i: H, n: usize) -> H;
    pub fn SetFocus(h: H) -> H;
    pub fn GetWindowTextLengthW(h: H) -> i32;
    pub fn GetWindowTextW(h: H, p: *mut u16, n: i32) -> i32;
    pub fn SetWindowTextW(h: H, p: W) -> i32;
    pub fn EnumChildWindows(h: H, f: EnumProc, l: isize) -> i32;
    pub fn RegisterClipboardFormatW(n: W) -> u32;
    pub fn EnumWindows(f: EnumProc, l: isize) -> i32;
    pub fn MessageBoxW(h: H, t: W, c: W, f: u32) -> i32;
    pub fn SetTimer(h: H, id: usize, ms: u32, f: usize) -> usize;
    pub fn CreatePopupMenu() -> H;
    pub fn AppendMenuW(m: H, f: u32, id: usize, t: W) -> i32;
    pub fn TrackPopupMenu(m: H, f: u32, x: i32, y: i32, r: i32, h: H, rc: *const RECT) -> i32;
    pub fn SetMenuDefaultItem(m: H, i: u32, by_pos: u32) -> i32;
    pub fn AllowSetForegroundWindow(pid: u32) -> i32;
    pub fn DestroyMenu(m: H) -> i32;
    pub fn GetCursorPos(p: *mut POINT) -> i32;
    pub fn GetDC(h: H) -> H;
    pub fn ReleaseDC(h: H, d: H) -> i32;
    pub fn OpenClipboard(h: H) -> i32;
    pub fn CloseClipboard() -> i32;
    pub fn GetClipboardSequenceNumber() -> u32;
    pub fn GetClipboardData(f: u32) -> H;
    pub fn SetClipboardData(f: u32, h: H) -> H;
    pub fn EmptyClipboard() -> i32;
    pub fn IsClipboardFormatAvailable(f: u32) -> i32;
    pub fn CountClipboardFormats() -> i32;
    pub fn MessageBeep(k: u32) -> i32;
    pub fn KillTimer(h: H, id: usize) -> i32;
    pub fn GetDlgItem(h: H, id: i32) -> H;
    pub fn ShowWindow(h: H, c: i32) -> i32;
    pub fn EnableWindow(h: H, on: i32) -> i32;
    pub fn IsWindowVisible(h: H) -> i32;
    pub fn IsDialogMessageW(h: H, m: *const MSG) -> i32;
    pub fn AdjustWindowRect(r: *mut RECT, s: u32, menu: i32) -> i32;
    pub fn GetClassNameW(h: H, p: *mut u16, n: i32) -> i32;
    pub fn GetClientRect(h: H, r: *mut RECT) -> i32;
    pub fn GetWindowRect(h: H, r: *mut RECT) -> i32;
    pub fn MapWindowPoints(a: H, b: H, p: *mut POINT, n: u32) -> i32;
    pub fn InvalidateRect(h: H, r: *const RECT, erase: i32) -> i32;
    pub fn BeginPaint(h: H, p: *mut PAINTSTRUCT) -> H;
    pub fn EndPaint(h: H, p: *const PAINTSTRUCT) -> i32;
    pub fn FillRect(d: H, r: *const RECT, b: H) -> i32;
    pub fn FrameRect(d: H, r: *const RECT, b: H) -> i32;
    pub fn DrawFocusRect(d: H, r: *const RECT) -> i32;
    pub fn DrawTextW(d: H, t: W, n: i32, r: *mut RECT, f: u32) -> i32;
    pub fn GetFocus() -> H;
    pub fn TrackMouseEvent(t: *mut TRACKMOUSEEVENT) -> i32;
    pub fn GetDCEx(h: H, clip: H, f: u32) -> H;
    pub fn GetWindowDC(h: H) -> H;
    pub fn IsIconic(h: H) -> i32;
    pub fn SystemParametersInfoW(a: u32, n: u32, p: *mut i32, f: u32) -> i32;
    pub fn UpdateWindow(h: H) -> i32;
    pub fn SetLayeredWindowAttributes(h: H, key: u32, alpha: u8, f: u32) -> i32;
    pub fn GetParent(h: H) -> H;
    pub fn RedrawWindow(h: H, r: *const RECT, g: H, f: u32) -> i32;
    pub fn GetDlgCtrlID(h: H) -> i32;
    pub fn GetSysColor(i: i32) -> u32;
    pub fn GetWindow(h: H, c: u32) -> H;
    pub fn GetWindowLongW(h: H, i: i32) -> i32;
    pub fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, hh: i32, f: u32) -> i32;
    pub fn SetWinEventHook(a: u32, b: u32, m: H, f: WinEventProc, p: u32, t: u32, fl: u32) -> H;
}
#[link(name = "kernel32")] extern "system" {
    pub fn LoadLibraryW(n: W) -> H;
    /// `n`: con trỏ tới tên, hoặc số thứ tự.
    pub fn GetProcAddress(m: H, n: usize) -> usize;
    pub fn GetModuleHandleW(n: W) -> H;
    pub fn CreateProcessW(app: W, line: *mut u16, pa: usize, ta: usize, inherit: i32, f: u32, env: usize, dir: W, si: *const STARTUPINFO, pi: *mut isize) -> i32;
    pub fn OpenProcess(a: u32, i: i32, pid: u32) -> H;
    pub fn CloseHandle(h: H) -> i32;
    pub fn TerminateProcess(h: H, c: u32) -> i32;
    pub fn WaitForSingleObject(h: H, ms: u32) -> u32;
    pub fn QueryFullProcessImageNameW(h: H, f: u32, p: *mut u16, n: *mut u32) -> i32;
    pub fn CreateToolhelp32Snapshot(f: u32, pid: u32) -> H;
    pub fn Process32FirstW(s: H, e: *mut PROCESSENTRY32W) -> i32;
    pub fn Process32NextW(s: H, e: *mut PROCESSENTRY32W) -> i32;
    pub fn CreateMutexW(a: usize, o: i32, n: W) -> H;
    pub fn ExitProcess(c: u32) -> !;
    pub fn GetProcessHeap() -> H;
    pub fn HeapAlloc(h: H, f: u32, n: usize) -> *mut u8;
    pub fn HeapReAlloc(h: H, f: u32, p: *mut u8, n: usize) -> *mut u8;
    pub fn HeapFree(h: H, f: u32, p: *mut u8) -> i32;
    pub fn GetModuleFileNameW(m: H, p: *mut u16, n: u32) -> u32;
    pub fn GetEnvironmentVariableW(k: W, p: *mut u16, n: u32) -> u32;
    pub fn GetFileAttributesW(p: W) -> u32;
    pub fn CreateDirectoryW(p: W, a: usize) -> i32;
    pub fn CreateFileW(p: W, a: u32, s: u32, sa: usize, d: u32, f: u32, t: H) -> H;
    pub fn GetFileSize(h: H, hi: *mut u32) -> u32;
    pub fn ReadFile(h: H, p: *mut u8, n: u32, r: *mut u32, o: usize) -> i32;
    pub fn WriteFile(h: H, p: *const u8, n: u32, r: *mut u32, o: usize) -> i32;
    pub fn MoveFileExW(a: W, b: W, f: u32) -> i32;
    pub fn GetLastError() -> u32;
    pub fn GetCommandLineW() -> W;
    pub fn Sleep(ms: u32);
    pub fn GlobalAlloc(f: u32, n: usize) -> H;
    pub fn GlobalSize(h: H) -> usize;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetTickCount() -> u32;
    pub fn GetCurrentThreadId() -> u32;
    pub fn GetCurrentThread() -> H;
    pub fn SetThreadPriority(t: H, p: i32) -> i32;
    pub fn CreateThread(sa: usize, stack: usize, f: unsafe extern "system" fn(usize) -> u32, p: usize, fl: u32, id: *mut u32) -> H;
    pub fn AcquireSRWLockExclusive(l: *mut usize);
    pub fn ReleaseSRWLockExclusive(l: *mut usize);
    pub fn GlobalLock(h: H) -> *const u16;
    pub fn GlobalUnlock(h: H) -> i32;
}
#[link(name = "shell32")] extern "system" {
    pub fn Shell_NotifyIconW(m: u32, d: *mut NOTIFYICONDATA) -> i32;
    pub fn IsUserAnAdmin() -> i32;
    pub fn ShellExecuteW(h: H, v: W, f: W, a: W, d: W, s: i32) -> H;
}
#[link(name = "gdi32")] extern "system" {
    pub fn GetDeviceCaps(d: H, i: i32) -> i32;
    pub fn CreateCompatibleDC(d: H) -> H;
    pub fn CreateCompatibleBitmap(d: H, w: i32, h: i32) -> H;
    pub fn DeleteDC(d: H) -> i32;
    pub fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, sx: i32, sy: i32, op: u32) -> i32;
    pub fn SetPixelV(d: H, x: i32, y: i32, c: u32) -> i32;
    pub fn CreateSolidBrush(c: u32) -> H;
    pub fn CreatePen(s: i32, n: i32, c: u32) -> H;
    pub fn SelectObject(d: H, o: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn Polyline(d: H, p: *const POINT, n: i32) -> i32;
    pub fn SetTextColor(d: H, c: u32) -> u32;
    pub fn SetBkColor(d: H, c: u32) -> u32;
    pub fn SetBkMode(d: H, m: i32) -> i32;
    pub fn ExcludeClipRect(d: H, l: i32, t: i32, r: i32, b: i32) -> i32;
    pub fn CreateFontW(h: i32, w: i32, e: i32, o: i32, wt: i32, i: u32, u: u32, s: u32, c: u32, op: u32, cp: u32, q: u32, p: u32, n: W) -> H;
}
#[link(name = "advapi32")] extern "system" {
    pub fn RegCreateKeyExW(k: isize, s: W, r: u32, c: W, o: u32, a: u32, sa: usize, out: *mut H, d: *mut u32) -> i32;
    pub fn RegSetValueExW(k: H, n: W, r: u32, t: u32, d: *const u8, l: u32) -> i32;
    pub fn RegDeleteValueW(k: H, n: W) -> i32;
    pub fn RegQueryValueExW(k: H, n: W, r: usize, t: *mut u32, d: *mut u8, l: *mut u32) -> i32;
    pub fn RegGetValueW(k: H, sub: W, n: W, f: u32, t: *mut u32, p: *mut u32, len: *mut u32) -> i32;
    pub fn RegCloseKey(k: H) -> i32;
}

pub fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
pub fn from_w(p: &[u16]) -> String {
    String::from_utf16_lossy(&p[..p.iter().position(|&c| c == 0).unwrap_or(p.len())])
}
pub fn key_input(vk: u16, scan: u16, flags: u32, extra: usize) -> INPUT {
    INPUT { kind: 1, ki: KEYBDINPUT { vk, scan, flags, time: 0, extra }, pad: [0; 2] }
}
/// Nhấn và nhả một phím ảo.
pub fn tap(v: &mut Vec<INPUT>, vk: u16, extra: usize) {
    v.push(key_input(vk, 0, 0, extra));
    v.push(key_input(vk, 0, 2, extra));
}
pub fn send(v: &[INPUT]) -> bool {
    unsafe { SendInput(v.len() as u32, v.as_ptr(), core::mem::size_of::<INPUT>() as i32) == v.len() as u32 }
}
const _: () = assert!(core::mem::size_of::<INPUT>() == if cfg!(target_pointer_width = "64") { 40 } else { 28 });
