//! Số phiên bản và danh sách bản phát hành của GitHub. Không nối mạng.
//!
//! Tên thẻ hợp lệ: "v1.2.3" (chính thức) hoặc "v1.2.3-beta.4". Thẻ khác bị bỏ qua.
use alloc::{format, string::String};

/// Phiên bản gói trong một số để so sánh và gửi qua một tin Windows. Bản chính thức lớn hơn mọi bản beta của nó.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version(pub u32);
impl Version {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.strip_prefix('v').unwrap_or(s);
        let (num, beta) = match s.split_once("-beta.") {
            Some((n, b)) => (n, b.parse::<u8>().ok().filter(|&b| b > 0 && b < 255)?),
            None => (s, 255),
        };
        let mut p = num.split('.');
        let mut part = || p.next().filter(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit())).and_then(|x| x.parse::<u8>().ok());
        let v = u32::from_be_bytes([part()?, part()?, part()?, beta]);
        p.next().is_none().then_some(Version(v))
    }
    pub fn is_beta(self) -> bool { self.0 & 0xFF != 0xFF }
    pub fn text(self) -> String {
        let [a, b, c, d] = self.0.to_be_bytes();
        if self.is_beta() { format!("{a}.{b}.{c}-beta.{d}") } else { format!("{a}.{b}.{c}") }
    }
}

/// Bản mới nhất trong câu trả lời của `GET /repos/.../releases`: (chính thức, kể cả beta).
/// Bản được đánh dấu "pre-release" trên GitHub cũng tính là beta.
pub fn newest(json: &str) -> (Option<Version>, Option<Version>) {
    // Nháy kép trong ghi chú phát hành luôn có "\" đứng trước nên không lẫn với khóa.
    let mut r = (None, None);
    for x in json.split("\"tag_name\":").skip(1) {
        let Some(v) = x.trim_start().strip_prefix('"').and_then(|t| t.split('"').next()).and_then(Version::parse) else { continue };
        let pre = x.split("\"prerelease\":").nth(1).is_none_or(|t| !t.trim_start().starts_with("false"));
        r.1 = r.1.max(Some(v));
        if !pre && !v.is_beta() { r.0 = r.0.max(Some(v)); }
    }
    r
}
