//! Tạo win/src/en.txt: những từ tiếng Anh mà kiểu gõ Telex làm thành chữ không phải tiếng Việt.
//!
//! cargo run --example tu-tieng-anh < danh-sach > win/src/en.txt
//! Mỗi dòng đầu vào: "<bậc> <từ>", bậc nhỏ là từ thông dụng hơn (SCOWL).
use daukey_core::*;
use std::{collections::BTreeMap, io::Read};

fn ty(e: &mut Engine, s: &str) -> String {
    let mut o = String::new();
    let put = |o: &mut String, a: Action, c: Option<char>| match a {
        Action::Pass => o.extend(c),
        Action::Replace { del, ins } => { for _ in 0..del { o.pop(); } o.push_str(&ins); }
    };
    for c in s.chars() { let a = e.key(c); put(&mut o, a, Some(c)); }
    let a = e.word_break(' ');
    put(&mut o, a, None);
    e.reset();
    o
}

/// `r` là `w` bớt đi một chữ trong một cặp chữ đứng liền nhau giống nhau.
fn doubled(w: &str, r: &str) -> bool {
    let b = w.as_bytes();
    (1..b.len()).any(|i| b[i] == b[i - 1] && r.get(..i) == Some(&w[..i]) && r.get(i..) == Some(&w[i + 1..]))
}

fn main() {
    let mut t = String::new();
    std::io::stdin().read_to_string(&mut t).unwrap();
    let mut words: BTreeMap<&str, u32> = BTreeMap::new();
    for l in t.lines() {
        let (n, w) = l.split_once(' ').unwrap();
        let n: u32 = n.parse().unwrap();
        words.entry(w).and_modify(|x| *x = n.min(*x)).or_insert(n);
    }
    let mut es = vec![];
        for m in [Method::Telex, Method::SimpleTelex] {
            for bits in 0..4 {
                let mut o = Options { keymap: m.keymap(), ..Options::default() };
                (o.loose_initials, o.free_marking) = (bits & 1 != 0, bits & 2 == 0);
                es.push(Engine::new(o));
            }
        }
    for (w, n) in &words {
        let hit = es.iter_mut().any(|e| {
            let r = ty(e, w);
            // "off" là cách gõ quen tay để ra "of": từ kia thông dụng hơn thì nhường.
            let clash = doubled(w, &r) && ty(e, &r) != r
                && words.get(r.as_str()).is_some_and(|x| x < n || x == n && w.len() < 4);
            r != *w && (!is_syllable(&r) || split_tones(w)) && !clash
        });
        if hit { println!("{w}"); }
    }
}
