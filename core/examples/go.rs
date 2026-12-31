//! Gõ từng từ từ stdin bằng Telex, in ra từ bị đổi: "phím -> chữ".
use daukey_core::*;
use std::io::Read;
fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let mut e = Engine::new(Options::default());
    for w in s.split_whitespace() {
        e.reset();
        for c in w.chars() { e.key(c); }
        let t = e.text();
        if e.word_break(' ') == Action::Pass && t != w { println!("{w} -> {t}"); }
    }
}
