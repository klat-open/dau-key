# Đặc tả Dấu Key

Dấu Key là bộ gõ tiếng Việt mã nguồn mở, thay cho UniKey, EVKey, GoTiengViet và Vietkey. Tài liệu này nêu sản phẩm phải làm gì và phần nào đã có.

- Cập nhật: 31/12/2026
- Giấy phép: MIT
- Tên hiển thị: Dấu Key. Tên tệp và thư mục: `DauKey`, `daukey`

Trạng thái dùng trong tài liệu:

- **Có**: đã viết và đã qua kiểm thử tự động (lõi, hoặc Windows giả lập bằng Wine).
- **Một phần**: đã viết, còn thiếu hoặc chưa kiểm thử hết.
- **Chưa**: chưa viết.

Chưa mục nào được kiểm chứng trên Windows thật.

## 1. Yêu cầu bắt buộc

| Mã | Yêu cầu | Trạng thái |
| --- | --- | --- |
| R1 | Đủ tính năng của EVKey | Một phần |
| R2 | Gõ đúng trên Excel, trình duyệt phổ biến, JetBrains, trình soạn mã, Google Docs, Microsoft Office, Adobe | Chưa kiểm chứng |
| R3 | Chạy trên Windows, macOS, Linux; x86, x64, ARM | Một phần: Windows x64 và x86 |
| R4 | Hỗ trợ nhiều phiên bản hệ điều hành nhất có thể, gồm cả Windows 7 và 8 | Một phần |
| R5 | Mỗi hệ điều hành có bản cài đặt và bản portable | Một phần: Windows |
| R6 | Mỗi bản, mỗi kiến trúc không quá 1 MB, cả tệp tải về và sau khi giải nén | Có trên Windows |
| R7 | Gõ tắt mượt mà | Có |
| R8 | Cảnh báo khi có bộ gõ khác đang chạy, cho chọn đóng an toàn | Có |
| R9 | Tùy chọn khởi động cùng hệ điều hành | Một phần: đã viết cho Windows |
| R10 | Bộ cài cho chọn mọi người dùng hoặc chỉ người dùng hiện tại | Có trên Windows |
| R11 | Biểu tượng chế độ gõ cạnh đồng hồ, bấm để đổi chế độ | Một phần: đã viết cho Windows |
| R12 | Mọi phím tắt đổi được, không trùng nhau giữa các chức năng | Có |

## 2. Nền tảng

| Hệ điều hành | Phiên bản | Kiến trúc | Trạng thái |
| --- | --- | --- | --- |
| Windows | 7, 8, 8.1, 10, 11 | x86, x64 | Bản thử; mới chạy trên Wine |
| Windows | 11 | ARM64 | Chưa |
| macOS | Phiên bản thấp nhất sẽ chốt ở giai đoạn 3 | x64, ARM64 | Chưa |
| Linux | Ubuntu, Kubuntu, CentOS Stream 9 và 10 | x64, ARM64 | Chưa |

Bản Windows không dùng thư viện chuẩn của Rust, vì thư viện đó đòi Windows 10. Tệp chạy chỉ dùng các DLL có sẵn từ Windows 7: `user32`, `kernel32`, `gdi32`, `shell32`, `advapi32`, `msvcrt`.

## 3. Kiến trúc

```
phím ──> lớp hệ điều hành ──> lõi (core) ──> Action ──> cách đưa chữ ──> ứng dụng
                                                            ▲
                                                  hồ sơ ứng dụng
```

| Thành phần | Thư mục | Nhiệm vụ |
| --- | --- | --- |
| Lõi | `core/` | Kiểu gõ, bỏ dấu, chính tả, gõ tắt, quy tắc phím tắt. Không gọi API hệ điều hành |
| Windows | `win/` | Hook bàn phím, đưa chữ, biểu tượng, cửa sổ phím tắt, phát hiện bộ gõ khác |
| Công cụ gõ thử | `win/src/bin/test.rs` | Gõ văn bản mẫu vào ứng dụng rồi đếm ký tự sai |
| Bộ cài | `installer/` | Kịch bản NSIS và kịch bản kiểm thử |

### 3.1 Giao tiếp với lõi

Lớp hệ điều hành gọi bốn hàm và áp dụng kết quả.

| Hàm | Khi nào gọi |
| --- | --- |
| `key(c)` | Chữ hoặc số |
| `word_break(undoable)` | Dấu cách, Enter, Tab, dấu câu |
| `backspace()` | Phím Backspace |
| `reset()` | Bấm chuột, đổi cửa sổ, phím mũi tên, tổ hợp có Ctrl, Alt, Win |

Kết quả là một trong hai loại:

- `Pass`: để phím gốc đi tới ứng dụng.
- `Replace { del, ins }`: giữ phím gốc lại, xóa `del` ký tự, chèn `ins`. Với phím ngắt từ, lớp hệ điều hành gửi lại phím đó sau khi chèn.

Bất biến: sau mỗi phím, chữ lõi đang nhớ phải trùng với phần cuối của chữ trong ứng dụng.

## 4. Quy tắc gõ

### 4.1 Kiểu gõ

| Tác dụng | Telex | VNI |
| --- | --- | --- |
| Sắc, huyền, hỏi, ngã, nặng | `s` `f` `r` `x` `j` | `1` `2` `3` `4` `5` |
| Xóa dấu thanh | `z` | `0` |
| â, ê, ô | `aa` `ee` `oo` | `a6` `e6` `o6` |
| ơ, ư | `ow` `uw`, hoặc `w` đứng riêng cho ư | `o7` `u7` |
| ă | `aw` | `a8` |
| đ | `dd` | `d9` |

VIQR, Simple Telex và kiểu gõ tự định nghĩa: chưa có.

### 4.2 Bỏ dấu

1. Dấu được gõ ở bất kỳ vị trí nào trong từ, miễn là từ vẫn là âm tiết tiếng Việt hợp lệ hoặc đang gõ dở.
2. Dấu thanh đặt trên nguyên âm có dấu mũ, móc hoặc trăng, nếu có. Với "ươ" là chữ "ơ".
3. Nếu không có nguyên âm đó: từ có phụ âm cuối thì đặt ở nguyên âm thứ hai; cụm ba nguyên âm thì đặt ở giữa; còn lại đặt ở nguyên âm đầu.
4. Kiểu mới đặt "hoà", "thuý". Kiểu cũ đặt "hòa", "thúy" và là mặc định.
5. "qu" và "gi" được tính là phụ âm đầu khi có nguyên âm theo sau.
6. "ưo" hoặc "uơ" có chữ theo sau thì tự thành "ươ".
7. Gõ lại phím dấu lần nữa thì hủy dấu, và phần còn lại của từ được giữ nguyên văn. Ví dụ `tesst` cho "test", `xooong` cho "xoong".

### 4.3 Khôi phục từ sai

Khi kết thúc từ, nếu từ không phải âm tiết tiếng Việt thì trả lại đúng các phím đã gõ. Ví dụ `text` giữ là "text", `windows` giữ là "windows". Từ không có nguyên âm như "đc", "đt" không bị khôi phục.

Giới hạn đã biết: một từ tiếng Anh tình cờ thành âm tiết hợp lệ vẫn bị đổi. Ví dụ `test` cho "tét".

## 5. Gõ tắt

Bảng gõ tắt nằm trong `gotat.txt`, mỗi dòng `viết tắt=nội dung` hoặc `viết tắt:nội dung`. Dòng bắt đầu bằng `;` hoặc `#` là chú thích; `\n` trong nội dung là xuống dòng.

1. Chữ bung ra khi gõ dấu cách, Enter, Tab hoặc dấu câu. Phím đó được gửi sau khi chữ đã thay xong, trong cùng một lần gửi.
2. `vn`, `Vn`, `VN` cho ra nguyên văn, hoa chữ đầu, hoa toàn bộ.
3. Backspace ngay sau khi bung sẽ trả lại chữ viết tắt. Không áp dụng khi phím ngắt là Enter hoặc Tab.
4. Gõ tắt vẫn hoạt động khi tắt tiếng Việt.
5. Gõ tắt phụ âm là tùy chọn riêng, mặc định tắt: `cc`→ch, `gg`→gi, `kk`→kh, `nn`→ng, `pp`→ph, `qq`→qu, `tt`→th.

Mục tiêu: tra bảng 10.000 mục dưới 1 ms (chưa đo). Cửa sổ sửa bảng, nhập bảng của UniKey và EVKey, gõ tắt theo ứng dụng: chưa có.

## 6. Đưa chữ vào ứng dụng trên Windows

| Cách | Dùng khi | Trạng thái |
| --- | --- | --- |
| Gửi gộp: phím xóa và chữ mới trong một lần `SendInput` | Mặc định | Có |
| Hủy gợi ý: chèn ký tự tạm U+202F để bỏ phần gợi ý đang bôi đen, rồi xóa cả ký tự tạm | Ứng dụng có tự điền, như Excel và trình duyệt | Có |
| TSF | Ứng dụng quyền Admin, ứng dụng không nhận phím giả lập | Chưa |
| Clipboard | Nội dung dài | Chưa |

Quy tắc:

- Phím do Dấu Key gửi được đánh dấu để hook bỏ qua.
- Hook chỉ chạy lõi và gửi phím. Ghi tệp, mở cửa sổ và đổi chế độ chạy ngoài hook.
- Hook được cài lại mỗi 30 giây, vì Windows có thể gỡ hook mà không báo.

Danh sách ứng dụng dùng cách hủy gợi ý nằm ở khóa `ung_dung_goi_y`. Mặc định: Excel, Chrome, Edge, Brave, Firefox, Opera, Vivaldi, Cốc Cốc.

## 7. Giao diện

### 7.1 Biểu tượng cạnh đồng hồ

- Hình phím bàn phím: "V" trắng với dấu sắc vàng trên nền đỏ là tiếng Việt, "E" trắng trên nền xanh là tiếng Anh.
- Biểu tượng ứng dụng là phím đỏ có chữ "ấ". Nguồn vẽ: `win/icons/make.py`.
- Có cỡ 16, 20, 24 và 32 điểm ảnh, chọn theo độ phân giải màn hình.
- Tự hiện lại khi Explorer khởi động lại.
- Bấm chuột trái: đổi Anh/Việt. Bấm chuột phải: mở menu.
- Menu gồm: gõ tiếng Việt, Telex, VNI, gõ tắt, gõ tắt phụ âm, sửa bảng gõ tắt, phím tắt, nạp lại cấu hình, đặt dấu kiểu mới, khởi động cùng Windows, thoát.

### 7.2 Phím tắt

| Chức năng | Mặc định | Khóa cấu hình |
| --- | --- | --- |
| Chuyển Anh/Việt | Ctrl+Shift | `phim_anh_viet` |
| Chuyển Telex/VNI | Chưa đặt | `phim_kieu_go` |
| Bật/tắt gõ tắt | Chưa đặt | `phim_go_tat` |
| Bật/tắt bộ gõ cho ứng dụng đang mở | Chưa đặt | `phim_loai_tru` |
| Mở bảng gõ tắt | Chưa đặt | `phim_sua_go_tat` |

1. Phím đang dùng cho chức năng khác thì bị từ chối, kèm tên chức năng đó.
2. Phím tắt phải có Ctrl, Alt hoặc Win, hoặc là F1 đến F12. Tổ hợp chỉ gồm phím bổ trợ phải có ít nhất hai phím.
3. Tổ hợp chỉ gồm phím bổ trợ kích hoạt khi nhả phím, và chỉ khi chưa bấm phím hay chuột nào khác. Vì vậy Ctrl+Shift+T không làm đổi chế độ gõ.
4. Nếu tệp cấu hình bị sửa tay thành trùng, chức năng đứng trước giữ phím.

### 7.3 Bộ gõ khác đang chạy

Khi khởi động, Dấu Key tìm UniKey, EVKey, OpenKey, GoTiengViet, Vietkey, WinVNKey và Ngó Sen theo tên tệp chạy. Danh sách tên tệp cần đối chiếu với bản thật của từng bộ gõ.

1. Hiện bảng cảnh báo với ba lựa chọn: đóng các bộ gõ đó, giữ nguyên và tiếp tục, hoặc thoát Dấu Key.
2. Khi đóng: gửi `WM_CLOSE`, chờ 1,5 giây, rồi `WM_QUIT`, chờ thêm 1,5 giây.
3. Chỉ buộc dừng khi người dùng đồng ý lần nữa.
4. Nếu Windows không cho phép, hướng dẫn người dùng tự thoát bộ gõ kia.

## 8. Cấu hình

| Bản | Vị trí |
| --- | --- |
| Portable | Cùng thư mục với `daukey.exe` |
| Cài đặt | `%APPDATA%\DauKey`, riêng cho từng người dùng |

| Khóa trong `daukey.ini` | Giá trị | Mặc định |
| --- | --- | --- |
| `kieu_go` | `telex`, `vni` | `telex` |
| `tieng_viet` | 0, 1 | 1 |
| `dau_kieu_moi` | 0, 1 | 0 |
| `khoi_phuc_tu_sai` | 0, 1 | 1 |
| `go_tat` | 0, 1 | 1 |
| `go_tat_phu_am` | 0, 1 | 0 |
| `ung_dung_goi_y` | Tên tệp chạy, cách nhau bằng dấu cách | Xem mục 6 |
| `ung_dung_loai_tru` | Tên tệp chạy, cách nhau bằng dấu cách | Trống |

Tệp cấu hình được ghi ra tệp tạm rồi thay thế, để mất điện giữa chừng không làm hỏng tệp cũ.

## 9. Bản cài đặt và portable

- Bản portable: một tệp `DauKey-portable-x64.exe` mở là chạy, không cần quyền Admin. Cấu hình và bảng gõ tắt được tạo cùng thư mục.
- Tệp zip chứa cùng chương trình, kèm hướng dẫn và giấy phép.
- Bộ cài: chọn "mọi người dùng" hoặc "chỉ tôi", chọn khởi động cùng Windows, có gỡ cài đặt.
- Gỡ cài đặt giữ lại cấu hình và bảng gõ tắt của người dùng.
- `build.sh` dừng với lỗi nếu có tệp vượt 1 MB.

| Tệp | x64 | x86 |
| --- | --- | --- |
| `daukey.exe` | 124 KB | 127 KB |
| Portable (zip) | 59 KB | 64 KB |
| Bộ cài | 201 KB | 206 KB |
| Sau khi cài | 251 KB | 254 KB |

Các tệp chưa ký số nên Windows có thể cảnh báo khi mở lần đầu.

## 10. Bảo mật và riêng tư

1. Không ghi lại phím hay nội dung người dùng gõ.
2. Tiến trình gõ không nối mạng. Nếu có tự cập nhật, việc đó chạy ở tiến trình khác.
3. Báo cáo lỗi chỉ gồm tên ứng dụng, phiên bản và cách đưa chữ.
4. Không tự buộc dừng chương trình khác khi chưa được đồng ý.

## 11. Kiểm thử

| Tầng | Nội dung | Kết quả ngày 31/12/2026 |
| --- | --- | --- |
| Lõi | 8 nhóm, gồm từ điển hunspell hơn 6.600 mục với ba thứ tự gõ dấu và 20.000 chuỗi phím ngẫu nhiên | Đạt; phần từ điển sai dưới 1%, chủ yếu là từ có "oo" cần gõ `ooo` |
| Ứng dụng giả lập | Wine, x64 và x86: ô chữ thường, ô có tự điền, Notepad, đổi chế độ bằng Ctrl+Shift | Sai 0 trên 253 ký tự ở mỗi lần gõ |
| Bộ cài | Wine: cài và gỡ ở cả hai chế độ | Đạt, không còn tệp trong thư mục cài |
| Ứng dụng thật | Excel, Chrome, Google Docs, IntelliJ, VS Code, Word, Photoshop trên Windows 11 | Chưa chạy |
| Linux | Ubuntu và bản phân phối khác trên máy ảo VMware | Để sau |

Điều kiện phát hành 1.0: không sai ký tự nào trong 10.000 từ mẫu, trên từng ứng dụng ưu tiên.

```
VI_DIC=/usr/share/hunspell/vi_VN.dic cargo test -p daukey-core
./build.sh
installer/wine-test.sh x64 11
```

## 12. Lộ trình

| Giai đoạn | Nội dung | Điều kiện để đi tiếp |
| --- | --- | --- |
| 0. Đo thử | Lõi, bản thử hook và TSF, công cụ gõ thử | Có bảng số ký tự sai trên ứng dụng thật, chốt cách đưa chữ mặc định |
| 1. Windows alpha | VIQR, bảng mã TCVN3 và VNI, cửa sổ gõ tắt, hồ sơ ứng dụng | Dùng hằng ngày thay EVKey được |
| 2. Windows beta | Đủ tính năng EVKey, TSF, ARM64, ký số | Đạt mục tiêu trên mọi ứng dụng Windows ưu tiên |
| 3. macOS | Event tap, InputMethodKit, bản universal | Đạt mục tiêu trên Office, trình duyệt, JetBrains, Adobe |
| 4. Linux | IBus, Fcitx5, gói deb, rpm, tar.gz | Đạt mục tiêu trên Ubuntu, Kubuntu, CentOS Stream |
| 5. Bản 1.0 | Tự cập nhật, tài liệu | Không còn lỗi mất chữ đã biết |

## 13. Việc còn mở

- Kết quả gõ thử trên Windows 11 thật.
- Chạy thử trên Windows 7 và 8.
- Phiên bản macOS thấp nhất.
- Đối chiếu tính năng với cửa sổ cài đặt của bản EVKey mới nhất.
