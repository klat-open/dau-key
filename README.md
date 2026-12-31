# Dấu Key

Bộ gõ tiếng Việt mã nguồn mở cho Windows 7 trở lên, x64 và x86. Phiên bản 0.3.9, đang là bản thử.

- Telex, VNI, VIQR và kiểu gõ tự định nghĩa; 12 bảng mã; công cụ chuyển mã.
- Gõ tắt nhiều dòng, đọc được bảng gõ tắt của UniKey và EVKey; tốc ký.
- Giữ đúng từ tiếng Anh khi gõ Telex.
- Cấu hình riêng cho từng ứng dụng.
- Một tệp chạy dưới 1 MB, không cần cài đặt. Có cả bộ cài.

## Tài liệu

- [Hướng dẫn sử dụng](docs/huong-dan/README.md) ([English](docs/huong-dan/windows.en.md))
- [Lịch sử phiên bản](CHANGELOG.md) ([English](CHANGELOG.en.md))
- [Đặc tả](docs/DAC-TA.md)

## Quyền riêng tư

- Dấu Key không lưu và không gửi đi nội dung bạn gõ. Từ đang gõ và từ vừa gõ chỉ nằm trong bộ nhớ.
- Dấu Key không có quảng cáo hay thống kê sử dụng.
- Kết nối mạng duy nhất là kiểm tra bản mới, mặc định tắt. Khi bạn bật hoặc bấm "Kiểm tra ngay", một tiến trình riêng hỏi `api.github.com` danh sách bản phát hành. Nó không gửi thông tin về bạn hay máy của bạn; GitHub thấy địa chỉ IP như khi bạn mở một trang web.
- Dấu Key không tự tải hay tự cài bản mới.
- Dấu Key ghi các tệp sau vào thư mục cấu hình: `daukey.ini`, bảng gõ tắt và `truoc-khi-nhap.txt` (cấu hình cũ, tạo khi bạn nhập cấu hình). Trang hướng dẫn được ghi vào thư mục tạm khi bạn mở nó.

Đoạn mã dùng mạng: [`win/src/update.rs`](win/src/update.rs). Đoạn mã nhận phím: [`win/src/typing.rs`](win/src/typing.rs).

## Mã nguồn

- `core/`: lõi gõ tiếng Việt (Rust, không gọi API hệ điều hành).
- `win/`: bản Windows dùng hook bàn phím, SendInput và bảng điều khiển; `win/src/bin/test.rs` là công cụ gõ thử.
- `installer/`: bộ cài NSIS và kịch bản thử bằng Wine.

Cần Rust, mingw-w64 và NSIS:

    VI_DIC=/usr/share/hunspell/vi_VN.dic cargo test -p daukey-core
    ./build.sh

Phát hành:

1. Thêm mục mới vào đầu hai tệp CHANGELOG, đổi phiên bản trong `win/Cargo.toml`, `win/daukey.rc`, `README.md` và `installer/HUONG-DAN.txt`, rồi commit và đẩy `main`.
2. Tạo thẻ `v1.2.3`, hoặc `v1.2.3-beta.4`: đẩy bằng git, hoặc tạo bản phát hành ở trang Releases mà không cần kèm tệp. GitHub Actions ([phat-hanh.yml](.github/workflows/phat-hanh.yml)) tự thử lõi, dựng và đăng **dạng beta**.
3. Khi đã thử trên máy thật, sửa bản đó trên GitHub và bỏ chọn "Set as a pre-release" để thành bản chính thức. Chỉ làm vậy với thẻ dạng `v1.2.3`.

## Giấy phép

[MIT](LICENSE). Danh sách từ tiếng Anh lọc từ SCOWL, xem [THIRD-PARTY.txt](THIRD-PARTY.txt).
