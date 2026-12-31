//! Kiểu gõ: mỗi phím ứng với một tác dụng. Kiểu gõ riêng dùng cùng cấu trúc.
use alloc::{format, string::String, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Func {
    /// 0: xóa dấu thanh; 1 đến 5: sắc, huyền, hỏi, ngã, nặng.
    Tone(u8),
    CircA, CircE, CircO, Circ, Horn, Breve, HornBreve,
    /// Như `HornBreve`, và đứng riêng thành "ư".
    W,
    Stroke,
    /// Gõ thẳng ra chữ này.
    Ins(char),
    /// Phím sau được giữ nguyên.
    Escape,
}

/// (khóa trong tệp cấu hình, tên, tác dụng), theo thứ tự hiện trong bảng điều khiển.
pub const FUNCS: [(&str, &str, Func); 22] = [
    ("sac", "Dấu sắc", Func::Tone(1)), ("huyen", "Dấu huyền", Func::Tone(2)), ("hoi", "Dấu hỏi", Func::Tone(3)),
    ("nga", "Dấu ngã", Func::Tone(4)), ("nang", "Dấu nặng", Func::Tone(5)), ("xoa_dau", "Xóa dấu thanh", Func::Tone(0)),
    ("mu_a", "a thành â", Func::CircA), ("mu_e", "e thành ê", Func::CircE), ("mu_o", "o thành ô", Func::CircO),
    ("mu", "Mũ cho â ê ô", Func::Circ), ("moc", "Móc cho ơ ư", Func::Horn), ("trang", "Trăng cho ă", Func::Breve),
    ("moc_trang", "Móc và trăng", Func::HornBreve), ("w", "Móc, trăng, riêng thành ư", Func::W), ("gach", "d thành đ", Func::Stroke),
    ("chu_aw", "Gõ thẳng ă", Func::Ins('ă')), ("chu_aa", "Gõ thẳng â", Func::Ins('â')), ("chu_ee", "Gõ thẳng ê", Func::Ins('ê')),
    ("chu_oo", "Gõ thẳng ô", Func::Ins('ô')), ("chu_ow", "Gõ thẳng ơ", Func::Ins('ơ')), ("chu_uw", "Gõ thẳng ư", Func::Ins('ư')),
    ("chu_dd", "Gõ thẳng đ", Func::Ins('đ')),
];

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Keymap(pub Vec<(char, Func)>);

const TELEX: &str = "s=sac f=huyen r=hoi x=nga j=nang z=xoa_dau a=mu_a e=mu_e o=mu_o d=gach";
const VNI: &str = "1=sac 2=huyen 3=hoi 4=nga 5=nang 0=xoa_dau 6=mu 7=moc 8=trang 9=gach";
const VIQR: &str = "'=sac `=huyen ?=hoi ~=nga .=nang -=xoa_dau ^=mu +=moc *=moc (=trang d=gach";
const TCVN: &str = "1=chu_aw 2=chu_aa 3=chu_ee 4=chu_oo 5=huyen 6=hoi 7=nga 8=sac 9=nang 0=chu_dd [=chu_uw ]=chu_ow";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method { Telex, SimpleTelex, Vni, Viqr, TelexVni, All, Tcvn, Custom }
impl Method {
    /// (kiểu gõ, khóa cấu hình, tên hiển thị)
    pub const LIST: [(Method, &'static str, &'static str); 8] = [
        (Method::Telex, "telex", "Telex"), (Method::SimpleTelex, "telex_don_gian", "Telex đơn giản"), (Method::Vni, "vni", "VNI"),
        (Method::Viqr, "viqr", "VIQR"), (Method::TelexVni, "telex_vni", "Telex + VNI"), (Method::All, "tat_ca", "Telex + VNI + VIQR"),
        (Method::Tcvn, "tcvn", "Microsoft / TCVN 6064"), (Method::Custom, "rieng", "Tự định nghĩa"),
    ];
    pub fn keymap(self) -> Keymap {
        let mut k = Keymap::parse(&match self {
            Method::Telex => format!("{TELEX} w=w"),
            Method::SimpleTelex => format!("{TELEX} w=moc_trang"),
            Method::Vni => VNI.into(),
            Method::Viqr => VIQR.into(),
            Method::TelexVni => format!("{TELEX} w=w {VNI}"),
            Method::All => format!("{TELEX} w=w {VNI} {VIQR}"),
            Method::Tcvn => TCVN.into(),
            Method::Custom => String::new(),
        });
        if matches!(self, Method::Viqr | Method::All) { k.0.push(('\\', Func::Escape)); }
        k
    }
}

impl Keymap {
    /// "s=sac f=huyen": phím và khóa tác dụng, cách nhau bằng dấu cách.
    pub fn parse(t: &str) -> Self {
        let mut v: Vec<(char, Func)> = Vec::new();
        for p in t.split_whitespace() {
            let Some(c) = p.chars().next() else { continue };
            let Some(name) = p[c.len_utf8()..].strip_prefix('=') else { continue };
            let Some(f) = FUNCS.iter().find(|f| f.0 == name) else { continue };
            // Mỗi phím chỉ có một tác dụng: dòng đầu tiên được giữ.
            let c = c.to_ascii_lowercase();
            if !v.iter().any(|x| x.0 == c) { v.push((c, f.2)); }
        }
        Keymap(v)
    }
    pub fn get(&self, c: char) -> Option<Func> { self.0.iter().find(|x| x.0 == c).map(|x| x.1) }
    /// Các phím đang gán cho một tác dụng.
    pub fn keys(&self, f: Func) -> String { self.0.iter().filter(|x| x.1 == f).map(|x| x.0).collect() }
    pub fn text(&self) -> String {
        let mut s = String::new();
        for (c, f) in &self.0 {
            if let Some(x) = FUNCS.iter().find(|x| x.2 == *f) { s += &format!("{c}={} ", x.0); }
        }
        s.trim_end().into()
    }
}
