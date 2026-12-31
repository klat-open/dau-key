fn main() {
    // daukey.exe tự có điểm vào riêng; msvcrt chỉ dùng cho memcpy và có sẵn trên mọi bản Windows.
    // Với subsystem windows, ld mặc định tìm WinMainCRTStartup nên phải nêu rõ điểm vào.
    let x86 = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86");
    println!("cargo:rustc-link-arg-bin=daukey=-Wl,-e,{}", if x86 { "_mainCRTStartup" } else { "mainCRTStartup" });
    for a in ["-nostartfiles", "-Wl,--subsystem,windows:6.1", "-lmsvcrt", "-lgcc"] {
        println!("cargo:rustc-link-arg-bin=daukey={a}");
    }
}
