//! Cấu hình dạng văn bản, nằm cạnh tệp chạy (portable) hoặc trong %APPDATA%\BoGoTV.
use bogo_core::{hotkeys::{Hotkey, Hotkeys}, Method, Options};
use std::{fs, path::PathBuf};

/// Chức năng có phím tắt: (khóa trong tệp cấu hình, nhãn, mặc định).
pub const ACTIONS: [(&str, &str, &str); 5] = [
    ("phim_anh_viet", "Chuyển Anh/Việt", "Ctrl+Shift"),
    ("phim_kieu_go", "Chuyển Telex/VNI", ""),
    ("phim_go_tat", "Bật/tắt gõ tắt", ""),
    ("phim_loai_tru", "Bật/tắt bộ gõ cho ứng dụng đang mở", ""),
    ("phim_sua_go_tat", "Mở bảng gõ tắt", ""),
];
pub type Keys = Hotkeys<5>;

pub struct Config {
    pub keys: Keys,
    pub opt: Options,
    /// Ứng dụng có gợi ý tự điền: hủy gợi ý trước khi xóa.
    pub suggest: Vec<String>,
    /// Ứng dụng không gõ tiếng Việt.
    pub exclude: Vec<String>,
    dir: PathBuf,
}

const SUGGEST: &str = "excel.exe chrome.exe msedge.exe brave.exe firefox.exe opera.exe vivaldi.exe coccoc.exe";
const MACROS: &str = "; Mỗi dòng: viết tắt=nội dung\r\nvn=Việt Nam\r\nko=không\r\ndc=được\r\n";

fn dir() -> PathBuf {
    let here = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default();
    // Bộ cài đặt tạo tệp "installed" để cấu hình nằm theo từng người dùng.
    if here.join("installed").exists() {
        if let Some(a) = std::env::var_os("APPDATA") { return PathBuf::from(a).join("BoGoTV"); }
    }
    here
}

impl Config {
    pub fn load() -> Self {
        let dir = dir();
        let text = fs::read_to_string(dir.join("bogo.ini")).unwrap_or_default();
        let get = |k: &str| text.lines().filter_map(|l| l.split_once('='))
            .find(|(a, _)| a.trim() == k).map(|(_, v)| v.trim().to_string());
        let on = |k: &str, d: bool| get(k).map_or(d, |v| v == "1");
        let list = |k: &str, d: &str| get(k).unwrap_or(d.into()).to_lowercase()
            .split_whitespace().map(String::from).collect();
        let mut keys = Keys::default();
        for (i, a) in ACTIONS.iter().enumerate() {
            // Phím trùng trong tệp sửa tay: chức năng đứng trước được giữ.
            let _ = keys.set(i, Hotkey::parse(&get(a.0).unwrap_or(a.2.into())));
        }
        Config {
            keys,
            opt: Options {
                method: if get("kieu_go").as_deref() == Some("vni") { Method::Vni } else { Method::Telex },
                modern_tone: on("dau_kieu_moi", false), restore_invalid: on("khoi_phuc_tu_sai", true),
                macros: on("go_tat", true), quick_consonants: on("go_tat_phu_am", false),
                vietnamese: on("tieng_viet", true),
            },
            suggest: list("ung_dung_goi_y", SUGGEST),
            exclude: list("ung_dung_loai_tru", ""),
            dir,
        }
    }

    pub fn save(&self, o: &Options) {
        let b = |v: bool| if v { 1 } else { 0 };
        let _ = fs::create_dir_all(&self.dir);
        let mut text = format!(
            "kieu_go={}\r\ntieng_viet={}\r\ndau_kieu_moi={}\r\nkhoi_phuc_tu_sai={}\r\ngo_tat={}\r\ngo_tat_phu_am={}\r\nung_dung_goi_y={}\r\nung_dung_loai_tru={}\r\n",
            if o.method == Method::Vni { "vni" } else { "telex" }, b(o.vietnamese), b(o.modern_tone),
            b(o.restore_invalid), b(o.macros), b(o.quick_consonants), self.suggest.join(" "), self.exclude.join(" "));
        for (i, a) in ACTIONS.iter().enumerate() {
            text += &format!("{}={}\r\n", a.0, self.keys.get(i).map(|h| h.to_string()).unwrap_or_default());
        }
        let _ = fs::write(self.dir.join("bogo.ini"), text);
    }

    pub fn macro_path(&self) -> PathBuf { self.dir.join("gotat.txt") }

    pub fn macros(&self) -> String {
        let p = self.macro_path();
        if !p.exists() { let _ = fs::create_dir_all(&self.dir); let _ = fs::write(&p, MACROS); }
        fs::read_to_string(p).unwrap_or_default()
    }
}
