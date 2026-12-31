# Hướng dẫn Dấu Key cho Windows

Phiên bản {phien_ban}. Dùng cho Windows 7 trở lên.

## Bắt đầu

1. Mở `daukey.exe`. Bản portable chạy ngay, không cần cài đặt.
2. Nếu có bộ gõ khác đang chạy, Dấu Key hỏi bạn có muốn đóng nó không. Chỉ nên chạy một bộ gõ.
3. Biểu tượng cạnh đồng hồ cho biết chế độ đang dùng: **V** đỏ là tiếng Việt, **E** xanh là tiếng Anh.

| Việc cần làm | Cách làm |
| --- | --- |
| Đổi Anh/Việt | Nhấn Ctrl+Shift, hoặc bấm biểu tượng cạnh đồng hồ |
| Mở bảng điều khiển | Bấm đúp biểu tượng, hoặc mở `daukey.exe` lần nữa |
| Mở menu nhanh | Bấm chuột phải vào biểu tượng |
| Trả từ đang gõ về đúng phím đã nhấn | Ctrl+Alt |

Tệp chưa có chữ ký số nên Windows có thể cảnh báo khi mở lần đầu.

## Gõ dấu

| Tác dụng | Telex | VNI |
| --- | --- | --- |
| Sắc, huyền, hỏi, ngã, nặng | `s` `f` `r` `x` `j` | `1` `2` `3` `4` `5` |
| Xóa dấu thanh | `z` | `0` |
| â, ê, ô | `aa` `ee` `oo` | `a6` `e6` `o6` |
| ơ, ư | `ow` `uw`, hoặc `w` riêng cho ư | `o7` `u7` |
| ă | `aw` | `a8` |
| đ | `dd` | `d9` |

- Ví dụ Telex: `tieengs Vieetj` cho "tiếng Việt". Dấu có thể gõ ngay sau nguyên âm hoặc ở cuối từ.
- Gõ lại phím dấu để hủy dấu: `tesst` cho "test".
- Từ không phải tiếng Việt được trả về đúng phím đã gõ khi bạn nhấn dấu cách. Nhiều từ tiếng Anh như `different`, `office` cũng được giữ đúng.
- Muốn một từ luôn giữ nguyên, thêm nó vào ô "Giữ nguyên các từ sau" ở thẻ **Gõ chữ**.

Thẻ **Gõ chữ** còn có VIQR và các kiểu gõ khác, bảng mã, đặt dấu kiểu mới (hoà) hay kiểu cũ (hòa), tự viết hoa đầu câu.

## Gõ tắt

Ở thẻ **Gõ tắt**, nhập chữ viết tắt và nội dung rồi bấm **Thêm / Sửa**. Nội dung có thể gồm nhiều dòng.

- Gõ `vn` rồi dấu cách cho "Việt Nam". Gõ `VN` cho "VIỆT NAM".
- Nhấn Backspace ngay sau khi chữ bung ra để lấy lại chữ viết tắt. Nhấn dấu cách để giữ nó, hoặc sửa nó thành chữ viết tắt khác.
- **Nhập tệp** đọc được bảng gõ tắt của UniKey và EVKey.

## Tốc ký

Tốc ký là gõ rút gọn từng phần của chữ. Bật ở thẻ **Tốc ký**; bảng quy tắc và ô gõ thử nằm ngay trong thẻ. Ví dụ với Telex: `tilf` cho "tiền", `nguwiif` cho "người", `phuwgg` cho "phương".

## Phím tắt

Thẻ **Phím tắt** có 18 chức năng. Bấm vào một ô rồi nhấn tổ hợp mới. Hai chức năng không dùng chung được một phím.

## Cấu hình riêng cho ứng dụng

Ở thẻ **Ứng dụng**, chọn tên tệp `.exe`, đặt chế độ, kiểu gõ, bảng mã, cách gửi chữ rồi bấm **Lưu**.

- **Không can thiệp (loại trừ)**: dùng cho trò chơi. Ứng dụng nhận mọi phím, kể cả phím tắt của Dấu Key.
- **Gõ tắt cả trong ứng dụng đã loại trừ**: dùng cho cửa sổ dòng lệnh, khi bạn chỉ cần gõ tắt.
- Dấu Key tạm ngừng khi cửa sổ dùng bàn phím Nhật, Trung, Hàn. Tắt được trong thẻ này.

## Chuyển mã

Thẻ **Chuyển mã** đổi đoạn chữ, clipboard hoặc tệp `.txt`, `.rtf` giữa các bảng mã như TCVN3, VNI và Unicode. Để đổi nhanh, bôi đen chữ rồi nhấn Ctrl+Shift+F9.

## Chép cấu hình sang máy khác

Thẻ **Nhập / Xuất** ghi cài đặt, phím tắt và bảng gõ tắt vào một tệp. Mở tệp đó ở máy kia bằng nút **Nhập từ tệp**.

## Báo bản mới và quyền riêng tư

- Dấu Key không lưu và không gửi đi nội dung bạn gõ.
- Dấu Key chỉ nối mạng khi bạn bật **Tự kiểm tra bản mới** hoặc bấm **Kiểm tra ngay** ở thẻ **Thông tin**. Khi đó nó hỏi `api.github.com` danh sách bản phát hành.
- Khi có bản mới, Dấu Key chỉ báo và mở trang tải nếu bạn đồng ý. Nó không tự tải hay tự cài.

## Khi gặp sự cố

| Hiện tượng | Cách xử lý |
| --- | --- |
| Chữ bị lặp hoặc mất trong một ứng dụng | Thẻ **Ứng dụng**: đổi "Cách gửi chữ" cho ứng dụng đó sang "Hủy gợi ý tự điền trước", rồi thử "Qua clipboard" |
| Không gõ được trong ứng dụng chạy bằng quyền quản trị | Thẻ **Hệ thống**: bấm "Chạy lại với quyền quản trị" |
| Không gõ được dấu ở mọi nơi | Xem biểu tượng có phải là **V** không, và có bộ gõ khác đang chạy không |
| Từ tiếng Anh vẫn bị thêm dấu | Nhấn Ctrl+Alt, hoặc thêm từ đó vào danh sách giữ nguyên |
| Muốn quay về cài đặt gốc | Thẻ **Hệ thống**: bấm "Đặt lại mặc định". Bảng gõ tắt được giữ |

Cấu hình nằm cạnh `daukey.exe` với bản portable, hoặc trong `%APPDATA%\DauKey` với bản cài đặt.
