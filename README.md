# Dấu Key (bản thử giai đoạn 0)

- [Đặc tả](docs/DAC-TA.md)
- `core/`: lõi gõ tiếng Việt (Rust, không gọi API hệ điều hành).
- `win/`: bản Windows dùng hook bàn phím và SendInput; `win/src/bin/test.rs` là công cụ gõ thử.
- `installer/`: bộ cài NSIS và kịch bản thử bằng Wine.

Giấy phép MIT.

    VI_DIC=/usr/share/hunspell/vi_VN.dic cargo test -p daukey-core
    ./build.sh
