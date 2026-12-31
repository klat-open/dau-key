//! Chuyển mã văn bản RTF, giữ nguyên định dạng.
use crate::charset::{byte_char, char_byte, convert, decode, detect, recase, Case, Charset};
use alloc::{format, string::{String, ToString}, vec, vec::Vec};

enum Tok<'a> { Open, Close, Word(&'a str, &'a str, i32), Char(char), Skip }

/// Đọc một phần tử tại `i`, trả về nó và vị trí kế tiếp.
fn next(s: &str, i: usize) -> (Tok<'_>, usize) {
    let b = s.as_bytes();
    match b[i] {
        b'{' => (Tok::Open, i + 1),
        b'}' => (Tok::Close, i + 1),
        b'\r' | b'\n' => (Tok::Skip, i + 1),
        b'\\' if i + 1 < b.len() => match b[i + 1] {
            b'\'' => match s.get(i + 2..i + 4).and_then(|h| u8::from_str_radix(h, 16).ok()) { Some(x) => (Tok::Char(byte_char(x)), i + 4), None => (Tok::Skip, i + 2) },
            c @ (b'\\' | b'{' | b'}') => (Tok::Char(c as char), i + 2),
            c if c.is_ascii_alphabetic() => {
                let a = i + 1;
                let e = a + b[a..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
                let mut n = e + (b.get(e) == Some(&b'-')) as usize;
                n += b[n..].iter().take_while(|c| c.is_ascii_digit()).count();
                let val = s[e..n].parse().unwrap_or(0);
                let end = if b.get(n) == Some(&b' ') { n + 1 } else { n };
                (Tok::Word(&s[i..end], &s[a..e], val), end)
            }
            c if c < 0x80 => (Tok::Word(&s[i..i + 2], "", 0), i + 2),
            _ => (Tok::Skip, i + 1),
        },
        _ => { let c = s[i..].chars().next().unwrap_or(' '); (Tok::Char(c), i + c.len_utf8()) }
    }
}

#[derive(Clone, Copy)]
struct Group { skip: bool, fonts: bool, font: i32, uc: i32 }
/// Phông chữ cũ: "H" cuối tên phông TCVN3 nghĩa là chữ hoa.
fn legacy(name: &str) -> bool { name.starts_with(".Vn") || name.starts_with("VNI") || name.starts_with("VPS") || name.starts_with("VN ") || name.starts_with("Vietware") }
fn capital(name: &str) -> bool { name.starts_with(".Vn") && name.ends_with('H') }

/// None: không phải RTF.
pub fn convert_rtf(src: &str, from: Option<Charset>, to: Charset, case: Case, strip: bool) -> Option<String> {
    if !src.trim_start().starts_with("{\\rtf") { return None; }
    let src = src.trim_end_matches('\0');
    let mut fonts: Vec<(i32, String)> = Vec::new();
    let mut all = String::new();
    // Lượt đầu gom chữ và tên phông để nhận biết bảng mã, lượt sau ghi kết quả.
    walk(src, &mut |font, t, is_font| {
        if is_font { fonts.push((font, t.trim_end_matches(';').to_string())); } else { all += t; all.push(' '); }
        String::new()
    });
    let any_legacy = fonts.iter().any(|f| legacy(&f.1));
    let from = from.unwrap_or_else(|| detect(&all));
    let out = walk(src, &mut |font, t, is_font| {
        let name = fonts.iter().find(|f| f.0 == font).map_or("", |f| f.1.as_str());
        if is_font {
            if to != Charset::Unicode || !legacy(name) { return t.into(); }
            let low = name.to_lowercase();
            return format!("{};", if low.contains("time") { "Times New Roman" } else if low.contains("cour") { "Courier New" } else { "Arial" });
        }
        // Tài liệu trộn phông: chỉ đổi phần viết bằng phông cũ.
        if any_legacy && !matches!(from, Charset::Unicode | Charset::Compound | Charset::Viqr) && !legacy(name) { return escape(t); }
        let up = from == Charset::Tcvn3 && capital(name);
        let t = if up { recase(&decode(t, from), Case::Upper) } else { t.into() };
        escape(&convert(&t, Some(if up { Charset::Unicode } else { from }), to, case, strip))
    });
    Some(out)
}
fn escape(t: &str) -> String {
    let mut o = String::new();
    for c in t.chars() {
        match c {
            '\\' | '{' | '}' => { o.push('\\'); o.push(c); }
            c if c.is_ascii() => o.push(c),
            c if (c as u32) < 0x100 || (c as u32) >= 0x2000 && char_byte(c).is_some() => o += &format!("\\'{:02x}", char_byte(c).unwrap_or(b'?')),
            c => { let mut b = [0; 2]; for u in c.encode_utf16(&mut b) { o += &format!("\\uc1\\u{}?", *u as i16); } }
        }
    }
    o
}

/// Duyệt văn bản; mỗi đoạn chữ liền nhau được thay bằng kết quả của `f(phông, chữ, là tên phông)`.
fn walk(s: &str, f: &mut dyn FnMut(i32, &str, bool) -> String) -> String {
    let mut out = String::with_capacity(s.len());
    let mut st = vec![Group { skip: false, fonts: false, font: 0, uc: 1 }];
    let mut run = String::new();
    let (mut i, mut drop, mut high) = (0, 0, 0u16);
    let mut default_font = 0;
    while i < s.len() {
        let (tok, end) = next(s, i);
        let g = *st.last().unwrap_or(&Group { skip: false, fonts: false, font: 0, uc: 1 });
        let mut flush = |run: &mut String, out: &mut String| if !run.is_empty() { *out += &f(g.font, run, g.fonts); run.clear(); };
        match tok {
            Tok::Char(_) if drop > 0 => { drop -= 1; if g.skip { out += &s[i..end]; } }
            Tok::Char(_) if g.skip => out += &s[i..end],
            Tok::Char(c) => run.push(c),
            Tok::Skip if g.skip => out += &s[i..end],
            Tok::Skip => {}
            Tok::Word(_, "u", n) if !g.skip => {
                let u = n as u16;
                if (0xD800..0xDC00).contains(&u) { high = u; }
                else {
                    let pair = [high, u];
                    let v = if high != 0 { &pair[..] } else { &pair[1..] };
                    run.extend(char::decode_utf16(v.iter().copied()).map(|r| r.unwrap_or('?')));
                    high = 0;
                }
                drop = g.uc;
            }
            Tok::Word(raw, name, n) => {
                flush(&mut run, &mut out);
                if let Some(t) = st.last_mut() {
                    match name {
                        "fonttbl" => t.fonts = true,
                        "f" => { t.font = n; if st.len() <= 2 { default_font = n; } }
                        "deff" => { t.font = n; default_font = n; }
                        "plain" => t.font = default_font,
                        "uc" => t.uc = n,
                        "colortbl" | "stylesheet" | "info" | "pict" | "object" | "generator" | "listtable" | "datastore" | "themedata" => t.skip = true,
                        "" if raw == "\\*" => t.skip = true,
                        "bin" => { out += raw; i = (end + n.max(0) as usize).min(s.len()); while !s.is_char_boundary(i) { i += 1; } out += s.get(end..i).unwrap_or(""); continue; }
                        _ => {}
                    }
                }
                drop = 0;
                out += raw;
            }
            Tok::Open => { flush(&mut run, &mut out); drop = 0; st.push(g); out.push('{'); }
            Tok::Close => { flush(&mut run, &mut out); drop = 0; if st.len() > 1 { st.pop(); } out.push('}'); }
        }
        i = end;
    }
    out
}
