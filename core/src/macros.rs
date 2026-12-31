//! Bảng gõ tắt: mảng sắp xếp, tra nhị phân.
use alloc::{format, string::String, vec::Vec};

#[derive(Default, Clone)]
pub struct MacroTable { pub items: Vec<(String, String)> }

impl MacroTable {
    /// Mỗi dòng "viết tắt=nội dung" hoặc "viết tắt:nội dung" (kiểu UniKey, EVKey).
    /// Dòng bắt đầu bằng ';' là chú thích, trừ khi có dạng ";x=nội dung" không có dấu cách.
    /// "\n" trong nội dung là xuống dòng.
    pub fn parse(text: &str) -> Self {
        let mut t = MacroTable { items: text.trim_start_matches('\u{feff}').lines().filter_map(|l| {
            let i = l.find(['=', ':'])?;
            let (k, v) = (l[..i].trim(), l[i + 1..].trim());
            if k.is_empty() || v.is_empty() || k.contains([' ', '\t']) { return None; }
            Some((k.to_lowercase(), v.replace("\\n", "\n")))
        }).collect() };
        t.tidy();
        t
    }
    /// Dòng sau ghi đè dòng trước.
    fn tidy(&mut self) {
        self.items.reverse();
        self.items.sort_by(|a, b| a.0.cmp(&b.0));
        self.items.dedup_by(|a, b| a.0 == b.0);
    }
    pub fn text(&self) -> String {
        self.items.iter().map(|(k, v)| format!("{k}={}\r\n", v.replace('\n', "\\n"))).collect()
    }
    /// false: chữ viết tắt trống, có dấu cách hoặc có dấu "=" ":".
    pub fn set(&mut self, k: &str, v: &str) -> bool {
        let k = k.trim().to_lowercase();
        if k.is_empty() || v.trim().is_empty() || k.contains([' ', '=', ':']) { return false; }
        self.items.push((k, v.trim().replace("\\n", "\n")));
        self.tidy();
        true
    }
    pub fn remove(&mut self, k: &str) { self.items.retain(|x| x.0 != k); }
    pub fn merge(&mut self, other: MacroTable) { self.items.extend(other.items); self.tidy(); }

    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }

    /// Có chữ viết tắt nào bắt đầu bằng `head` không ("n/" cho "n/c").
    pub fn has_prefix(&self, head: &str) -> bool {
        let head = head.to_lowercase();
        let i = self.items.partition_point(|x| x.0.as_str() < head.as_str());
        self.items.get(i).is_some_and(|x| x.0.starts_with(&head))
    }

    /// `auto_case`: "vn" -> nguyên văn; "Vn" -> hoa chữ đầu; "VN" -> hoa toàn bộ.
    pub fn expand(&self, typed: &str, auto_case: bool) -> Option<String> {
        if self.items.is_empty() { return None; }
        let key = typed.to_lowercase();
        let i = self.items.binary_search_by(|(k, _)| k.as_str().cmp(&key)).ok()?;
        let v = &self.items[i].1;
        let letters = || typed.chars().filter(|c| c.is_alphabetic());
        let first = letters().next().is_some_and(|c| c.is_uppercase());
        if !first || !auto_case { return Some(v.clone()); }
        if letters().count() > 1 && letters().all(|c| c.is_uppercase()) { return Some(v.to_uppercase()); }
        let mut it = v.chars();
        let head = it.next()?;
        Some(head.to_uppercase().chain(it).collect())
    }
}
