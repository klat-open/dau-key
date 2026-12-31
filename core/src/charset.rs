//! Bảng mã tiếng Việt: xuất chữ khi gõ và chuyển mã văn bản có sẵn.
use crate::tables::{compose, decompose, is_vowel, Mark};
use alloc::{format, string::{String, ToString}, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Charset { Unicode, Compound, Tcvn3, Vni, Viqr, Viscii, Vps, VietwareX, Utf8Raw, NcrDec, NcrHex, CStr }
impl Charset {
    /// (bảng mã, khóa cấu hình, tên hiển thị)
    pub const ALL: [(Charset, &'static str, &'static str); 12] = [
        (Charset::Unicode, "unicode", "Unicode"), (Charset::Compound, "to_hop", "Unicode tổ hợp (CP 1258)"),
        (Charset::Tcvn3, "tcvn3", "TCVN3 (ABC)"), (Charset::Vni, "vni", "VNI Windows"),
        (Charset::Viqr, "viqr", "VIQR"), (Charset::Viscii, "viscii", "VISCII"),
        (Charset::Utf8Raw, "utf8", "UTF-8 Literal"), (Charset::NcrDec, "ncr", "NCR thập phân (&#7879;)"),
        (Charset::NcrHex, "ncr_hex", "NCR thập lục phân (&#x1EC7;)"), (Charset::CStr, "c", "Chuỗi C (\\x1EC7)"),
        (Charset::Vps, "vps", "VPS Windows"), (Charset::VietwareX, "vietware_x", "Vietware X"),
    ];
    /// Mỗi ký tự là một byte của phông chữ cũ.
    pub fn is_bytes(self) -> bool { matches!(self, Charset::Tcvn3 | Charset::Vni | Charset::Viscii | Charset::Vps | Charset::VietwareX | Charset::Utf8Raw) }
}

/// 73 chữ thường có dấu và nguyên âm, cùng thứ tự với các bảng dưới.
const LOWER: &str = "aáàảãạăắằẳẵặâấầẩẫậeéèẻẽẹêếềểễệiíìỉĩịoóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵđ";
const TCVN3: [u8; 73] = [0x61, 0xB8, 0xB5, 0xB6, 0xB7, 0xB9, 0xA8, 0xBE, 0xBB, 0xBC, 0xBD, 0xC6, 0xA9, 0xCA, 0xC7, 0xC8, 0xC9, 0xCB, 0x65, 0xD0, 0xCC, 0xCE, 0xCF, 0xD1, 0xAA, 0xD5, 0xD2, 0xD3, 0xD4, 0xD6, 0x69, 0xDD, 0xD7, 0xD8, 0xDC, 0xDE, 0x6F, 0xE3, 0xDF, 0xE1, 0xE2, 0xE4, 0xAB, 0xE8, 0xE5, 0xE6, 0xE7, 0xE9, 0xAC, 0xED, 0xEA, 0xEB, 0xEC, 0xEE, 0x75, 0xF3, 0xEF, 0xF1, 0xF2, 0xF4, 0xAD, 0xF8, 0xF5, 0xF6, 0xF7, 0xF9, 0x79, 0xFD, 0xFA, 0xFB, 0xFC, 0xFE, 0xAE];
/// Ă Â Ê Ô Ơ Ư Đ. Chữ hoa có dấu thanh dùng chung mã với chữ thường, phông "H" sẽ hiện thành chữ hoa.
const TCVN3_CAPS: [(char, u8); 7] = [('Ă', 0xA1), ('Â', 0xA2), ('Ê', 0xA3), ('Ô', 0xA4), ('Ơ', 0xA5), ('Ư', 0xA6), ('Đ', 0xA7)];
const VISCII: [u8; 73] = [0x61, 0xE1, 0xE0, 0xE4, 0xE3, 0xD5, 0xE5, 0xA1, 0xA2, 0xC6, 0xC7, 0xA3, 0xE2, 0xA4, 0xA5, 0xA6, 0xE7, 0xA7, 0x65, 0xE9, 0xE8, 0xEB, 0xA8, 0xA9, 0xEA, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0x69, 0xED, 0xEC, 0xEF, 0xEE, 0xB8, 0x6F, 0xF3, 0xF2, 0xF6, 0xF5, 0xF7, 0xF4, 0xAF, 0xB0, 0xB1, 0xB2, 0xB5, 0xBD, 0xBE, 0xB6, 0xB7, 0xDE, 0xFE, 0x75, 0xFA, 0xF9, 0xFC, 0xFB, 0xF8, 0xDF, 0xD1, 0xD7, 0xD8, 0xE6, 0xF1, 0x79, 0xFD, 0xCF, 0xD6, 0xDB, 0xDC, 0xF0];
const VISCII_CAPS: [u8; 73] = [0x41, 0xC1, 0xC0, 0xC4, 0xC3, 0x80, 0xC5, 0x81, 0x82, 0x02, 0x05, 0x83, 0xC2, 0x84, 0x85, 0x86, 0x06, 0x87, 0x45, 0xC9, 0xC8, 0xCB, 0x88, 0x89, 0xCA, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x49, 0xCD, 0xCC, 0x9B, 0xCE, 0x98, 0x4F, 0xD3, 0xD2, 0x99, 0xA0, 0x9A, 0xD4, 0x8F, 0x90, 0x91, 0x92, 0x93, 0xB4, 0x95, 0x96, 0x97, 0xB3, 0x94, 0x55, 0xDA, 0xD9, 0x9C, 0x9D, 0x9E, 0xBF, 0xBA, 0xBB, 0xBC, 0xFF, 0xB9, 0x59, 0xDD, 0x9F, 0x14, 0x19, 0x1E, 0xD0];
const VNI: [&str; 73] = [
    "a","aù","aø","aû","aõ","aï", "aê","aé","aè","aú","aü","aë", "aâ","aá","aà","aå","aã","aä",
    "e","eù","eø","eû","eõ","eï", "eâ","eá","eà","eå","eã","eä", "i","í","ì","æ","ó","ò",
    "o","où","oø","oû","oõ","oï", "oâ","oá","oà","oå","oã","oä", "ô","ôù","ôø","ôû","ôõ","ôï",
    "u","uù","uø","uû","uõ","uï", "ö","öù","öø","öû","öõ","öï", "y","yù","yø","yû","yõ","î", "ñ",
];
const VPS: [u8; 73] = [0x61, 0xE1, 0xE0, 0xE4, 0xE3, 0xE5, 0xE6, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xE2, 0xC3, 0xC0, 0xC4, 0xC5, 0xC6, 0x65, 0xE9, 0xE8, 0xC8, 0xEB, 0xCB, 0xEA, 0x89, 0x8A, 0x8B, 0xCD, 0x8C, 0x69, 0xED, 0xEC, 0xCC, 0xEF, 0xCE, 0x6F, 0xF3, 0xF2, 0xD5, 0xF5, 0x86, 0xF4, 0xD3, 0xD2, 0xB0, 0x87, 0xB6, 0xD6, 0xA7, 0xA9, 0xAA, 0xAB, 0xAE, 0x75, 0xFA, 0xF9, 0xFB, 0xDB, 0xF8, 0xDC, 0xD9, 0xD8, 0xBA, 0xBB, 0xBF, 0x79, 0x9A, 0xFF, 0x9B, 0xCF, 0x9C, 0xC7];
const VPS_CAPS: [u8; 73] = [0x41, 0xC1, 0x80, 0x81, 0x82, 0x02, 0x88, 0x8D, 0x8E, 0x8F, 0xF0, 0x04, 0xC2, 0x83, 0x84, 0x85, 0x1C, 0x03, 0x45, 0xC9, 0xD7, 0xDE, 0xFE, 0x05, 0xCA, 0x90, 0x93, 0x94, 0x95, 0x06, 0x49, 0xB4, 0xB5, 0xB7, 0xB8, 0x10, 0x4F, 0xB9, 0xBC, 0xBD, 0xBE, 0x11, 0xD4, 0x96, 0x97, 0x98, 0x99, 0x12, 0xF7, 0x9D, 0x9E, 0x9F, 0xA6, 0x13, 0x55, 0xDA, 0xA8, 0xD1, 0xAC, 0x14, 0xD0, 0xAD, 0xAF, 0xB1, 0x1D, 0x15, 0x59, 0xDD, 0xB2, 0xFD, 0xB3, 0x19, 0xF1];
const VIETWARE_X: [&str; 73] = ["a", "aï", "aì", "aí", "aî", "aû", "à", "àõ", "àò", "àó", "àô", "àû", "á", "áú", "áö", "áø", "áù", "áû", "e", "eï", "eì", "eí", "eî", "eû", "ã", "ãú", "ãö", "ãø", "ãù", "ãû", "i", "ê", "ç", "è", "é", "ë", "o", "oï", "oì", "oí", "oî", "oü", "ä", "äú", "äö", "äø", "äù", "äü", "å", "åï", "åì", "åí", "åî", "åü", "u", "uï", "uì", "uí", "uî", "uû", "æ", "æï", "æì", "æí", "æî", "æû", "y", "yï", "yì", "yí", "yî", "yñ", "â"];
/// Dấu thanh rời theo thứ tự sắc, huyền, hỏi, ngã, nặng.
const TONES: [char; 5] = ['\u{301}', '\u{300}', '\u{309}', '\u{303}', '\u{323}'];
const VIQR_TONES: [char; 5] = ['\'', '`', '?', '~', '.'];
/// Mã 0x80 đến 0x9F của Windows-1252. 0: không gán.
const CP1252: [u16; 32] = [0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017D, 0,
    0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178];

/// Byte trong phông chữ cũ ứng với ký tự này khi văn bản được giữ dạng Unicode.
pub fn byte_char(b: u8) -> char {
    match b { 0x80..=0x9F if CP1252[b as usize - 0x80] != 0 => char::from_u32(CP1252[b as usize - 0x80] as u32).unwrap_or(' '), _ => b as char }
}
pub fn char_byte(c: char) -> Option<u8> {
    if (c as u32) < 0x100 { return Some(c as u8); }
    CP1252.iter().position(|&x| x as u32 == c as u32).map(|i| i as u8 + 0x80)
}
fn index(c: char) -> Option<usize> { LOWER.chars().position(|x| x == c) }
fn lower(c: char) -> char { c.to_lowercase().next().unwrap_or(c) }
fn upper(c: char) -> char { c.to_uppercase().next().unwrap_or(c) }

pub fn encode(text: &str, cs: Charset) -> String {
    if cs == Charset::Unicode { return text.into(); }
    let mut out = String::with_capacity(text.len());
    let mut after_vowel = false;
    for c in text.chars() {
        if c.is_ascii() {
            // "\\" phân biệt dấu câu với dấu thanh VIQR.
            if cs == Charset::Viqr && (c == '\\' || after_vowel && "'`?~.^(+".contains(c)) { out.push('\\'); }
            after_vowel = is_vowel(c.to_ascii_lowercase());
            out.push(c);
            continue;
        }
        after_vowel = false;
        let low = lower(c);
        let caps = low != c;
        let i = index(low);
        match cs {
            Charset::Unicode => out.push(c),
            Charset::Compound => {
                let (base, mark, tone, up) = decompose(c);
                if tone == 0 { out.push(c) } else { out.push(compose(base, mark, 0, up)); out.push(TONES[tone as usize - 1]); }
            }
            Charset::Tcvn3 => match (caps.then(|| TCVN3_CAPS.iter().find(|x| x.0 == c)).flatten(), i) {
                (Some(x), _) => out.push(x.1 as char),
                (_, Some(i)) => out.push(byte_char(TCVN3[i])),
                _ => out.push(c),
            },
            Charset::Vni | Charset::VietwareX => match i {
                Some(i) => out.extend((if cs == Charset::Vni { &VNI } else { &VIETWARE_X })[i].chars().map(|x| if caps { upper(x) } else { x })),
                None => out.push(c),
            },
            Charset::Viscii | Charset::Vps => match i {
                Some(i) => out.push(byte_char(match (cs, caps) { (Charset::Vps, true) => VPS_CAPS, (Charset::Vps, _) => VPS, (_, true) => VISCII_CAPS, _ => VISCII }[i])),
                None => out.push(c),
            },
            Charset::Viqr => {
                let (base, mark, tone, up) = decompose(c);
                let b = if up { upper(base) } else { base };
                out.push(b);
                match mark { Mark::Circ => out.push('^'), Mark::Breve => out.push('('), Mark::Horn => out.push('+'),
                    Mark::Stroke => out.push(b), Mark::None => {} }
                if tone > 0 { out.push(VIQR_TONES[tone as usize - 1]); }
            }
            Charset::Utf8Raw => { let mut b = [0; 4]; out.extend(c.encode_utf8(&mut b).bytes().map(byte_char)); }
            Charset::NcrDec => out += &format!("&#{};", c as u32),
            Charset::NcrHex => out += &format!("&#x{:X};", c as u32),
            Charset::CStr => out += &format!("\\x{:X}", c as u32),
        }
    }
    out
}

pub fn decode(text: &str, cs: Charset) -> String {
    let s: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let next = s.get(i + 1).copied().unwrap_or('\0');
        let (mut put, mut used) = (c, 1);
        match cs {
            Charset::Unicode => {}
            Charset::Compound => {
                let (base, mut mark, mut tone, up) = decompose(c);
                while let Some(&d) = s.get(i + used) {
                    if let Some(t) = TONES.iter().position(|&t| t == d) { tone = t as u8 + 1; }
                    else { mark = match d { '\u{302}' => Mark::Circ, '\u{306}' => Mark::Breve, '\u{31B}' => Mark::Horn, _ => break }; }
                    used += 1;
                }
                if used > 1 {
                    let r = compose(base, mark, tone, up);
                    // Chữ không thuộc tiếng Việt: giữ nguyên các dấu rời.
                    if is_vowel(base) { put = r } else { used = 1; }
                }
            }
            Charset::Tcvn3 => if let (false, Some(b)) = (c.is_ascii(), char_byte(c)) {
                if let Some(x) = TCVN3_CAPS.iter().find(|x| x.1 == b) { put = x.0; }
                else if let Some(x) = TCVN3.iter().position(|&x| x == b) { put = nth(x); }
            },
            Charset::Viscii | Charset::Vps => if let (true, Some(b)) = (!c.is_ascii() || (c as u32) < 32 && !matches!(c, '\t' | '\r' | '\n'), char_byte(c)) {
                let (small, caps) = if cs == Charset::Vps { (&VPS, &VPS_CAPS) } else { (&VISCII, &VISCII_CAPS) };
                if let Some(x) = small.iter().position(|&x| x == b) { put = nth(x); }
                else if let Some(x) = caps.iter().position(|&x| x == b) { put = upper(nth(x)); }
            },
            Charset::Vni | Charset::VietwareX => {
                let map = if cs == Charset::Vni { &VNI } else { &VIETWARE_X };
                let (a, b) = (lower(c), lower(next));
                let two = map.iter().position(|v| { let mut v = v.chars(); v.next() == Some(a) && v.next() == Some(b) });
                let one = || map.iter().position(|v| { let mut v = v.chars(); v.next() == Some(a) && v.next().is_none() });
                if let Some(x) = two.inspect(|_| used = 2).or_else(one) { put = if a != c { upper(nth(x)) } else { nth(x) }; }
            }
            Charset::Viqr => {
                if c == '\\' && next != '\0' { put = next; used = 2; }
                else if lower(c) == 'd' && lower(next) == 'd' { put = if c == 'D' { 'Đ' } else { 'đ' }; used = 2; }
                else if is_vowel(c.to_ascii_lowercase()) {
                    let low = c.to_ascii_lowercase();
                    let mark = match (low, next) { ('a' | 'e' | 'o', '^') => Mark::Circ, ('a', '(') => Mark::Breve,
                        ('o' | 'u', '+' | '*') => Mark::Horn, _ => Mark::None };
                    if mark != Mark::None { used = 2; }
                    let mut tone = 0;
                    if let Some(t) = s.get(i + used).and_then(|d| VIQR_TONES.iter().position(|t| t == d)) { tone = t as u8 + 1; used += 1; }
                    put = compose(low, mark, tone, low != c);
                }
            }
            Charset::Utf8Raw => if let Some(b) = char_byte(c).filter(|b| *b >= 0xC2) {
                let n = if b >= 0xF0 { 4 } else if b >= 0xE0 { 3 } else { 2 };
                let bytes: Vec<u8> = s[i..s.len().min(i + n)].iter().filter_map(|&c| char_byte(c)).collect();
                if let Some(x) = core::str::from_utf8(&bytes).ok().filter(|_| bytes.len() == n).and_then(|t| t.chars().next()) { put = x; used = n; }
            },
            Charset::NcrDec | Charset::NcrHex => if c == '&' && next == '#' {
                let hex = matches!(s.get(i + 2), Some('x' | 'X'));
                let from = i + if hex { 3 } else { 2 };
                if let Some(n) = s[from..].iter().take(8).position(|&c| c == ';') {
                    let t: String = s[from..from + n].iter().collect();
                    if let Some(x) = u32::from_str_radix(&t, if hex { 16 } else { 10 }).ok().and_then(char::from_u32) { put = x; used = from + n + 1 - i; }
                }
            },
            Charset::CStr => if c == '\\' && next == 'x' {
                let t: String = s[i + 2..].iter().take(4).take_while(|c| c.is_ascii_hexdigit()).collect();
                if let Some(x) = u32::from_str_radix(&t, 16).ok().and_then(char::from_u32) { put = x; used = 2 + t.len(); }
            },
        }
        out.push(put);
        i += used;
    }
    out
}
fn nth(i: usize) -> char { LOWER.chars().nth(i).unwrap_or(' ') }

/// Đoán bảng mã nguồn: bảng cho nhiều âm tiết tiếng Việt có dấu hợp lệ nhất.
pub fn detect(text: &str) -> Charset {
    let head: String = text.chars().take(4000).collect();
    let mut best = (Charset::Unicode, score(&head));
    for (cs, ..) in Charset::ALL {
        let s = score(&decode(&head, cs));
        if s > best.1 { best = (cs, s); }
    }
    best.0
}
fn score(t: &str) -> i32 {
    t.split(|c: char| !c.is_alphanumeric() && c.is_ascii()).filter(|w| !w.is_ascii())
        .map(|w| if crate::is_syllable(w) { 1 } else { -1 }).sum()
}

/// Các phép đổi chữ, dùng sau khi đã giải mã về Unicode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case { Keep, Upper, Lower, Title, Sentence }
pub fn recase(t: &str, k: Case) -> String {
    let mut start = true;
    match k {
        Case::Keep => t.into(), Case::Upper => t.to_uppercase(), Case::Lower => t.to_lowercase(),
        Case::Title => t.chars().map(|c| { let r = if start { upper(c) } else { lower(c) }; start = !c.is_alphanumeric(); r }).collect(),
        Case::Sentence => t.chars().map(|c| {
            let r = if start { upper(c) } else { lower(c) };
            if c.is_alphanumeric() { start = false; } else if matches!(c, '.' | '!' | '?' | '\n') { start = true; }
            r
        }).collect(),
    }
}
pub fn strip_marks(t: &str) -> String {
    t.chars().map(|c| { let (b, _, _, up) = decompose(c); if up { upper(b) } else { b } }).collect()
}
/// Chuyển mã trọn vẹn: giải mã, đổi kiểu chữ, bỏ dấu, mã hóa lại.
pub fn convert(t: &str, from: Option<Charset>, to: Charset, case: Case, strip: bool) -> String {
    let u = recase(&decode(t, from.unwrap_or_else(|| detect(t))), case);
    encode(&if strip { strip_marks(&u) } else { u.to_string() }, to)
}
