use std::{env, fs};

/// Chữ trong dòng: `mã`, **đậm**, [chữ](địa chỉ).
fn inline(s: &str) -> String {
    let s = s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut o = String::new();
    for (i, part) in s.split('`').enumerate() {
        if i % 2 == 1 { o += &format!("<code>{part}</code>"); continue; }
        for (j, b) in part.split("**").enumerate() { o += &if j % 2 == 1 { format!("<b>{b}</b>") } else { b.to_string() }; }
    }
    o
}
/// Đổi phần Markdown mà các tệp hướng dẫn dùng (tiêu đề, danh sách, bảng, đoạn văn) thành một trang HTML.
fn html(md: &str, lang: &str) -> String {
    let title = md.lines().next().unwrap().trim_start_matches("# ");
    let mut o = format!("<!DOCTYPE html><html lang={lang}><meta charset=utf-8><meta name=viewport content=\"width=device-width\"><title>{title}</title><style>\
        :root{{color-scheme:light dark}}body{{font:16px/1.6 'Segoe UI',sans-serif;max-width:46em;margin:2em auto;padding:0 1em}}\
        h1,h2{{line-height:1.25}}h2{{margin-top:2em}}table{{border-collapse:collapse;width:100%}}\
        th,td{{border:1px solid #8886;padding:.4em .7em;text-align:left;vertical-align:top}}code{{background:#8882;border-radius:3px;padding:.1em .3em}}</style>\n");
    let mut open = "";
    for l in md.lines() {
        let l = l.trim_end();
        let n = l.find(". ").filter(|&i| l[..i].bytes().all(|b| b.is_ascii_digit()));
        let want = if l.starts_with("- ") { "ul" } else if n.is_some() { "ol" } else if l.starts_with('|') { "table" } else { "" };
        if want != open {
            if !open.is_empty() { o += &format!("</{open}>\n"); }
            if !want.is_empty() { o += &format!("<{want}>"); }
        }
        let first = want != open;
        open = want;
        match want {
            "ul" => o += &format!("<li>{}", inline(&l[2..])),
            "ol" => o += &format!("<li>{}", inline(&l[n.unwrap() + 2..])),
            "table" if l.starts_with("| --") => {}
            "table" => {
                o += "<tr>";
                let c = if first { "th" } else { "td" };
                for x in l.trim_matches('|').split('|') { o += &format!("<{c}>{}", inline(x.trim())); }
            }
            _ if l.is_empty() => {}
            _ if l.starts_with("## ") => o += &format!("<h2>{}</h2>\n", inline(&l[3..])),
            _ if l.starts_with("# ") => o += &format!("<h1>{}</h1>\n", inline(&l[2..])),
            _ => o += &format!("<p>{}</p>\n", inline(l)),
        }
    }
    if !open.is_empty() { o += &format!("</{open}>"); }
    o
}
/// Lịch sử phiên bản dạng chữ thường cho ô trong thẻ Thông tin, và ngày của bản mới nhất.
fn history(md: &str, version: &str) -> (String, String) {
    let body = &md[md.find("\n## ").expect("CHANGELOG thiếu phiên bản") + 1..];
    let head = body.lines().next().unwrap().trim_start_matches("## ");
    let (v, day) = head.split_once(" - ").unwrap();
    assert_eq!(v, version, "mục đầu của CHANGELOG phải là phiên bản đang dựng");
    let mut o = String::new();
    for l in body.lines().filter(|l| !l.is_empty()) {
        if let Some(h) = l.strip_prefix("## ") {
            if !o.is_empty() { o += "\r\n"; }
            o += &h.replacen(" - ", "  •  ", 1);
        } else { o += &format!("   {l}"); }
        o += "\r\n";
    }
    (o, day.into())
}
fn texts() {
    let (out, version) = (env::var("OUT_DIR").unwrap(), env::var("CARGO_PKG_VERSION").unwrap());
    let mut heads = vec![];
    for (lang, log) in [("vi", "../CHANGELOG.md"), ("en", "../CHANGELOG.en.md")] {
        let guide = format!("../docs/huong-dan/windows.{lang}.md");
        for f in [log, &guide] { println!("cargo:rerun-if-changed={f}"); }
        let read = |f: &str| fs::read_to_string(f).unwrap_or_else(|e| panic!("{f}: {e}")).replace('\r', "");
        fs::write(format!("{out}/huong-dan.{lang}.html"), html(&read(&guide).replace("{phien_ban}", &version), lang)).unwrap();
        let md = read(log);
        let (text, day) = history(&md, &version);
        fs::write(format!("{out}/lich-su.{lang}.txt"), text).unwrap();
        println!("cargo:rustc-env=DAUKEY_DATE={day}");
        heads.push(md.lines().filter(|l| l.starts_with("## ")).map(String::from).collect::<Vec<_>>());
    }
    assert_eq!(heads[0], heads[1], "hai tệp CHANGELOG phải cùng phiên bản và thời gian");
}

fn main() {
    texts();
    // daukey.exe tự có điểm vào riêng; msvcrt chỉ dùng cho memcpy và có sẵn trên mọi bản Windows.
    // Với subsystem windows, ld mặc định tìm WinMainCRTStartup nên phải nêu rõ điểm vào.
    let x86 = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86");
    println!("cargo:rustc-link-arg-bin=daukey=-Wl,-e,{}", if x86 { "_mainCRTStartup" } else { "mainCRTStartup" });
    for a in ["-nostartfiles", "-Wl,--subsystem,windows:6.1", "-lmsvcrt", "-lgcc"] {
        println!("cargo:rustc-link-arg-bin=daukey={a}");
    }

    // Biểu tượng và manifest, nhúng bằng windres của mingw.
    println!("cargo:rerun-if-changed=daukey.rc");
    println!("cargo:rerun-if-changed=daukey.manifest");
    println!("cargo:rerun-if-changed=icons");
    let out = format!("{}/daukey.res.o", std::env::var("OUT_DIR").unwrap());
    let windres = if x86 { "i686-w64-mingw32-windres" } else { "x86_64-w64-mingw32-windres" };
    // Chương trình thử chỉ cần biểu tượng.
    let icon = format!("{}/icon.rc", std::env::var("OUT_DIR").unwrap());
    std::fs::write(&icon, "1 ICON \"icons/app.ico\"\n").unwrap();
    let icon_out = format!("{icon}.o");
    for (bin, rc, o) in [("daukey", "daukey.rc", &out), ("daukey-test", icon.as_str(), &icon_out)] {
        let ok = std::process::Command::new(windres).args([rc, "-O", "coff", "-o", o]).status();
        assert!(ok.is_ok_and(|s| s.success()), "không chạy được {windres}");
        println!("cargo:rustc-link-arg-bin={bin}={o}");
    }
}
