//! Bảng gõ tắt: mảng sắp xếp, tra nhị phân.
use alloc::{format, string::String, vec::Vec};

/// Nội dung nhiều dòng thành một dòng trong tệp. Dấu "\" đứng ngay trước "\n" được nhân đôi để đọc lại đúng như cũ.
fn escape(v: &str) -> String {
    let (mut o, mut run) = (String::new(), 0);
    for c in v.chars() {
        if matches!(c, 'n' | '\n') { for _ in 0..run { o.push('\\'); } }
        run = if c == '\\' { run + 1 } else { 0 };
        if c == '\n' { o += "\\n" } else { o.push(c) }
    }
    o
}
fn unescape(v: &str) -> String {
    let (mut o, mut run) = (String::new(), 0);
    for c in v.chars() {
        if c == 'n' && run > 0 {
            o.truncate(o.len() - run + run / 2);
            o.push(if run % 2 == 1 { '\n' } else { 'n' });
        } else { o.push(c); }
        run = if c == '\\' { run + 1 } else { 0 };
    }
    o
}

#[derive(Default, Clone)]
pub struct MacroTable { pub items: Vec<(String, String)> }

impl MacroTable {
    /// Mỗi dòng "viết tắt=nội dung" "viết tắt:nội dung" (UniKey) hoặc "viết tắt||nội dung" (EVKey).
    /// Dòng bắt đầu bằng ';' là chú thích, trừ khi có dạng ";x=nội dung" không có dấu cách.
    /// "\n" trong nội dung là xuống dòng, "\\n" là đúng hai ký tự "\n".
    pub fn parse(text: &str) -> Self {
        let mut t = MacroTable { items: text.trim_start_matches('\u{feff}').lines().filter_map(|l| {
            // Dấu ngăn cách là dấu đứng trước: "web||https://a.vn", "or=a||b".
            let i = l.find(['=', ':'])
                .into_iter().chain(l.find("||").filter(|&i| i > 0)).min()?;
            let (k, v) = (l[..i].trim(), l[i..].strip_prefix("||").unwrap_or(&l[i + 1..]).trim());
            if k.is_empty() || v.is_empty() || k.contains([' ', '\t']) { return None; }
            Some((k.to_lowercase(), unescape(v)))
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
        self.items.iter().map(|(k, v)| format!("{k}={}\r\n", escape(v))).collect()
    }
    /// `v` là nội dung thật, có thể có nhiều dòng. false: chữ viết tắt trống, có dấu cách hoặc có dấu "=" ":" "||".
    pub fn set(&mut self, k: &str, v: &str) -> bool {
        let k = k.trim().to_lowercase();
        if k.is_empty() || v.trim().is_empty() || k.contains([' ', '=', ':']) || k.contains("||") { return false; }
        self.items.push((k, v.trim().replace("\r\n", "\n")));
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
