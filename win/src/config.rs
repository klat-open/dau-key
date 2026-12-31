//! Cấu hình dạng văn bản, nằm cạnh tệp chạy (portable) hoặc trong %APPDATA%\DauKey.
use daukey_core::{lists, hotkeys::{Hotkey, Hotkeys}, Charset, Keymap, MacroTable, Method, Options};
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
    PerApp, Clip, ShowPanel, Beep, English, StripConv,
    FixTone, Chat, Symbols, BeepBad, Admin,
    Words, Cjk, Yield, MacrosOff,
    Update, Beta }
pub const FLAGS: [(&str, &str, &str, bool); 35] = [
    ("tieng_viet", "Gõ tiếng Việt", "Type Vietnamese", true),
    ("dau_kieu_moi", "Đặt dấu kiểu mới (hoà, thuý)", "Modern tone placement (hoà, thuý)", true),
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
    ("sua_hoi_nga", "Sửa hỏi, ngã khi chắc chắn (nhửng = những)", "Fix certain hỏi/ngã mistakes (nhửng = những)", false),
    ("viet_tat_chat", "Viết tắt nhắn tin có sẵn (dc = được, ntn...)", "Built-in chat shorthand (dc = được, ntn...)", false),
    ("ky_hieu", "Ký hiệu có sẵn (\\alpha = α, \\leq = ≤...)", "Built-in symbols (\\alpha = α, \\leq = ≤...)", false),
    ("bao_sai", "Phát tiếng bíp khi từ có dấu sai chính tả", "Beep on misspelt words", false),
    ("quyen_admin", "Luôn chạy với quyền quản trị (Windows sẽ hỏi mỗi lần mở)", "Always run as administrator (Windows asks each time)", false),
    ("giu_tieng_anh", "Giữ đúng từ tiếng Anh khi gõ Telex (different, office...)", "Keep English words intact in Telex (different, office...)", true),
    ("ngung_cjk", "Tạm ngừng khi dùng bàn phím Nhật, Trung, Hàn", "Pause on Japanese, Chinese, Korean keyboards", true),
    ("nhuong_phim_tat", "Nhường phím tắt cho ứng dụng đã loại trừ", "Leave hotkeys to excluded applications", true),
    ("go_tat_loai_tru", "Gõ tắt cả trong ứng dụng đã loại trừ", "Macros in excluded applications too", false),
    ("kiem_tra_ban_moi", "Tự kiểm tra bản mới mỗi ngày (hỏi github.com)", "Check for new versions daily (asks github.com)", false),
    ("ban_beta", "Báo cả bản beta, không chỉ bản chính thức", "Include beta versions, not only official ones", false),
];

/// Tên tiếng Anh của những tên trong lõi viết bằng tiếng Việt.
const NAMES: [(&str, &str); 28] = [("Telex đơn giản", "Simple Telex"), ("Tự định nghĩa", "Custom"), ("Unicode tổ hợp (CP 1258)", "Unicode combining (CP 1258)"),
    ("NCR thập phân (&#7879;)", "NCR decimal (&#7879;)"), ("NCR thập lục phân (&#x1EC7;)", "NCR hexadecimal (&#x1EC7;)"), ("Chuỗi C (\\x1EC7)", "C string (\\x1EC7)"),
    ("Dấu sắc", "Acute tone (á)"), ("Dấu huyền", "Grave tone (à)"), ("Dấu hỏi", "Hook tone (ả)"), ("Dấu ngã", "Tilde tone (ã)"), ("Dấu nặng", "Dot tone (ạ)"),
    ("Xóa dấu thanh", "Remove tone"), ("a thành â", "a to â"), ("e thành ê", "e to ê"), ("o thành ô", "o to ô"), ("Mũ cho â ê ô", "Circumflex: â ê ô"),
    ("Móc cho ơ ư", "Horn: ơ ư"), ("Trăng cho ă", "Breve: ă"), ("Móc và trăng", "Horn and breve"), ("Móc, trăng, riêng thành ư", "Horn, breve, alone gives ư"),
    ("d thành đ", "d to đ"), ("Gõ thẳng ă", "Type ă"), ("Gõ thẳng â", "Type â"), ("Gõ thẳng ê", "Type ê"), ("Gõ thẳng ô", "Type ô"), ("Gõ thẳng ơ", "Type ơ"),
    ("Gõ thẳng ư", "Type ư"), ("Gõ thẳng đ", "Type đ")];
pub fn name(s: &'static str, en: bool) -> &'static str { if en { NAMES.iter().find(|n| n.0 == s).map_or(s, |n| n.1) } else { s } }

/// Cấu hình riêng của một ứng dụng. 0 luôn là "theo chung".
#[derive(Clone, Default, PartialEq)]
pub struct Rule {
    pub exe: String,
    /// Chỉ số trong các bảng MODES, Method::LIST (+1), Charset::ALL (+1), SENDS.
    pub v: [usize; N_COL],
}
pub const MODES: [(&str, &str, &str); 4] = [("", "Theo chung", "Default"), ("viet", "Mở ra là tiếng Việt", "Start in Vietnamese"),
    ("anh", "Mở ra là tiếng Anh", "Start in English"), ("tat", "Không can thiệp (loại trừ)", "Leave alone (exclude)")];
pub const SENDS: [(&str, &str, &str); 4] = [("", "Theo chung", "Default"), ("thang", "Gửi thẳng", "Direct"),
    ("goi_y", "Hủy gợi ý tự điền trước", "Cancel autofill first"), ("clipboard", "Qua clipboard", "Through the clipboard")];
/// Số cột của cấu hình riêng.
pub const N_COL: usize = 4;
pub const OFF: usize = 3;
pub const SUGGEST_FIX: usize = 2;
impl Rule {
    /// Khóa của từng lựa chọn, theo cột.
    fn key(col: usize, i: usize) -> &'static str {
        match (col, i) { (_, 0) => "", (0, i) => MODES[i].0, (1, i) => Method::LIST[i - 1].1, (2, i) => Charset::ALL[i - 1].1, (_, i) => SENDS[i].0 }
    }
    pub fn count(col: usize) -> usize { [MODES.len(), Method::LIST.len() + 1, Charset::ALL.len() + 1, SENDS.len()][col] }
    pub fn label(col: usize, i: usize, en: bool) -> &'static str {
        let two = |x: (&str, &'static str, &'static str)| if en { x.2 } else { x.1 };
        match (col, i) { (0, i) => two(MODES[i]), (3, i) => two(SENDS[i]), (_, 0) => two(MODES[0]), (1, i) => name(Method::LIST[i - 1].2, en), (_, i) => name(Charset::ALL[i - 1].2, en) }
    }
    fn parse(t: &str) -> Option<Self> {
        let mut p = t.split(',').map(str::trim);
        let exe = p.next().filter(|e| !e.is_empty())?.to_lowercase();
        let mut v = [0; 4];
        for (col, x) in v.iter_mut().enumerate() {
            let k = p.next().unwrap_or("");
            *x = (0..Self::count(col)).find(|&i| Self::key(col, i) == k).unwrap_or(0);
        }
        Some(Rule { exe, v })
    }
    fn text(&self) -> String { (0..4).fold(self.exe.clone(), |s, c| s + "," + Self::key(c, self.v[c])) }
}

#[derive(Clone)]
pub struct Config {
    pub keys: Keys,
    pub flags: [bool; FLAGS.len()],
    pub method: Method,
    pub charset: Charset,
    pub custom: Keymap,
    pub apps: Vec<Rule>,
    /// Tệp gõ tắt đang dùng: tên trong thư mục cấu hình, hoặc đường dẫn đầy đủ.
    pub macro_file: String,
    pub keep: Vec<String>,
    /// Công cụ chuyển mã: nguồn (0 = tự nhận biết), đích, kiểu chữ.
    pub conv: [usize; 3],
    /// Chỉ số trong THEMES.
    pub theme: usize,
    pub first_run: bool,
    /// Bản mới nhất đã báo, để không báo lại.
    pub seen: u32,
    pub dir: String,
}

const SUGGEST: &str = "excel.exe chrome.exe msedge.exe brave.exe firefox.exe opera.exe vivaldi.exe coccoc.exe";
const MACROS: &str = "; Mỗi dòng: viết tắt=nội dung\r\nvn=Việt Nam\r\nko=không\r\ndc=được\r\n";
/// Ngăn cách phần cài đặt và bảng gõ tắt trong tệp xuất.
const BACKUP: &str = "[bang_go_tat]";
const KEEP: &str = include_str!("keep.txt");
/// Tạo bằng core/examples/tu-tieng-anh.rs; nguồn và giấy phép: THIRD-PARTY.txt.
pub const ENGLISH: &str = include_str!("en.txt");

fn dir() -> String {
    let here = rt::exe_dir();
    // Bộ cài đặt tạo tệp "installed" để cấu hình nằm theo từng người dùng.
    if rt::exists(&format!("{here}\\installed")) {
        if let Some(a) = rt::env("APPDATA") { return format!("{a}\\DauKey"); }
    }
    here
}
pub const THEMES: [(&str, &str, &str); 3] = [("he_thong", "Nền theo hệ thống: sáng hoặc tối theo cài đặt của Windows", "System theme: light or dark, following Windows"),
    ("sang", "Nền sáng: luôn dùng nền sáng", "Light theme: always light"), ("toi", "Nền tối: luôn dùng nền tối", "Dark theme: always dark")];
/// Các phần nhập và xuất được. Gõ tắt đứng cuối.
pub const PARTS: [(&str, &str); 6] = [("Tùy chọn chung: kiểu gõ, bảng mã, chính tả, tốc ký, hệ thống", "General options: input method, charset, spelling, shorthand, system"),
    ("Phím tắt", "Hotkeys"), ("Cấu hình riêng cho từng ứng dụng", "Per-application settings"), ("Kiểu gõ riêng", "Custom method"),
    ("Danh sách từ giữ nguyên", "Words to keep"), ("Bảng gõ tắt", "Macros")];
pub const MACRO_PART: usize = PARTS.len() - 1;
pub type Parts = [bool; PARTS.len()];
/// Có từ bản 0.3.5, khi dấu kiểu mới thành mặc định. Tệp không có dòng này ghi `dau_kieu_moi=0`
/// chỉ vì đó là mặc định cũ, nên không tính là lựa chọn của người dùng.
const VERSION: &str = "ban_cau_hinh";
fn is_old(text: &str) -> bool { !text.lines().any(|l| l.split_once('=').is_some_and(|x| x.0.trim() == VERSION)) }
/// Phần chứa dòng `khóa=giá trị`. Đường dẫn tệp gõ tắt thuộc riêng từng máy nên không tính.
fn part_of(line: &str) -> Option<usize> {
    let k = line.split_once('=')?.0.trim();
    match k {
        VERSION => Some(0),
        "ung_dung" => Some(2),
        "kieu_rieng" => Some(3),
        "tu_giu_nguyen" => Some(4),
        "kieu_go" | "bang_ma" | "chuyen_tu" | "chuyen_sang" | "chuyen_chu" | "nen" => Some(0),
        _ if ACTIONS.iter().any(|a| a.0 == k) => Some(1),
        _ if FLAGS.iter().any(|f| f.0 == k) => Some(0),
        _ => None,
    }
}
/// Tệp cần nhập: tệp Dấu Key đã xuất, daukey.ini, hoặc tệp chỉ có gõ tắt.
pub struct Import { text: String, pub macros: MacroTable, pub has: Parts }
impl Import {
    pub fn read(t: &str) -> Self {
        let t = t.trim_start_matches('\u{feff}');
        let (text, macros) = t.split_once(BACKUP).unwrap_or((t, ""));
        let mut has = [false; PARTS.len()];
        for p in text.lines().filter_map(part_of) { has[p] = true; }
        let macros = MacroTable::parse(if has == [false; PARTS.len()] && macros.is_empty() { text } else { macros });
        has[MACRO_PART] = !macros.is_empty();
        Import { text: text.into(), macros, has }
    }
}
/// Danh sách cách nhau bằng khoảng trắng, chữ thường.
pub fn words(t: &str) -> Vec<String> { t.to_lowercase().split_whitespace().map(String::from).collect() }
fn sorted(mut v: Vec<String>) -> Vec<String> { v.sort(); v.dedup(); v }

impl Config {
    pub fn load() -> Self {
        let d = dir();
        let mut c = Self::parse(rt::read(&format!("{d}\\daukey.ini")), d);
        // Lần đầu: theo ngôn ngữ đã chọn trong bộ cài.
        if c.first_run && rt::read(&format!("{}\\installed", rt::exe_dir())).is_some_and(|t| t.starts_with("en")) { c.set(F::English, true); }
        c
    }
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
        if is_old(&text) { flags[F::Modern as usize] = true; }
        Config {
            keys, flags,
            method: get("kieu_go").and_then(|v| Method::LIST.iter().find(|m| m.1 == v).map(|m| m.0)).unwrap_or(Method::Telex),
            charset: get("bang_ma").and_then(|v| Charset::ALL.iter().find(|m| m.1 == v).map(|m| m.0)).unwrap_or(Charset::Unicode),
            custom: get("kieu_rieng").map(|v| Keymap::parse(&v)).unwrap_or_else(|| Method::Telex.keymap()),
            apps: match get("ung_dung") {
                Some(t) => t.split('|').filter_map(Rule::parse).collect(),
                // Cấu hình của bản cũ, hoặc chưa có cấu hình.
                None => {
                    let mut v: Vec<Rule> = list("ung_dung_goi_y", SUGGEST).into_iter().map(|exe| Rule { exe, v: [0, 0, 0, SUGGEST_FIX] }).collect();
                    for exe in list("ung_dung_loai_tru", "") {
                        match v.iter_mut().find(|r| r.exe == exe) { Some(r) => r.v[0] = OFF, None => v.push(Rule { exe, v: [OFF, 0, 0, 0] }) }
                    }
                    v
                }
            },
            macro_file: get("tep_go_tat").filter(|f| !f.is_empty()).unwrap_or("gotat.txt".into()),
            keep: sorted(list("tu_giu_nguyen", KEEP)),
            conv: [num("chuyen_tu", 0, Charset::ALL.len() + 1), num("chuyen_sang", 0, Charset::ALL.len()), num("chuyen_chu", 0, 5)],
            theme: get("nen").and_then(|v| THEMES.iter().position(|x| x.0 == v)).unwrap_or(0),
            seen: get("da_bao_ban").and_then(|v| v.parse().ok()).unwrap_or(0),
            first_run, dir,
        }
    }
    pub fn on(&self, f: F) -> bool { self.flags[f as usize] }
    pub fn set(&mut self, f: F, v: bool) { self.flags[f as usize] = v; }
    pub fn set_keep(&mut self, t: &str) { self.keep = sorted(words(t)); }

    pub fn rule(&self, exe: &str) -> Rule { self.apps.iter().find(|r| r.exe == exe).cloned().unwrap_or_default() }
    /// Đổi cấu hình riêng; quy tắc "theo chung" hoàn toàn thì bỏ đi.
    pub fn set_rule(&mut self, r: Rule) {
        self.apps.retain(|x| x.exe != r.exe);
        if r.v != [0; 4] && !r.exe.is_empty() { self.apps.push(r); }
        self.apps.sort_by(|a, b| a.exe.cmp(&b.exe));
    }

    /// Tùy chọn cho lõi, có tính cấu hình riêng của ứng dụng.
    pub fn options(&self, r: &Rule) -> Options {
        let f = |x| self.on(x);
        let method = r.v[1].checked_sub(1).map_or(self.method, |i| Method::LIST[i].0);
        Options {
            keymap: if method == Method::Custom { self.custom.clone() } else { method.keymap() },
            charset: r.v[2].checked_sub(1).map_or(self.charset, |i| Charset::ALL[i].0), vietnamese: f(F::Viet), fix_tone: f(F::FixTone), modern_tone: f(F::Modern), spell: f(F::Spell), restore_invalid: f(F::Restore),
            free_marking: f(F::Free), loose_initials: f(F::Loose), brackets: f(F::Brackets), macros: f(F::Macros),
            macros_always: f(F::MacrosAlways), macros_case: f(F::MacrosCase), quick_consonants: f(F::QuickDouble), quick_start: f(F::QuickStart),
            quick_end: f(F::QuickEnd), auto_sac: f(F::AutoSac), shorthand: f(F::Shorthand), auto_cap: f(F::AutoCap),
            double_space: f(F::DoubleSpace), keep_words: f(F::Keep), english: f(F::Words),
        }
    }

    pub fn save(&self) {
        rt::mkdir(&self.dir);
        rt::write(&format!("{}\\daukey.ini", self.dir), self.text().as_bytes());
    }
    /// Nội dung tệp xuất, gồm các phần được chọn.
    pub fn export(&self, parts: Parts, table: &MacroTable) -> String {
        let mut t: String = "; Cấu hình Dấu Key\r\n".into();
        for l in self.text().lines().filter(|l| part_of(l).is_some_and(|p| parts[p])) { t += l; t += "\r\n"; }
        if parts[MACRO_PART] { t += BACKUP; t += "\r\n"; t += &table.text(); }
        t
    }
    /// Cấu hình mới sau khi lấy các phần được chọn từ tệp; phần còn lại giữ như đang dùng.
    pub fn import(&self, f: &Import, parts: Parts) -> Self {
        let mut t = String::new();
        // Khóa đứng trước được ưu tiên khi đọc.
        let old = is_old(&f.text);
        for l in f.text.lines().filter(|l| part_of(l).is_some_and(|p| parts[p]) && !(old && l.starts_with("dau_kieu_moi="))) { t += l; t += "\n"; }
        Self::parse(Some(t + &self.text()), self.dir.clone())
    }
    fn text(&self) -> String {
        let mut t = String::new();
        let mut put = |k: &str, v: &str| t += &format!("{k}={v}\r\n");
        put(VERSION, "2");
        put("kieu_go", Method::LIST.iter().find(|m| m.0 == self.method).map_or("telex", |m| m.1));
        put("bang_ma", Charset::ALL.iter().find(|m| m.0 == self.charset).map_or("unicode", |m| m.1));
        for (i, f) in FLAGS.iter().enumerate() { put(f.0, if self.flags[i] { "1" } else { "0" }); }
        for (i, a) in ACTIONS.iter().enumerate() { put(a.0, &self.keys.get(i).map(|h| h.to_string()).unwrap_or_default()); }
        for (k, v) in ["chuyen_tu", "chuyen_sang", "chuyen_chu"].iter().zip(self.conv) { put(k, &v.to_string()); }
        put("nen", THEMES[self.theme].0);
        put("kieu_rieng", &self.custom.text());
        put("ung_dung", &self.apps.iter().map(Rule::text).collect::<Vec<_>>().join("|"));
        put("da_bao_ban", &self.seen.to_string());
        put("tep_go_tat", &self.macro_file);
        put("tu_giu_nguyen", &self.keep.join(" "));
        t
    }

    pub fn extra(&self) -> MacroTable {
        let mut t = MacroTable::default();
        for (f, l) in [(F::Chat, lists::CHAT), (F::Symbols, lists::SYMBOLS)] { if self.on(f) { t.merge(MacroTable::parse(l)); } }
        t
    }

    fn macro_path(&self) -> String { if self.macro_file.contains('\\') { self.macro_file.clone() } else { format!("{}\\{}", self.dir, self.macro_file) } }
    pub fn macros(&self) -> MacroTable {
        let p = self.macro_path();
        if !rt::exists(&p) { rt::mkdir(&self.dir); rt::write(&p, MACROS.as_bytes()); }
        MacroTable::parse(&rt::read(&p).unwrap_or_default())
    }
    pub fn save_macros(&self, t: &MacroTable) -> bool { rt::write(&self.macro_path(), t.text().as_bytes()) }
}
