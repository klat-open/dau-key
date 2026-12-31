# Dấu Key 0.3.8 (bản thử)

- [Đặc tả](docs/DAC-TA.md)
- `core/`: lõi gõ tiếng Việt (Rust, không gọi API hệ điều hành).
- `win/`: bản Windows dùng hook bàn phím, SendInput và bảng điều khiển; `win/src/bin/test.rs` là công cụ gõ thử.
- `installer/`: bộ cài NSIS và kịch bản thử bằng Wine.

Giấy phép MIT.

    VI_DIC=/usr/share/hunspell/vi_VN.dic cargo test -p daukey-core
    ./build.sh
