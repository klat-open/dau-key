# Bộ gõ TV (bản thử giai đoạn 0)

- `core/`: lõi gõ tiếng Việt (Rust, không gọi API hệ điều hành).
- `win/`: bản Windows dùng hook bàn phím và SendInput; `win/src/bin/test.rs` là công cụ gõ thử.
- `installer/`: bộ cài NSIS và kịch bản thử bằng Wine.

Chưa có giấy phép: đang chờ chọn trước khi công khai mã.

    VI_DIC=/usr/share/hunspell/vi_VN.dic cargo test -p bogo-core
    cargo build --release -p bogo-win --target x86_64-pc-windows-gnu
    makensis -DEXE=<bogo.exe> -DOUT=<setup.exe> installer/bogo.nsi
