use daukey_core::*;

/// Mô phỏng ứng dụng: áp dụng từng Action lên một chuỗi.
fn feed(e: &mut Engine, out: &mut Vec<char>, keys: &str) {
    for c in keys.chars() {
        let (a, brk) = if c == '\u{8}' { (e.backspace(), false) }
            else if c.is_ascii_alphanumeric() { (e.key(c), false) }
            else { (e.word_break(c != '\n'), true) };
        match a {
            Action::Pass => if c == '\u{8}' { out.pop(); } else { out.push(c) },
            Action::Replace { del, ins } => {
                assert!(del <= out.len(), "xóa quá đầu dòng: {keys}");
                out.truncate(out.len() - del);
                out.extend(ins.chars());
                if brk { out.push(c); }
            }
        }
    }
}
fn ty(opt: Options, keys: &str) -> String {
    let mut e = Engine::new(opt);
    e.table = MacroTable::parse("vn=Việt Nam\nko=không\ndc:được\nk8s=Kubernetes\n");
    let mut o = vec![];
    feed(&mut e, &mut o, keys);
    o.into_iter().collect()
}
fn telex(k: &str) -> String { ty(Options::default(), k) }

#[test]
fn telex_words() {
    for (k, w) in [
        ("tieengs vieetj ", "tiếng việt "), ("tieesng vietje ", "tiếng việt "),
        ("nguowif dduwowcj ", "người được "), ("nguoiwf duocwdj ", "người được "),
        ("hoaf hoafn thuyr quys ", "hòa hoàn thủy quý "), ("thuowr huow huowng ", "thuở huơ hương "),
        ("gif giuwowngf gieengs gias ", "gì giường giếng giá "), ("quoocs quyeenf quets ", "quốc quyền quét "),
        ("khuyru ngoeor nguyeenx ", "khuỷu ngoẻo nguyễn "), ("DDaats VIEETJ ", "Đất VIỆT "),
        ("ddc dt ddt ", "đc dt đt "), ("tw uw ow ", "tư ư ơ "), ("muaw uoongs xooong ", "mưa uống xoong "),
        ("assn tesst ddd ", "asn test dd "), ("xem text windows google ", "xem text windows google "),
    ] { assert_eq!(telex(k), w, "{k}"); }
}
#[test]
fn vni_words() {
    let o = || Options { method: Method::Vni, ..Default::default() };
    for (k, w) in [("tie61ng vie65t ", "tiếng việt "), ("d9u7o7ng2 ", "đường "),
        ("d9ang8 ", "đăng "), ("covid19 2026 ", "covid19 2026 ")] { assert_eq!(ty(o(), k), w, "{k}"); }
}
#[test]
fn backspace_keeps_sync() {
    assert_eq!(telex("toans\u{8}"), "tóa");
    assert_eq!(telex("vieetj\u{8}\u{8}n "), "vin ");
}
#[test]
fn macros() {
    assert_eq!(telex("vn Vn VN "), "Việt Nam Việt Nam VIỆT NAM ");
    assert_eq!(telex("ko dc k8s\n"), "không được Kubernetes\n");
    assert_eq!(telex("vn \u{8}"), "vn");
    assert_eq!(telex("vn \u{8} a"), "vn a");
    let off = Options { vietnamese: false, ..Default::default() };
    assert_eq!(ty(off, "vn tieengs "), "Việt Nam tieengs ");
}
#[test]
fn hotkeys_are_unique() {
    use hotkeys::*;
    let h = |s| Hotkey::parse(s);
    let mut k = Hotkeys::<3>::default();
    assert_eq!(k.set(0, h("ctrl + shift")), Ok(()));
    assert_eq!(k.set(1, h("Shift+Ctrl")), Err(SetError::UsedBy(0)));
    assert_eq!(k.set(1, h("Ctrl+Alt+V")), Ok(()));
    assert_eq!(k.set(0, h("Ctrl+Shift")), Ok(()));
    assert_eq!(k.set(1, None), Ok(()));
    assert_eq!(k.set(2, h("Ctrl+Alt+V")), Ok(()));
    for bad in ["A", "Shift+A", "Ctrl", "", "Ctrl+A+B", "Ctrl+Foo"] { assert_eq!(h(bad), None, "{bad}"); }
    for ok in ["Ctrl+Shift", "Ctrl+Alt+V", "F9", "Win+Space", "Ctrl+`"] { assert_eq!(h(ok).unwrap().to_string(), ok); }
}
#[test]
fn quick_consonants() {
    let o = Options { quick_consonants: true, ..Default::default() };
    assert_eq!(ty(o, "ccaof kkoong nnuwowif "), "chào không người ");
}
#[test]
fn random_keys_never_desync() {
    let mut s: u64 = 42;
    let keys = b"aaeeoouuiywsfrxjzddnnghtcmpqvkl \x08\x08";
    for _ in 0..20_000 {
        let k: String = (0..14).map(|_| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            keys[(s >> 33) as usize % keys.len()] as char }).collect();
        // Sau mỗi phím, chữ của lõi phải là phần cuối của chữ trong ứng dụng.
        let mut e = Engine::new(Options::default());
        let mut o = vec![];
        for c in k.chars() {
            feed(&mut e, &mut o, &c.to_string());
            let shown: String = o.iter().collect();
            assert!(shown.ends_with(&e.text()), "{k:?}: {shown} / {}", e.text());
        }
    }
}

/// Mọi âm tiết trong từ điển phải gõ ra đúng, với ba thứ tự gõ dấu.
#[test]
fn dictionary() {
    let Ok(path) = std::env::var("VI_DIC") else { return };
    let dic = std::fs::read_to_string(path).unwrap();
    let (mut n, mut bad) = (0, vec![]);
    let mut words: Vec<String> = dic.lines().skip(1).flat_map(|l| l.split('/').next().unwrap()
        .split([' ', '-']).map(|w| w.trim().to_lowercase()).collect::<Vec<_>>()).collect();
    words.sort(); words.dedup();
    for w in &words {
        let Some((mid, end, late)) = encode(w) else { continue };
        n += 1;
        for k in [&mid, &end, &late] {
            let ok = [false, true].iter().any(|&m|
                ty(Options { modern_tone: m, ..Default::default() }, &format!("{k} ")).trim_end() == w);
            if !ok { bad.push(format!("{w} <- {k} -> {}", telex(&format!("{k} ")))); }
        }
    }
    println!("{n} âm tiết, {} lần sai", bad.len());
    for b in bad.iter().take(60) { println!("{b}"); }
    assert!(n > 1000);
    assert!(bad.len() * 200 < n * 3, "sai quá 0,5%");
}
fn encode(w: &str) -> Option<(String, String, String)> {
    const V: &str = "aáàảãạăắằẳẵặâấầẩẫậeéèẻẽẹêếềểễệiíìỉĩịoóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵ";
    let base = ["a", "aw", "aa", "e", "ee", "i", "o", "oo", "ow", "u", "uw", "y"];
    let tone = ["", "s", "f", "r", "x", "j"];
    let (mut mid, mut plain, mut marks, mut t, mut end) = (String::new(), String::new(), String::new(), "", String::new());
    for c in w.chars() {
        if let Some(i) = V.chars().position(|v| v == c) {
            let b = base[i / 6];
            mid += b; end += b; mid += tone[i % 6];
            if i % 6 > 0 { t = tone[i % 6]; }
            plain.push_str(&b[..1]);
            if b.len() > 1 && !marks.contains(&b[1..]) { marks += &b[1..]; }
        } else if c == 'đ' { mid += "dd"; end += "dd"; plain += "d"; marks += "d"; }
        else if c.is_ascii_lowercase() { mid.push(c); end.push(c); plain.push(c); }
        else { return None; }
    }
    Some((mid, end + t, plain + t + &marks))
}
