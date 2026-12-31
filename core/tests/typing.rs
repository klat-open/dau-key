use daukey_core::*;

/// Mô phỏng ứng dụng: áp dụng từng Action lên một chuỗi.
fn feed(e: &mut Engine, out: &mut Vec<char>, keys: &str) {
    for c in keys.chars() {
        let (a, brk) = if c == '\u{8}' { (e.backspace(), false) }
            else if c.is_ascii_alphanumeric() { (e.key(c), false) }
            else if let Some(a) = e.punct(c) { (a, false) } else { (e.word_break(c), true) };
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
fn play(e: &mut Engine, keys: &str) -> String {
    let mut o = vec![];
    feed(e, &mut o, keys);
    o.into_iter().collect()
}
fn telex(k: &str) -> String { ty(Options::default(), k) }

#[test]
fn telex_words() {
    for (k, w) in [
        ("tieengs vieetj ", "tiếng việt "), ("tieesng vietje ", "tiếng việt "),
        ("nguowif dduwowcj ", "người được "), ("nguoiwf duocwdj ", "người được "),
        ("hoaf hoafn thuyr quys ", "hoà hoàn thuỷ quý "), ("thuowr huow huowng ", "thuở huơ hương "),
        ("gif giuwowngf gieengs gias ", "gì giường giếng giá "), ("quoocs quyeenf quets ", "quốc quyền quét "),
        ("khuyru ngoeor nguyeenx ", "khuỷu ngoẻo nguyễn "), ("DDaats VIEETJ ", "Đất VIỆT "),
        ("ddc dt ddt ", "đc dt đt "), ("tw uw ow ", "tư ư ơ "), ("muaw uoongs xooong ", "mưa uống xoong "),
        ("assn tesst ddd ", "asn test dd "), ("xem text windows google ", "xem text windows google "),
    ] { assert_eq!(telex(k), w, "{k}"); }
}
#[test]
fn vni_words() {
    let o = || Options { keymap: Method::Vni.keymap(), ..Default::default() };
    for (k, w) in [("tie61ng vie65t ", "tiếng việt "), ("d9u7o7ng2 ", "đường "),
        ("d9ang8 ", "đăng "), ("covid19 2026 ", "covid19 2026 ")] { assert_eq!(ty(o(), k), w, "{k}"); }
}
#[test]
fn backspace_keeps_sync() {
    assert_eq!(telex("toans\u{8}"), "toá");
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
/// Hoàn tác gõ tắt rồi sửa chữ viết tắt: bung lại như thường.
#[test]
fn edit_undone_macro() {
    let run = |keys: &str| {
        let mut e = Engine::new(Options::default());
        e.table = MacroTable::parse("bbh=bún bò Huế\nbbm=bún bò Mỹ\nđc=được");
        play(&mut e, keys)
    };
    assert_eq!(run("bbm \u{8}"), "bbm");
    assert_eq!(run("bbm \u{8} a"), "bbm a");
    assert_eq!(run("bbm \u{8}\u{8}h a"), "bún bò Huế a");
    assert_eq!(run("bbm \u{8}\u{8}h \u{8}\u{8}m "), "bún bò Mỹ ");
    assert_eq!(run("bbm \u{8}\u{8}\u{8}\u{8}tieengs "), "tiếng ");
    assert_eq!(run("ddc \u{8}\u{8}i "), "đi ");
}
#[test]
fn evkey_macro_file() {
    let t = MacroTable::parse("gg||Google\nweb||https://a.vn/?x=1\nor=a||b\n||=hai gạch\nvn:Việt Nam\nx||\n");
    let get = |k| t.expand(k, true);
    assert_eq!(get("gg").as_deref(), Some("Google"));
    assert_eq!(get("web").as_deref(), Some("https://a.vn/?x=1"));
    assert_eq!(get("or").as_deref(), Some("a||b"));
    assert_eq!(get("vn").as_deref(), Some("Việt Nam"));
    assert_eq!(get("x"), None);
    assert_eq!(MacroTable::parse(&t.text()).items, t.items);
    assert!(!MacroTable::default().set("a||b", "c"));
}
#[test]
fn english_words() {
    let run = |opt: Options, keys: &str| {
        let mut e = Engine::new(opt);
        e.english = include_str!("../../win/src/en.txt");
        play(&mut e, keys)
    };
    let list: Vec<&str> = include_str!("../../win/src/en.txt").lines().collect();
    assert!(list.windows(2).all(|w| w[0] < w[1]) && list.len() > 3000);
    for w in &list {
        // Từ nào ra đúng âm tiết tiếng Việt với tùy chọn mặc định thì không bị đổi.
        let got = run(Options::default(), &format!("{w} "));
        assert!(got.trim() == *w || is_syllable(got.trim()), "{w} -> {got}");
    }
    for w in ["different", "Office", "MESSAGE", "possible", "current", "reference", "express", "tomorrow", "refer", "virus"] {
        assert_eq!(run(Options::default(), &format!("{w}, ")), format!("{w}, "));
    }
    // Cách gõ quen tay và từ tiếng Việt giữ như cũ.
    assert_eq!(run(Options::default(), "off tesst xooong cars see hiss "), "of test xoong cá sê his ");
    assert_eq!(run(Options { english: false, ..Default::default() }, "office "), "ofice ");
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
            assert!(shown.ends_with(&e.shown()), "{k:?}: {shown} / {}", e.text());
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

#[test]
fn shorthand_telex() {
    let o = || Options { shorthand: true, ..Default::default() };
    for (k, w) in [
        // phụ âm đầu, cuối
        ("fair ", "phải "), ("jif jaf ", "gì già "), ("ki kos khawn zu zij ", "ki khó khăn du dị "), ("qay qee ", "quay quê "),
        ("ngix ge ghe cer ", "nghĩ ghe ghe kẻ "), ("troong moong khoog xih tak bakj ", "trông mông không xinh tách bạch "),
        // vần ghép: d l v
        ("tilf muls nid nidj tyd tydj kyl qil il ", "tiền muốn niết niệt tuyết tuyệt khuyên quyên yên "),
        ("holf tolf lodj kaal taafl ", "hoàn toàn loạt khuân tuần "), ("nud ludj luwdj buwv ", "nuốt luột lượt bươm "),
        ("kid cid ked ngeoor kawd ", "khiết kiết khoét ngoẻo khoắt "),
        // vần ghép: gõ đôi
        ("uggs cuiis nguwiif ruwuuj nhiuuf ddiuuf ", "uống cuối người rượu nhiều điều "), ("ngippj ticcs viccj hoggf hoiif ", "nghiệp tiếc việc hoàng hoài "),
        ("layy hayy khaayy ", "loay hoay khuây "), ("dduwggf dduwccj phuwgg ", "đường được phương "), ("iggs jiggs ", "yếng giếng "),
        // vần ngược tự thêm sắc
        ("bawt hocj tieesp ", "bắt học tiếp "),
        // gõ đủ vẫn như thường
        ("tieengs vieetj nguwowif dduwowcj hoanf toanf nghieeng ddawsk lawsk xooong ", "tiếng việt người được hoàn toàn nghiêng đắk lắk xoong "),
        ("window google email ", "window google email "),
    ] { assert_eq!(ty(o(), k), w, "{k}"); }
}
#[test]
fn shorthand_vni() {
    let o = || Options { shorthand: true, keymap: Method::Vni.keymap(), ..Default::default() };
    for (k, w) in [("fu7z ngu7j2 kos toz tis nhiw2 d9iw2 laj haj ", "phương người khoác toang tiếc nhiều điều loay hoay "),
        ("cus5 thus5 u7f mu7j2 ru7w5 ka6j ta6l2 hol2 ", "cuộc thuộc ướp mười rượu khuây tuần hoàn ")] {
        assert_eq!(ty(o(), k), w, "{k}");
    }
}
#[test]
fn quick_start_end() {
    let o = || Options { quick_start: true, quick_end: true, auto_sac: true, ..Default::default() };
    for (k, w) in [("foongf ja wa wen ", "phồng gia qua quen "), ("mieesg xih vieet ", "miếng xinh viết ")] {
        assert_eq!(ty(o(), k), w, "{k}"); }
}
#[test]
fn methods() {
    let m = |m: Method, k: &str| ty(Options { keymap: m.keymap(), ..Default::default() }, k);
    assert_eq!(m(Method::Viqr, "tie^'ng Vie^.t ddu+o+`ng a(n "), "tiếng Việt đường ăn ");
    assert_eq!(m(Method::Viqr, "ho?i \\. ban\\. "), "hỏi . ban. ");
    assert_eq!(m(Method::SimpleTelex, "tw tuw w "), "tw tư w ");
    assert_eq!(m(Method::Telex, "ww w www "), "w ư ww ");
    assert_eq!(m(Method::TelexVni, "tieengs vie65t "), "tiếng việt ");
    assert_eq!(m(Method::Tcvn, "ti3ng8 Vi3t9 0[]ng5 "), "tiếng Việt đường ");
    let b = Options { brackets: true, ..Default::default() };
    assert_eq!(ty(b, "t]f [ [[ a[0] "), "từ ơ [ a[0] ");
    let k = Keymap::parse("q=sac v=nang x=gach");
    assert_eq!(Keymap::parse(&k.text()), k);
    assert_eq!(k.keys(Func::Tone(1)), "q");
    for (m, ..) in Method::LIST { assert_eq!(Keymap::parse(&m.keymap().text()).0.len(), m.keymap().0.iter().filter(|x| x.1 != Func::Escape).count()); }
}
#[test]
fn spelling_options() {
    let o = Options { spell: false, ..Default::default() };
    assert_eq!(ty(o, "texts "), "tét ");
    let o = Options { free_marking: false, ..Default::default() };
    assert_eq!(ty(o, "ddangs tana taan "), "đáng tana tân ");
    let o = Options { loose_initials: true, ..Default::default() };
    assert_eq!(ty(o, "zoo fos kroong pleiku "), "zô fó krông pleiku ");
}
#[test]
fn sentence_and_space() {
    let o = Options { auto_cap: true, double_space: true, ..Default::default() };
    assert_eq!(ty(o, "chaof banj. toosi ddaay  owr nhaf\nxong"), "chào bạn. Tối đây. Ở nhà\nXong");
}
#[test]
fn keep_list_and_restore() {
    let mut e = Engine::new(Options::default());
    e.keep = vec!["test".into(), "user".into()];
    let mut o = vec![];
    feed(&mut e, &mut o, "test User tets ");
    assert_eq!(o.iter().collect::<String>(), "test User tét ");
    feed(&mut e, &mut o, "tieengs");
    match e.restore_raw() { Action::Replace { del, ins } => { o.truncate(o.len() - del); o.extend(ins.chars()); } _ => panic!() }
    feed(&mut e, &mut o, " x");
    assert_eq!(o.iter().collect::<String>(), "test User tét tieengs x");
}
#[test]
fn macros_with_punctuation() {
    let mut e = Engine::new(Options::default());
    e.table = MacroTable::parse(";DO NOT DELETE THIS LINE*** version=1 ***\nn/c:nói chuyện\nn=năm\n#dc=địa chỉ\n");
    let mut o = vec![];
    feed(&mut e, &mut o, "n/c n #dc (n, n/a ");
    assert_eq!(o.iter().collect::<String>(), "nói chuyện năm địa chỉ (năm, n/a ");
    let mut t = MacroTable::parse("a=1");
    assert!(t.set("b", "x\\ny") && !t.set("c d", "x") && !t.set("", "x"));
    assert_eq!(MacroTable::parse(&t.text()).items, t.items);
}
#[test]
fn charsets() {
    use charset::*;
    let s = "Tiếng Việt: ĐƯỜNG đi khó, ngã ba Nguyễn Huệ; ở ỷ ỵ ẵ ĩ ị ỉ OÁI ăm";
    for (cs, _, n) in Charset::ALL {
        let e = encode(s, cs);
        let want = if cs == Charset::Tcvn3 { s.replace('Ờ', "ờ").replace('Á', "á") } else { s.to_string() };
        assert_eq!(decode(&e, cs), want, "{n}: {e}");
        assert_eq!(detect(&e), cs.min_eq(), "{n}: {e}");
    }
    assert_eq!(encode("Việt Đường", Charset::Vni), "Vieät Ñöôøng");
    assert_eq!(encode("Việt Đường", Charset::Tcvn3), "ViÖt §­êng");
    assert_eq!(encode("Việt Đường", Charset::Viqr), "Vie^.t DDu+o+`ng");
    assert_eq!(convert("Vieät Nam ñeïp", None, Charset::Unicode, Case::Upper, false), "VIỆT NAM ĐẸP");
    assert_eq!(convert("Đường Thủy", Some(Charset::Unicode), Charset::Unicode, Case::Keep, true), "Duong Thuy");
    assert_eq!(recase("xin CHÀO bạn. tôi là an", Case::Sentence), "Xin chào bạn. Tôi là an");
    assert_eq!(recase("nguyễn VĂN an", Case::Title), "Nguyễn Văn An");
}
trait MinEq { fn min_eq(self) -> Charset; }
/// NCR thập phân và thập lục phân giải mã giống nhau.
impl MinEq for Charset { fn min_eq(self) -> Charset { if self == Charset::NcrHex { Charset::NcrDec } else { self } } }
/// Gõ thẳng ra bảng mã cũ: giải mã lại phải được đúng chữ, kể cả khi xóa lùi.
#[test]
fn typing_in_every_charset() {
    let keys = "Vieetj Nam ddaats nuwowcs vn \u{8}  nguowif\u{8}\u{8}wif khoong text tieesng ";
    let want = ty(Options::default(), keys);
    for (cs, _, n) in Charset::ALL {
        let mut e = Engine::new(Options { charset: cs, ..Default::default() });
        e.table = MacroTable::parse("vn=Việt Nam");
        let mut o = vec![];
        feed(&mut e, &mut o, keys);
        assert_eq!(charset::decode(&o.iter().collect::<String>(), cs), want, "{n}");
    }
}
#[test]
fn random_keys_every_option() {
    let mut s: u64 = 7;
    let keys = b"aaeeoouuiywsfrxjzddnnghtcmpqvklAWO[]./'1689 \x08\x08";
    for round in 0..16_000usize {
        let k: String = (0..14).map(|_| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            keys[(s >> 33) as usize % keys.len()] as char }).collect();
        let b = |i: usize| round >> i & 1 == 1;
        let mut e = Engine::new(Options { keymap: Method::LIST[round % 7].0.keymap(), charset: Charset::ALL[round / 7 % 12].0,
            shorthand: b(0), quick_consonants: b(1), quick_start: b(2), quick_end: b(3), auto_cap: b(4), double_space: b(5),
            brackets: b(6), spell: !b(7), free_marking: !b(8), loose_initials: b(9), ..Default::default() });
        e.table = MacroTable::parse("a/o=xin chào\nd=đường\n");
        let mut o = vec![];
        for c in k.chars() {
            // Backspace lên chữ nhiều ký tự vẫn phải khớp.
            feed(&mut e, &mut o, &c.to_string());
            let shown: String = o.iter().collect();
            assert!(shown.ends_with(&e.shown()), "{k:?} {:?}: {shown} / {}", e.opt, e.shown());
        }
    }
}

/// Các ví dụ trong bài "Tốc ký chữ Việt" của Trần Tư Bình, gõ bằng VNI.
#[test]
fn shorthand_reference() {
    let mut bad = vec![];
    for (k, w) in [("nga8d", "ngoắt"), ("nga8d5", "ngoặt"), ("ha8s5", "hoặc"), ("nga8s", "ngoắc"), ("xa8l", "xoăn"), ("ka8v", "khoăm"), ("ha8z4", "hoẵng"), ("ka8z1", "khoắng"), ("ka6d", "khuất"), ("la6d5", "luật"), ("ka6l", "khuân"), ("ta6l2", "tuần"), ("ba6g", "bâng"), ("ka6z", "khuâng"), ("koa3", "khoả"), ("ked", "khoét"), ("loe2", "loè"), ("led5", "loẹt"), ("hel", "hoen"), ("ngev", "ngoem"), ("ngev1", "ngoém"), ("ngew3", "ngoẻo"), ("fid5", "phiệt"), ("id", "yết"), ("kid", "khiết"), ("zid5", "diệt"), ("kif", "khiếp"), ("ngif5", "nghiệp"), ("zif5", "diệp"), ("tis", "tiếc"), ("vis5", "việc"), ("fil", "phiên"), ("il1", "yến"), ("qil", "quyên"), ("til2", "tiền"), ("fiv1", "phiếm"), ("iv3", "yểm"), ("ngiv", "nghiêm"), ("iz", "yêng"), ("jiz1", "giếng"), ("ngiz", "nghiêng"), ("fiw1", "phiếu"), ("iw1", "yếu"), ("nhiw2", "nhiều"), ("kod", "khoát"), ("lod5", "loạt"), ("ngof", "ngoáp"), ("kos", "khoác"), ("tos5", "toạc"), ("hol2", "hoàn"), ("tol2", "toàn"), ("kol", "khoan"), ("ngov5", "ngoạm"), ("hoz2", "hoàng"), ("koz3", "khoảng"), ("koj1", "khoái"), ("ngoj2", "ngoài"), ("laj", "loay"), ("haj", "hoay"), ("ngow", "ngoao"), ("ho7d5", "huợt"), ("ho7l4", "huỡn"), ("nud", "nuốt"), ("rud5", "ruột"), ("cus", "cuốc"), ("thus5", "thuộc"), ("kul", "khuôn"), ("lul", "luôn"), ("mul1", "muốn"), ("luv5", "luộm"), ("thuv5", "thuộm"), ("nhuv1", "nhuốm"), ("uz1", "uống"), ("cuj1", "cuối"), ("lu7d", "lướt"), ("lu7d5", "lượt"), ("cu7f", "cướp"), ("fu7s", "phước"), ("zu7s5", "dược"), ("lu7l5", "lượn"), ("bu7v", "bươm"), ("bu7v1", "bướm"), ("fu7z", "phương"), ("gu7z", "gương"), ("tu7j", "tươi"), ("cu7j2", "cười"), ("ru7w5", "rượu"), ("kyd", "khuyết"), ("tyd", "tuyết"), ("tyd5", "tuyệt"), ("kyl", "khuyên"), ("lyl1", "luyến")] {
        let o = Options { shorthand: true, keymap: Method::Vni.keymap(), ..Default::default() };
        let got = ty(o, &format!("{k} "));
        if got.trim_end() != w { bad.push(format!("{k}: {got}!= {w}")); }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn reopen_word_after_space() {
    assert_eq!(telex("vieet \u{8}j "), "việt ");
    assert_eq!(telex("toan,\u{8}s "), "toán ");
    assert_eq!(telex("vn \u{8} "), "vn ");
    assert_eq!(telex("text \u{8}s "), "texts ");
}
#[test]
fn fix_hoi_nga() {
    assert!(lists::WRONG_TONE.iter().all(|w| is_syllable(w)));
    let o = Options { fix_tone: true, ..Default::default() };
    assert_eq!(ty(o, "nhuwngr Mooir nghir nghix cuax "), "những Mỗi nghỉ nghĩ của ");
}
#[test]
fn built_in_lists() {
    let mut e = Engine::new(Options::default());
    e.table = MacroTable::parse("k=ca");
    e.extra = MacroTable::parse(&(String::from(lists::CHAT) + lists::SYMBOLS));
    let mut o = vec![];
    feed(&mut e, &mut o, "k dc \\alpha \\leq (vs) C:\\tmp ");
    assert_eq!(o.iter().collect::<String>(), "ca được α ≤ (với) C:\\tmp ");
}
#[test]
fn misspelt_flag() {
    let mut e = Engine::new(Options { restore_invalid: false, ..Default::default() });
    for (w, bad) in [("tieengs", false), ("tets", false), ("ddasx", false), ("texts", false), ("taacm", true)] {
        for c in w.chars() { e.key(c); }
        e.word_break(' ');
        assert_eq!(e.misspelt, bad, "{w}");
    }
}
#[test]
fn rtf() {
    use charset::*;
    let src = r"{\rtf1\ansi\deff0{\fonttbl{\f0\fnil .VnTime;}{\f1 .VnTimeH;}{\f2 Arial;}}{\*\generator X \'b5;}\f0\fs28 Vi\'d6t {\b Nam \f1 ti\'d5ng}\par \f2 caf\'e9 \{x\}\par }";
    let want = r"{\rtf1\ansi\deff0{\fonttbl{\f0\fnil Times New Roman;}{\f1 Times New Roman;}{\f2 Arial;}}{\*\generator X \'b5;}\f0\fs28 Vi\uc1\u7879?t {\b Nam \f1 TI\uc1\u7870?NG}\par \f2 caf\'e9 \{x\}\par }";
    assert_eq!(rtf::convert_rtf(src, Some(Charset::Tcvn3), Charset::Unicode, Case::Keep, false).unwrap(), want);
    let u = r"{\rtf1{\fonttbl{\f0 Arial;}}\uc1 Vi\u7879?t \u273?\u224\'e0 xong}";
    assert_eq!(rtf::convert_rtf(u, None, Charset::Unicode, Case::Upper, false).unwrap(), r"{\rtf1{\fonttbl{\f0 Arial;}}\uc1 VI\uc1\u7878?T \uc1\u272?\'c0 XONG}");
    assert!(rtf::convert_rtf("abc", None, Charset::Unicode, Case::Keep, false).is_none());
    // Dữ liệu hỏng không được làm dừng chương trình.
    for i in 0..src.len() { rtf::convert_rtf(&src[..i], None, Charset::Unicode, Case::Keep, false); }
    rtf::convert_rtf("{\\rtf1 \\bin99999 x\\u", None, Charset::Unicode, Case::Keep, false);
}

#[test]
fn multiline_macros() {
    let mut t = MacroTable::default();
    let all = ["Dòng 1\nDòng 2\n\nHết", "C:\\new\\name", "a\\\nb", "\\\\n\\\\\nn", "x\\"];
    for (i, v) in all.iter().enumerate() { assert!(t.set(&format!("k{i}"), v)); }
    assert_eq!(t.text().lines().count(), all.len());
    assert_eq!(MacroTable::parse(&t.text()).items, t.items);
    assert!(t.set("w", "một\r\nhai"));
    assert_eq!(t.expand("w", true).unwrap(), "một\nhai");
    assert_eq!(MacroTable::parse("a=x\\ny").items[0].1, "x\ny");
}

/// Quyết định 1989/QĐ-BGDĐT năm 2018, Điều 8: dấu thanh đặt ở âm chính.
#[test]
fn textbook_tones() {
    for (k, w) in [
        ("mais nhaf hoaf nhacj quys hoas thuyr thur manhj khoer tris tueej ", "mái nhà hoà nhạc quý hoá thuỷ thủ mạnh khoẻ trí tuệ "),
        ("bifa luaj luwar bieenr thuyeenf nhuoomj dduowcj ", "bìa lụa lửa biển thuyền nhuộm được "),
        ("uyr ban, toaf nhaf, loef, khuyru tay, huychj, ngoaif, xoays, quaf ", "uỷ ban, toà nhà, loè, khuỷu tay, huỵch, ngoài, xoáy, quà "),
    ] { assert_eq!(telex(k), w, "{k}"); }
    let old = Options { modern_tone: false, ..Default::default() };
    assert_eq!(ty(old, "hoaf khoer thuyr quys "), "hòa khỏe thủy quý ");
    // Mọi phụ âm đầu và mọi dấu, gõ dấu cuối từ lẫn ngay sau nguyên âm.
    for i in ["", "h", "kh", "l", "ng", "t", "th", "x"] {
        for (r, v) in [("oa", "àáảãạ"), ("oe", "èéẻẽẹ"), ("uy", "ỳýỷỹỵ")] {
            for (t, c) in "fsrxj".chars().zip(v.chars()) {
                assert_eq!(telex(&format!("{i}{r}{t} ")), format!("{i}{}{c} ", &r[..1]));
            }
        }
    }
}

#[test]
fn releases() {
    use release::*;
    let v = |s| Version::parse(s);
    assert!(v("v0.4.0") > v("0.3.9") && v("v0.4.0-beta.2") < v("v0.4.0") && v("v0.4.0-beta.10") > v("v0.4.0-beta.2") && v("0.4.0-beta.1") > v("0.3.9"));
    for s in ["0.3.9", "1.20.3-beta.4"] { assert_eq!(v(s).unwrap().text(), s); }
    for s in ["", "v1", "1.2", "1.2.3.4", "1.2.x", "+1.2.3", "1.2.300", "1.2.3-rc.1", "1.2.3-beta.0", "v1.2.3/../x"] { assert_eq!(v(s), None, "{s}"); }
    let json = r#"[{"url":"x","tag_name":"v0.5.0-beta.1","draft":false,"prerelease":true,"body":"thẻ \"tag_name\":\"v9.9.9\" trong ghi chú"},
        {"tag_name": "v0.4.1", "prerelease": true}, {"tag_name":"latest","prerelease":false},
        {"tag_name":"v0.4.0","prerelease":false},{"tag_name":"v0.3.9","prerelease":false}]"#;
    assert_eq!(newest(json), (v("0.4.0"), v("0.5.0-beta.1")));
    assert_eq!(newest("[]"), (None, None));
}
