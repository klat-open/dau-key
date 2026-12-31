//! Bảng gõ tắt: mảng sắp xếp, tra nhị phân.
use alloc::{string::String, vec::Vec};

#[derive(Default)]
pub struct MacroTable { items: Vec<(String, String)> }

impl MacroTable {
    /// Mỗi dòng "viết tắt=nội dung" hoặc "viết tắt:nội dung" (kiểu Unikey).
    /// Dòng bắt đầu bằng ';' hoặc '#' là chú thích. "\n" trong nội dung là xuống dòng.
    pub fn parse(text: &str) -> Self {
        let mut items: Vec<(String, String)> = text.trim_start_matches('\u{feff}').lines()
            .filter(|l| !l.starts_with(';') && !l.starts_with('#'))
            .filter_map(|l| {
                let i = l.find(['=', ':'])?;
                let (k, v) = (l[..i].trim(), l[i + 1..].trim());
                if k.is_empty() || v.is_empty() { return None; }
                Some((k.to_lowercase(), v.replace("\\n", "\n")))
            }).collect();
        // Dòng sau ghi đè dòng trước.
        items.reverse();
        items.sort_by(|a, b| a.0.cmp(&b.0));
        items.dedup_by(|a, b| a.0 == b.0);
        MacroTable { items }
    }

    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }

    /// "vn" -> nguyên văn; "Vn" -> hoa chữ đầu; "VN" -> hoa toàn bộ.
    pub fn expand(&self, typed: &str) -> Option<String> {
        if self.items.is_empty() { return None; }
        let key = typed.to_lowercase();
        let i = self.items.binary_search_by(|(k, _)| k.as_str().cmp(&key)).ok()?;
        let v = &self.items[i].1;
        let letters = || typed.chars().filter(|c| c.is_alphabetic());
        let first = letters().next().is_some_and(|c| c.is_uppercase());
        if !first { return Some(v.clone()); }
        if letters().count() > 1 && letters().all(|c| c.is_uppercase()) { return Some(v.to_uppercase()); }
        let mut it = v.chars();
        let head = it.next()?;
        Some(head.to_uppercase().chain(it).collect())
    }
}
