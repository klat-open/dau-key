//! Syllable tables. Written from the rules of Vietnamese spelling.

/// Diacritic on a letter (tone is stored separately, per syllable).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark { None, Circ, Breve, Horn, Stroke }

pub const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Chỉ dùng khi bật tùy chọn chấp nhận phụ âm lạ.
pub const LOOSE_INITIALS: &[&str] = &["f", "j", "w", "z", "dz", "bl", "br", "dr", "gr", "kr", "pl", "pr"];

pub const FINALS: &[&str] = &["c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// (nucleus, may take a final consonant, must take a final consonant)
pub const NUCLEI: &[(&str, bool, bool)] = &[
    ("a", true, false), ("ă", true, false), ("â", true, false), ("e", true, false),
    ("ê", true, false), ("i", true, false), ("o", true, false), ("ô", true, false),
    ("ơ", true, false), ("u", true, false), ("ư", true, false), ("y", true, false),
    ("ai", false, false), ("ao", false, false), ("au", false, false), ("ay", false, false),
    ("âu", false, false), ("ây", false, false), ("eo", false, false), ("êu", false, false),
    ("ia", false, false), ("iê", true, true), ("iu", false, false), ("oa", true, false),
    ("oă", true, true), ("oe", true, false), ("oi", false, false), ("oo", true, false),
    ("ôi", false, false), ("ơi", false, false), ("ua", false, false), ("uâ", true, true),
    ("uê", true, false), ("ui", false, false), ("uô", true, true), ("uơ", true, false),
    ("uy", true, false), ("ưa", false, false), ("ưi", false, false), ("ươ", true, true),
    ("ưu", false, false), ("yê", true, true),
    ("iêu", false, false), ("oai", false, false), ("oao", false, false), ("oay", false, false),
    ("oeo", false, false), ("uây", false, false), ("uôi", false, false), ("uya", false, false),
    ("uyê", true, true), ("uyu", false, false), ("ươi", false, false), ("ươu", false, false),
    ("yêu", false, false),
];

pub fn split_mark(c: char) -> (char, Mark) {
    match c {
        'ă' => ('a', Mark::Breve), 'â' => ('a', Mark::Circ), 'ê' => ('e', Mark::Circ),
        'ô' => ('o', Mark::Circ), 'ơ' => ('o', Mark::Horn), 'ư' => ('u', Mark::Horn),
        'đ' => ('d', Mark::Stroke), c => (c, Mark::None),
    }
}

pub fn is_vowel(c: char) -> bool { matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') }

/// Rows: vowel with no tone, then sắc, huyền, hỏi, ngã, nặng.
const TONED: &[&str] = &[
    "aáàảãạ", "ăắằẳẵặ", "âấầẩẫậ", "eéèẻẽẹ", "êếềểễệ", "iíìỉĩị",
    "oóòỏõọ", "ôốồổỗộ", "ơớờởỡợ", "uúùủũụ", "ưứừửữự", "yýỳỷỹỵ",
];

pub fn compose(base: char, mark: Mark, tone: u8, upper: bool) -> char {
    let c = match (base, mark) {
        ('a', Mark::Breve) => 'ă', ('a', Mark::Circ) => 'â', ('e', Mark::Circ) => 'ê',
        ('o', Mark::Circ) => 'ô', ('o', Mark::Horn) => 'ơ', ('u', Mark::Horn) => 'ư',
        ('d', Mark::Stroke) => 'đ', (c, _) => c,
    };
    let mut out = c;
    if tone > 0 {
        for row in TONED {
            if row.starts_with(c) { out = row.chars().nth(tone as usize).unwrap_or(c); break; }
        }
    }
    if upper { out.to_uppercase().next().unwrap_or(out) } else { out }
}

/// Tách một ký tự thành (chữ gốc, dấu phụ, dấu thanh, chữ hoa).
pub fn decompose(c: char) -> (char, Mark, u8, bool) {
    let low = c.to_lowercase().next().unwrap_or(c);
    for row in TONED {
        if let Some(t) = row.chars().position(|x| x == low) {
            let (b, m) = split_mark(row.chars().next().unwrap_or(low));
            return (b, m, t as u8, low != c);
        }
    }
    let (b, m) = split_mark(low);
    (b, m, 0, low != c)
}
