fn main() {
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
