//! Cấu hình dạng văn bản, nằm cạnh tệp chạy (portable) hoặc trong %APPDATA%\DauKey.
use daukey_core::{hotkeys::{Hotkey, Hotkeys}, Charset, Keymap, MacroTable, Method, Options};
use crate::rt;
use alloc::{format, string::{String, ToString}, vec::Vec};

/// Chức năng có phím tắt: (khóa trong tệp cấu hình, nhãn, nhãn tiếng Anh, mặc định).
pub const ACTIONS: [(&str, &str, &str, &str); 18] = [
    ("phim_anh_viet", "Chuyển Anh/Việt", "Toggle Vietnamese", "Ctrl+Shift"),
    ("phim_kieu_go", "Đổi kiểu gõ", "Next input method", ""),
    ("phim_go_tat", "Bật/tắt gõ tắt", "Toggle macros", ""),
    ("phim_loai_tru", "Loại trừ ứng dụng đang mở", "Exclude current app", ""),
    ("phim_sua_go_tat", "Mở bảng gõ tắt", "Open macro table", ""),
    ("phim_bang", "Mở bảng điều khiển", "Open control panel", ""),
    ("phim_mo_chuyen_ma", "Mở công cụ chuyển mã", "Open converter", "Ctrl+Shift+F6"),
    ("phim_chuyen_ma", "Chuyển mã vùng chọn", "Convert selection", "Ctrl+Shift+F9"),
    ("phim_khoi_phuc", "Trả từ về phím đã gõ", "Restore typed keys", "Ctrl+Alt"),
    ("phim_bang_ma", "Đổi bảng mã", "Next charset", ""),
    ("phim_unicode", "Dùng bảng mã Unicode", "Use Unicode", ""),
    ("phim_tcvn3", "Dùng bảng mã TCVN3", "Use TCVN3", ""),
    ("phim_vni", "Dùng bảng mã VNI", "Use VNI Windows", ""),
    ("phim_toc_ky", "Bật/tắt tốc ký", "Toggle shorthand", ""),
    ("phim_chu_hoa", "Vùng chọn: CHỮ HOA", "Selection: UPPERCASE", ""),
    ("phim_chu_thuong", "Vùng chọn: chữ thường", "Selection: lowercase", ""),
    ("phim_bo_dau", "Vùng chọn: bỏ dấu", "Selection: strip marks", ""),
    ("phim_go_lai", "Vùng chọn: gõ lại có dấu", "Selection: retype keys", ""),
];
pub const N_ACT: usize = ACTIONS.len();
pub type Keys = Hotkeys<N_ACT>;

/// Các tùy chọn bật/tắt, theo thứ tự trong `FLAGS`.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum F { Viet, Modern, Spell, Restore, Free, Loose, Brackets, Keep, AutoCap, DoubleSpace,
    Macros, MacrosAlways, MacrosCase, Shorthand, QuickStart, QuickEnd, AutoSac, QuickDouble,
    PerApp, Clip, ShowPanel, Beep, English, StripConv }
pub const FLAGS: [(&str, &str, &str, bool); 24] = [
    ("tieng_viet", "Gõ tiếng Việt", "Type Vietnamese", true),
    ("dau_kieu_moi", "Đặt dấu kiểu mới (hoà, thuý)", "Modern tone placement (hoà, thuý)", false),
    ("kiem_tra_chinh_ta", "Kiểm tra chính tả khi bỏ dấu", "Check spelling while typing", true),
    ("khoi_phuc_tu_sai", "Tự trả lại phím gốc với từ sai", "Restore keys for invalid words", true),
    ("go_tu_do", "Gõ dấu ở vị trí bất kỳ trong từ", "Free marking", true),
    ("phu_am_la", "Chấp nhận f j w z và tên riêng (Krông, Pleiku)", "Allow f j w z and foreign initials", false),
    ("phim_ngoac", "Dùng phím [ ] để gõ ơ ư", "Type ơ ư with [ ]", false),
    ("giu_tu", "Giữ nguyên các từ sau (cách nhau bằng dấu cách):", "Keep these words as typed:", true),
    ("hoa_dau_cau", "Tự viết hoa đầu câu", "Capitalize sentences", false),
    ("cach_doi", "Hai dấu cách thành dấu chấm", "Double space types a period", false),
    ("go_tat", "Bật gõ tắt", "Enable macros", true),
    ("go_tat_khi_tat", "Gõ tắt cả khi đang gõ tiếng Anh", "Macros in English mode too", true),
    ("go_tat_hoa", "Viết hoa theo chữ viết tắt (Vn, VN)", "Match letter case (Vn, VN)", true),
    ("toc_ky", "Bật tốc ký", "Enable shorthand", false),
    ("tat_dau", "Chỉ phụ âm đầu: f = ph, j = gi, w = qu", "Initials only: f = ph, j = gi, w = qu", false),
    ("tat_cuoi", "Chỉ phụ âm cuối: g = ng, h = nh, k = ch", "Finals only: g = ng, h = nh, k = ch", false),
    ("tu_them_sac", "Tự thêm dấu sắc cho vần c, ch, p, t (viêt = viết)", "Add sắc before c, ch, p, t (viêt = viết)", false),
    ("go_tat_phu_am", "Gõ đôi phụ âm: cc = ch, kk = kh, nn = ng, tt = th...", "Doubled consonants: cc = ch, kk = kh, nn = ng...", false),
    ("nho_theo_ung_dung", "Nhớ chế độ Anh/Việt riêng cho từng ứng dụng", "Remember V/E mode per application", false),
    ("dung_clipboard", "Gửi chữ qua clipboard (chậm hơn, chỉ dùng khi ứng dụng không nhận chữ)", "Send text through the clipboard (slower, for stubborn apps)", false),
    ("hien_bang", "Hiện bảng điều khiển khi mở Dấu Key", "Show this panel when Dấu Key starts", true),
    ("tieng_bip", "Phát âm báo khi đổi Anh/Việt", "Beep when switching V/E", false),
    ("english", "English interface", "English interface", false),
    ("chuyen_bo_dau", "Bỏ dấu", "Strip marks", false),
];

pub struct Config {
    pub keys: Keys,
    pub flags: [bool; FLAGS.len()],
    pub method: Method,
    pub charset: Charset,
    pub custom: Keymap,
    /// Ứng dụng có gợi ý tự điền: hủy gợi ý trước khi xóa.
    pub suggest: Vec<String>,
    /// Ứng dụng không gõ tiếng Việt.
    pub exclude: Vec<String>,
    pub keep: Vec<String>,
    /// Công cụ chuyển mã: nguồn (0 = tự nhận biết), đích, kiểu chữ.
    pub conv: [usize; 3],
    pub first_run: bool,
    pub dir: String,
}

const SUGGEST: &str = "excel.exe chrome.exe msedge.exe brave.exe firefox.exe opera.exe vivaldi.exe coccoc.exe";
const MACROS: &str = "; Mỗi dòng: viết tắt=nội dung\r\nvn=Việt Nam\r\nko=không\r\ndc=được\r\n";
const KEEP: &str = include_str!("keep.txt");

fn dir() -> String {
    let here = rt::exe_dir();
    // Bộ cài đặt tạo tệp "installed" để cấu hình nằm theo từng người dùng.
    if rt::exists(&format!("{here}\\installed")) {
        if let Some(a) = rt::env("APPDATA") { return format!("{a}\\DauKey"); }
    }
    here
}
/// Danh sách cách nhau bằng khoảng trắng, chữ thường.
pub fn words(t: &str) -> Vec<String> { t.to_lowercase().split_whitespace().map(String::from).collect() }
fn sorted(mut v: Vec<String>) -> Vec<String> { v.sort(); v.dedup(); v }

impl Config {
    pub fn load() -> Self { let d = dir(); Self::parse(rt::read(&format!("{d}\\daukey.ini")), d) }
    /// Cài đặt gốc, giữ nguyên bảng gõ tắt.
    pub fn defaults() -> Self { Self::parse(None, dir()) }
    fn parse(file: Option<String>, dir: String) -> Self {
        let first_run = file.is_none();
        let text = file.unwrap_or_default();
        let get = |k: &str| text.lines().filter_map(|l| l.split_once('='))
            .find(|(a, _)| a.trim() == k).map(|(_, v)| v.trim().to_string());
        let list = |k: &str, d: &str| words(&get(k).unwrap_or(d.into()));
        let num = |k: &str, d: usize, max: usize| get(k).and_then(|v| v.parse().ok()).filter(|&n| n < max).unwrap_or(d);
        let mut keys = Keys::default();
        for (i, a) in ACTIONS.iter().enumerate() {
            // Phím trùng trong tệp sửa tay: chức năng đứng trước được giữ.
            let _ = keys.set(i, Hotkey::parse(&get(a.0).unwrap_or(a.3.into())));
        }
        let mut flags = [false; FLAGS.len()];
        for (i, f) in FLAGS.iter().enumerate() { flags[i] = get(f.0).map_or(f.3, |v| v == "1"); }
        Config {
            keys, flags,
            method: get("kieu_go").and_then(|v| Method::LIST.iter().find(|m| m.1 == v).map(|m| m.0)).unwrap_or(Method::Telex),
            charset: get("bang_ma").and_then(|v| Charset::ALL.iter().find(|m| m.1 == v).map(|m| m.0)).unwrap_or(Charset::Unicode),
            custom: get("kieu_rieng").map(|v| Keymap::parse(&v)).unwrap_or_else(|| Method::Telex.keymap()),
            suggest: list("ung_dung_goi_y", SUGGEST),
            exclude: list("ung_dung_loai_tru", ""),
            keep: sorted(list("tu_giu_nguyen", KEEP)),
            conv: [num("chuyen_tu", 0, Charset::ALL.len() + 1), num("chuyen_sang", 0, Charset::ALL.len()), num("chuyen_chu", 0, 5)],
            first_run, dir,
        }
    }
    pub fn on(&self, f: F) -> bool { self.flags[f as usize] }
    pub fn set(&mut self, f: F, v: bool) { self.flags[f as usize] = v; }
    pub fn set_keep(&mut self, t: &str) { self.keep = sorted(words(t)); }

    pub fn options(&self) -> Options {
        let f = |x| self.on(x);
        Options {
            keymap: if self.method == Method::Custom { self.custom.clone() } else { self.method.keymap() },
            charset: self.charset, vietnamese: f(F::Viet), modern_tone: f(F::Modern), spell: f(F::Spell), restore_invalid: f(F::Restore),
            free_marking: f(F::Free), loose_initials: f(F::Loose), brackets: f(F::Brackets), macros: f(F::Macros),
            macros_always: f(F::MacrosAlways), macros_case: f(F::MacrosCase), quick_consonants: f(F::QuickDouble), quick_start: f(F::QuickStart),
            quick_end: f(F::QuickEnd), auto_sac: f(F::AutoSac), shorthand: f(F::Shorthand), auto_cap: f(F::AutoCap),
            double_space: f(F::DoubleSpace), keep_words: f(F::Keep),
        }
    }

    pub fn save(&self) {
        rt::mkdir(&self.dir);
        let mut t = String::new();
        let mut put = |k: &str, v: &str| t += &format!("{k}={v}\r\n");
        put("kieu_go", Method::LIST.iter().find(|m| m.0 == self.method).map_or("telex", |m| m.1));
        put("bang_ma", Charset::ALL.iter().find(|m| m.0 == self.charset).map_or("unicode", |m| m.1));
        for (i, f) in FLAGS.iter().enumerate() { put(f.0, if self.flags[i] { "1" } else { "0" }); }
        for (i, a) in ACTIONS.iter().enumerate() { put(a.0, &self.keys.get(i).map(|h| h.to_string()).unwrap_or_default()); }
        for (k, v) in ["chuyen_tu", "chuyen_sang", "chuyen_chu"].iter().zip(self.conv) { put(k, &v.to_string()); }
        put("kieu_rieng", &self.custom.text());
        put("ung_dung_goi_y", &self.suggest.join(" "));
        put("ung_dung_loai_tru", &self.exclude.join(" "));
        put("tu_giu_nguyen", &self.keep.join(" "));
        rt::write(&format!("{}\\daukey.ini", self.dir), t.as_bytes());
    }

    fn macro_path(&self) -> String { format!("{}\\gotat.txt", self.dir) }
    pub fn macros(&self) -> MacroTable {
        let p = self.macro_path();
        if !rt::exists(&p) { rt::mkdir(&self.dir); rt::write(&p, MACROS.as_bytes()); }
        MacroTable::parse(&rt::read(&p).unwrap_or_default())
    }
    pub fn save_macros(&self, t: &MacroTable) -> bool { rt::write(&self.macro_path(), t.text().as_bytes()) }
}
