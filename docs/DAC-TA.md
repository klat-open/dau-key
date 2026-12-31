# Đặc tả Dấu Key

Dấu Key là bộ gõ tiếng Việt mã nguồn mở, thay cho UniKey, EVKey, Ngó Sen, GoTiengViet và VietKey. Tài liệu này nêu sản phẩm phải làm gì và phần nào đã có.

- Cập nhật: 31/12/2026
- Giấy phép: MIT
- Tên hiển thị: Dấu Key. Tên tệp và thư mục: `DauKey`, `daukey`

Trạng thái dùng trong tài liệu:

- **Có**: đã viết và đã qua kiểm thử tự động (lõi, hoặc Windows giả lập bằng Wine).
- **Một phần**: đã viết, còn thiếu hoặc chưa kiểm thử hết.
- **Chưa**: chưa viết.

Người dùng đã chạy bản thử đầu tiên trên Windows 11 và thấy "bước đầu ổn". Các tính năng từ 0.1.0 trở đi chưa được kiểm chứng trên Windows thật.

## 1. Yêu cầu bắt buộc

| Mã | Yêu cầu | Trạng thái |
| --- | --- | --- |
| R1 | Tổng hợp đủ tính năng của UniKey, EVKey, Ngó Sen, GoTiengViet và VietKey, gồm cả tốc ký | Một phần, xem mục 14 |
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
| R13 | Có cửa sổ bảng điều khiển để tùy chỉnh | Có trên Windows |

## 2. Nền tảng

| Hệ điều hành | Phiên bản | Kiến trúc | Trạng thái |
| --- | --- | --- | --- |
| Windows | 7, 8, 8.1, 10, 11 | x86, x64 | Bản thử; mới chạy trên Wine |
| Windows | 11 | ARM64 | Chưa |
| macOS | Phiên bản thấp nhất sẽ chốt ở giai đoạn 3 | x64, ARM64 | Chưa |
| Linux | Ubuntu, Kubuntu, CentOS Stream 9 và 10 | x64, ARM64 | Chưa |

Bản Windows không dùng thư viện chuẩn của Rust, vì thư viện đó đòi Windows 10. Tệp chạy chỉ dùng các DLL có sẵn từ Windows 7: `user32`, `kernel32`, `gdi32`, `shell32`, `advapi32`, `comctl32`, `comdlg32`, `msvcrt`.

## 3. Kiến trúc

```
phím ──> lớp hệ điều hành ──> lõi (core) ──> Action ──> cách đưa chữ ──> ứng dụng
                                                            ▲
                                                  hồ sơ ứng dụng
```

| Thành phần | Thư mục | Nhiệm vụ |
| --- | --- | --- |
| Lõi | `core/` | Kiểu gõ, bỏ dấu, chính tả, gõ tắt, tốc ký, bảng mã, chuyển mã, quy tắc phím tắt. Không gọi API hệ điều hành |
| Windows | `win/` | Hook bàn phím, đưa chữ, biểu tượng, bảng điều khiển, chuyển mã vùng chọn, phát hiện bộ gõ khác |
| Công cụ gõ thử | `win/src/bin/test.rs` | Gõ văn bản mẫu vào ứng dụng rồi đếm ký tự sai |
| Bộ cài | `installer/` | Kịch bản NSIS và kịch bản kiểm thử |

### 3.1 Giao tiếp với lõi

Lớp hệ điều hành gọi các hàm sau và áp dụng kết quả.

| Hàm | Khi nào gọi |
| --- | --- |
| `key(c)` | Chữ hoặc số |
| `punct(c)` | Dấu câu. Nếu kiểu gõ không dùng phím này, gọi tiếp `word_break` |
| `word_break(c)` | Dấu cách, Enter, Tab, dấu câu |
| `backspace()` | Phím Backspace |
| `restore_raw()` | Phím tắt "trả từ về phím đã gõ" |
| `reset()` | Bấm chuột, đổi cửa sổ, phím mũi tên, tổ hợp có Ctrl, Alt, Win |

Kết quả là một trong hai loại:

- `Pass`: để phím gốc đi tới ứng dụng.
- `Replace { del, ins }`: giữ phím gốc lại, xóa `del` ký tự, chèn `ins`. Với phím ngắt từ, lớp hệ điều hành gửi lại phím đó sau khi chèn.

Bất biến: sau mỗi phím, chữ lõi đang nhớ, sau khi mã hóa theo bảng mã đang chọn, phải trùng với phần cuối của chữ trong ứng dụng.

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

Có tám kiểu gõ: Telex, Telex đơn giản (`w` không đứng riêng thành ư), VNI, VIQR, Telex + VNI, Telex + VNI + VIQR, Microsoft / TCVN 6064 và Tự định nghĩa.

Kiểu tự định nghĩa gán phím cho 22 tác dụng. Một phím chỉ có một tác dụng; một tác dụng có thể có nhiều phím.

Với VIQR, dấu `\` giữ nguyên phím sau nó, ví dụ `ban\.` cho "ban.".

### 4.2 Bỏ dấu

1. Dấu được gõ ở bất kỳ vị trí nào trong từ, miễn là từ vẫn là âm tiết tiếng Việt hợp lệ hoặc đang gõ dở.
2. Dấu thanh đặt trên nguyên âm có dấu mũ, móc hoặc trăng, nếu có. Với "ươ" là chữ "ơ".
3. Nếu không có nguyên âm đó: từ có phụ âm cuối thì đặt ở nguyên âm thứ hai; cụm ba nguyên âm thì đặt ở giữa; còn lại đặt ở nguyên âm đầu.
4. Kiểu mới đặt dấu trên âm chính: "hoà", "khoẻ", "thuý". Đây là mặc định, theo Điều 8 của Quyết định 1989/QĐ-BGDĐT năm 2018 về chính tả trong sách giáo khoa. Kiểu cũ đặt "hòa", "khỏe", "thúy". Hai kiểu chỉ khác nhau ở các vần oa, oe, uy không có phụ âm cuối.
5. "qu" và "gi" được tính là phụ âm đầu khi có nguyên âm theo sau.
6. "ưo" hoặc "uơ" có chữ theo sau thì tự thành "ươ".
7. Gõ lại phím dấu lần nữa thì hủy dấu, và phần còn lại của từ được giữ nguyên văn. Ví dụ `tesst` cho "test", `xooong` cho "xoong".

### 4.3 Khôi phục từ sai

Khi kết thúc từ, nếu từ không phải âm tiết tiếng Việt thì trả lại đúng các phím đã gõ. Ví dụ `text` giữ là "text", `windows` giữ là "windows". Từ không có nguyên âm như "đc", "đt" không bị khôi phục.

Một số từ tiếng Anh tình cờ thành âm tiết hợp lệ, ví dụ `test` cho "tét". Các từ này nằm trong danh sách giữ nguyên, có sẵn 196 từ và sửa được trong bảng điều khiển. Những từ trùng với chữ Việt hay dùng (`his`, `list`, `nest`) không có trong danh sách mặc định.

Danh sách từ tiếng Anh có sẵn (`win/src/en.txt`, hơn 3.400 từ) giữ đúng các từ mà Telex làm mất chữ hoặc làm hỏng, ví dụ `different`, `office`, `message`, `reference`. Khi kết thúc từ, chữ được trả về đúng phím đã gõ nếu từ có trong danh sách và một trong hai điều sau đúng:

1. Chữ đang hiện không phải âm tiết tiếng Việt.
2. Từ có hai phím dấu thanh khác nhau, cách nhau, ví dụ `refer`, `virus`.

Cách gõ quen tay được giữ: `off` vẫn cho "of", `cars` vẫn cho "cá". Trong 20.000 từ tiếng Anh thông dụng, số từ sai giảm từ 1.233 còn 536; phần còn lại chủ yếu trùng với âm tiết tiếng Việt, như `see` cho "sê". Danh sách lọc từ SCOWL, giấy phép trong `THIRD-PARTY.txt`. Tắt bằng `giu_tieng_anh`.

Phím "trả từ về phím đã gõ" (mặc định Ctrl+Alt) đổi ngay từ đang gõ về đúng các phím đã nhấn.

### 4.4 Tùy chọn khác

| Tùy chọn | Mặc định | Ví dụ |
| --- | --- | --- |
| Kiểm tra chính tả khi bỏ dấu | Bật | Tắt thì mọi từ có nguyên âm đều bỏ dấu được |
| Gõ dấu ở vị trí bất kỳ | Bật | Tắt thì dấu mũ, móc phải gõ ngay sau chữ |
| Phím `[` `]` thành ơ, ư | Tắt | `t]f` cho "từ" |
| Chấp nhận f, j, w, z và cụm phụ âm trong tên riêng | Tắt | `kroong` cho "krông" |
| Tự viết hoa đầu câu | Tắt | |
| Hai dấu cách thành dấu chấm | Tắt | |
| Sửa hỏi, ngã khi chắc chắn | Tắt | `nhuwngr` cho "những" |
| Phát tiếng bíp khi từ có dấu sai chính tả | Tắt | |

Sửa hỏi ngã dùng danh sách âm tiết không có trong tiếng Việt, do dự án tự soạn (`core/src/lists.rs`). Âm tiết có cả hai cách viết, như "nghỉ" và "nghĩ", được giữ nguyên.

Xóa dấu cách ngay sau một từ thì gõ tiếp được từ đó: `vieet`, dấu cách, Backspace, `j` cho "việt".

### 4.5 Tốc ký

Tốc ký là gõ rút gọn từng phần của âm tiết theo quy tắc, chữ đầy đủ hiện ra ngay. Nó khác gõ tắt, vốn tra từng chữ viết tắt trong bảng.

Quy tắc dựa trên bài ["Tốc ký chữ Việt" của Trần Tư Bình](https://chuvietnhanh.sourceforge.net/TocKyChuViet_%5BBaiCoThemHinhBang%5D.pdf). GoTiengViet có một phần các quy tắc này; bài trên được tích hợp đủ trong WinVNKey. Trong tài liệu đọc được về UniKey, EVKey và VietKey không thấy tính năng cùng loại.

| Phần | Quy tắc |
| --- | --- |
| Phụ âm đầu | `f` ph, `j` gi, `z` d, `k` kh, `q` qu, `w` qu; `g` `ng` `c` trước e, ê, i thành gh, ngh, k |
| Phụ âm cuối | `g` ng, `h` nh, `k` ch |
| Vần c, ch, p, t | Tự có dấu sắc nếu chưa gõ dấu |
| Nguyên âm ghép | ă thay oă, â thay uâ, e thay oe, i thay iê/yê, o thay oa, ơ thay uơ, u thay uô, ư thay ươ, y thay uyê |

Vần ghép có hai cách gõ chữ cuối:

| Chữ cuối | Mã một phím | Gõ đôi | Ví dụ |
| --- | --- | --- | --- |
| t, n, m | `d`, `l`, `v` | | `tilf` tiền, `luwdj` lượt, `buwv` bươm |
| p | `f` (VNI) | `pp` | `ngippj` nghiệp |
| c | `s` (VNI) | `cc` | `ticc` tiếc |
| ng | `z` (VNI) | `gg` | `phuwgg` phương |
| i, y | `j` (VNI) | `ii`, `yy` | `nguwiif` người, `layy` loay |
| o, u | `w` (VNI) | `uu` | `nhiuuf` nhiều |

Mã `f` `s` `z` `j` `w` chỉ dùng được ở kiểu gõ không lấy các phím này làm dấu, như VNI. Cách gõ đôi là bổ sung của Dấu Key để dùng với Telex.

Khác với bài gốc: `d` vẫn là d (không thay đ), "i" không thay "y", và vần uây phải gõ `aayy` hoặc `a6j` vì "ây" cũng là một vần.

Khi bật tốc ký, nhiều từ tiếng Anh ngắn thành chữ Việt (`mid` thành "miết"), nên tính năng này mặc định tắt và có phím tắt để bật nhanh. Có thể chỉ bật riêng phụ âm đầu, phụ âm cuối hoặc tự thêm dấu sắc.

### 4.6 Bảng mã

Gõ thẳng và chuyển đổi được mười hai bảng mã: Unicode, Unicode tổ hợp (CP 1258), TCVN3 (ABC), VNI Windows, VIQR, VISCII, UTF-8 Literal, NCR thập phân, NCR thập lục phân, chuỗi C, VPS, Vietware X.

TCVN3 dùng chung mã cho chữ hoa và chữ thường có dấu thanh, nên "Ờ" chuyển sang rồi chuyển về sẽ thành "ờ". Đây là giới hạn của bảng mã.

VPS đã đối chiếu khớp giữa hai nguồn độc lập. Vietware X chỉ có một nguồn, nên cần thử với tài liệu thật.

Chuyển tệp .rtf và chuyển vùng chọn hoặc clipboard có định dạng thì giữ nguyên định dạng. Khi chuyển sang Unicode, phông `.Vn…`, `VNI-…`, `VPS…` được thay bằng Times New Roman, Arial hoặc Courier New. Nếu tài liệu trộn phông cũ với phông Unicode, chỉ phần dùng phông cũ được đổi. Phông `.Vn…H` được chuyển thành chữ hoa.

## 5. Gõ tắt

Bảng gõ tắt nằm trong `gotat.txt`, sửa trong bảng điều khiển hoặc bằng tay. Mỗi dòng `viết tắt=nội dung` hoặc `viết tắt:nội dung`. Trong bảng điều khiển, nội dung soạn được bằng nhiều dòng: nhấn Enter để xuống dòng. Trong tệp, mỗi mục nằm trên một dòng: `\n` là xuống dòng, `\\n` là đúng hai ký tự `\n`. Nhập được tệp gõ tắt dạng `viết tắt:nội dung` của UniKey và `viết tắt||nội dung` của EVKey; dấu ngăn cách đứng trước được dùng. Tệp `vknt.aut` của VietKey chưa đọc được.

1. Chữ bung ra khi gõ dấu cách, Enter, Tab hoặc dấu câu. Phím đó được gửi sau khi chữ đã thay xong, trong cùng một lần gửi.
2. `vn`, `Vn`, `VN` cho ra nguyên văn, hoa chữ đầu, hoa toàn bộ. Tắt được.
3. Backspace ngay sau khi bung sẽ trả lại chữ viết tắt. Không áp dụng khi phím ngắt là Enter hoặc Tab. Gõ dấu cách ngay thì giữ nguyên chữ viết tắt; sửa chữ viết tắt (`bbm` thành `bbh`) thì nó lại được bung.
4. Gõ tắt hoạt động cả khi tắt tiếng Việt. Tắt được.
5. Chữ viết tắt được chứa dấu câu, ví dụ `n/c`, `#dc`, trừ dấu cách, `=`, `:` và `||`.
6. Gõ đôi phụ âm là tùy chọn riêng, mặc định tắt: `cc`→ch, `gg`→gi, `kk`→kh, `nn`→ng, `pp`→ph, `qq`→qu, `tt`→th.

7. Hai bảng có sẵn, mặc định tắt: viết tắt khi nhắn tin (`dc`, `ntn`) và ký hiệu theo tên LaTeX (`\alpha` thành α). Mục trùng trong bảng của người dùng được ưu tiên.
8. Đổi được sang tệp gõ tắt khác trong bảng điều khiển.

9. Xuống dòng được gửi như phím Enter, nên ứng dụng trò chuyện có thể gửi tin ngay ở dòng đầu, còn Excel chuyển sang ô dưới. Với ứng dụng đó, chọn "Qua clipboard" ở mục 6.1 để dán cả đoạn một lần.

Mục tiêu: tra bảng 10.000 mục dưới 1 ms (chưa đo). Gõ tắt riêng theo ứng dụng: chưa có.

## 6. Đưa chữ vào ứng dụng trên Windows

| Cách | Dùng khi | Trạng thái |
| --- | --- | --- |
| Gửi gộp: phím xóa và chữ mới trong một lần `SendInput` | Mặc định | Có |
| Hủy gợi ý: chèn ký tự tạm U+202F để bỏ phần gợi ý đang bôi đen, rồi xóa cả ký tự tạm | Ứng dụng có tự điền, như Excel và trình duyệt | Có |
| TSF | Ứng dụng quyền Admin, ứng dụng không nhận phím giả lập | Chưa |
| Clipboard | Tùy chọn, cho ứng dụng không nhận chữ gửi trực tiếp. Bỏ qua khi clipboard đang giữ ảnh hoặc tệp | Có |

Quy tắc:

- Phím do Dấu Key gửi được đánh dấu để hook bỏ qua.
- Windows bắt mọi phím của cả máy chờ hook trả lời, nên hook nằm trên một luồng riêng, ưu tiên cao nhất (`win/src/typing.rs`). Luồng này chỉ chạy lõi và gửi phím; đọc ghi tệp, vẽ và mở cửa sổ do luồng giao diện làm.
- Không dùng hook chuột. Bấm chuột được nhận qua Raw Input: Windows gửi tin rồi đi tiếp, không chờ Dấu Key.
- Độ trễ phím và chuột mà Dấu Key gây ra cho cả hệ thống không được quá 16 ms, kể cả lúc mở ứng dụng, mở bảng điều khiển và đổi nền. Đo bằng `daukey-test do-tre`.
- Hook được cài lại mỗi 30 giây, vì Windows có thể gỡ hook mà không báo.

### 6.1 Cấu hình riêng cho từng ứng dụng

Mỗi ứng dụng, nhận theo tên tệp chạy, có bốn lựa chọn. Lựa chọn để "Theo chung" thì dùng cài đặt chung.

| Lựa chọn | Giá trị |
| --- | --- |
| Anh/Việt | Mở ra là tiếng Việt, mở ra là tiếng Anh, không can thiệp (loại trừ) |
| Kiểu gõ | Một trong tám kiểu gõ |
| Bảng mã | Một trong mười hai bảng mã |
| Cách gửi chữ | Gửi thẳng, hủy gợi ý trước, qua clipboard |

1. Có quy tắc Anh/Việt riêng thì đổi chế độ trong ứng dụng đó không ảnh hưởng tới ứng dụng khác. Chế độ vừa đổi được nhớ đến khi thoát Dấu Key.
2. Biểu tượng cạnh đồng hồ cho biết chế độ của ứng dụng đang mở.
3. Mặc định có sẵn quy tắc hủy gợi ý cho Excel, Chrome, Edge, Brave, Firefox, Opera, Vivaldi, Cốc Cốc.
4. Ứng dụng Windows Store được nhận theo tiến trình bên trong khung `applicationframehost.exe`.
5. Ứng dụng đã loại trừ nhận mọi phím tắt của Dấu Key, trừ phím "Loại trừ ứng dụng đang mở" vì phím đó còn dùng để bỏ loại trừ. Tắt được (`nhuong_phim_tat`).
6. Có tùy chọn gõ tắt cả trong ứng dụng đã loại trừ, mặc định tắt (`go_tat_loai_tru`). Khi đó chỉ có gõ tắt, không bỏ dấu.
7. Khi cửa sổ đang mở dùng bàn phím Trung, Nhật hoặc Hàn thì Dấu Key để mọi chữ đi thẳng; phím tắt vẫn dùng được. Tắt được (`ngung_cjk`).

## 7. Giao diện

### 7.1 Bảng điều khiển

Mở bằng cách chạy `daukey.exe` (kể cả khi đang chạy), bấm đúp biểu tượng cạnh đồng hồ, hoặc từ menu chuột phải. Mọi thay đổi được lưu và có tác dụng ngay. Giao diện có tiếng Việt và tiếng Anh, đổi bằng nút cạnh "Thoát Dấu Key" hoặc trong menu chuột phải. Bộ cài hỏi ngôn ngữ khi bắt đầu, và Dấu Key dùng ngôn ngữ đó ở lần chạy đầu.

Mọi ô do Dấu Key tự vẽ đều được vẽ vào bộ nhớ rồi mới chép ra màn hình, và rê chuột chỉ vẽ lại thẻ vừa đổi trạng thái, để không nháy.

Mỗi thẻ chỉ được dựng khi mở lần đầu; đóng bảng là ẩn đi, nên lần sau hiện ngay.

Chế độ gõ là nút gạt "Tiếng Việt | Tiếng Anh" ở thẻ đầu: nửa đang chọn màu đỏ hoặc xanh như biểu tượng cạnh đồng hồ, và đổi theo ngay khi dùng phím tắt hoặc biểu tượng đó. Nút đổi ngôn ngữ giao diện nằm ở hàng dưới cùng và ghi rõ chữ "giao diện".

Đổi ngôn ngữ hoặc nền có tác dụng ngay trong cửa sổ đang mở, giữ nguyên thẻ và nội dung đang nhập dở. Không ô nào bị tạo lại: đổi nền chỉ thay màu rồi vẽ một lần, dưới ảnh chụp nền cũ mờ dần trong 160 ms (đổi ngay nếu Windows tắt hiệu ứng). Tệp cấu hình được ghi sau đó 0,4 giây. Đo bằng `daukey-test do-nen` khi bảng đang mở.

Nền có ba lựa chọn, chọn bằng ba biểu tượng ở hàng dưới cùng, có chú thích khi rê chuột: màn hình là theo hệ thống (mặc định), mặt trời là sáng, mặt trăng là tối. "Theo hệ thống" đọc cài đặt nền ứng dụng của Windows 10 trở lên và đổi theo ngay khi Windows đổi; Windows cũ hơn dùng nền sáng. Hộp thông báo của Windows luôn có nền sáng.

| Thẻ | Nội dung |
| --- | --- |
| Gõ chữ | Kiểu gõ, bảng mã, chính tả, vị trí dấu, danh sách từ giữ nguyên |
| Gõ tắt | Thêm, sửa (nội dung nhiều dòng), xóa, nhập, xuất, đổi tệp gõ tắt; bảng viết tắt và ký hiệu có sẵn |
| Tốc ký | Bật toàn bộ hoặc từng phần, bảng quy tắc, ô gõ thử |
| Phím tắt | 18 chức năng; phím trùng bị từ chối |
| Ứng dụng | Nhớ Anh/Việt theo ứng dụng, cấu hình riêng (mục 6.1), gửi qua clipboard |
| Chuyển mã | Chuyển đoạn chữ, clipboard hoặc tệp .txt, .rtf; đổi chữ hoa, chữ thường, bỏ dấu; tự nhận biết bảng mã nguồn |
| Kiểu riêng | Gán phím cho 22 tác dụng |
| Hệ thống | Khởi động cùng Windows, âm báo, ngôn ngữ, quyền quản trị, kiểm tra bộ gõ khác, đặt lại mặc định |
| Nhập / Xuất | Nhập và xuất cấu hình, gõ tắt bằng một tệp (mục 7.5) |
| Thông tin | Phiên bản, cam kết riêng tư, báo bản mới (mục 7.6), lịch sử phiên bản |

### 7.2 Biểu tượng cạnh đồng hồ

- Hình phím bàn phím: "V" trắng với dấu sắc vàng trên nền đỏ là tiếng Việt, "E" trắng trên nền xanh là tiếng Anh.
- Biểu tượng ứng dụng là phím đỏ có chữ "ấ". Nguồn vẽ: `win/icons/make.py`.
- Có cỡ 16, 20, 24 và 32 điểm ảnh, chọn theo độ phân giải màn hình.
- Tự hiện lại khi Explorer khởi động lại.
- Bấm chuột trái: đổi Anh/Việt. Bấm đúp: mở bảng điều khiển. Bấm chuột phải: mở menu nhanh gồm kiểu gõ, bảng mã, gõ tắt, tốc ký, chuyển mã, khởi động cùng Windows, hướng dẫn, thông tin, kiểm tra bản mới, thoát.

### 7.3 Phím tắt

| Chức năng | Mặc định | Khóa cấu hình |
| --- | --- | --- |
| Chuyển Anh/Việt | Ctrl+Shift | `phim_anh_viet` |
| Đổi kiểu gõ | Chưa đặt | `phim_kieu_go` |
| Bật/tắt gõ tắt | Chưa đặt | `phim_go_tat` |
| Loại trừ ứng dụng đang mở | Chưa đặt | `phim_loai_tru` |
| Mở bảng gõ tắt | Chưa đặt | `phim_sua_go_tat` |
| Mở bảng điều khiển | Chưa đặt | `phim_bang` |
| Mở công cụ chuyển mã | Ctrl+Shift+F6 | `phim_mo_chuyen_ma` |
| Chuyển mã vùng chọn | Ctrl+Shift+F9 | `phim_chuyen_ma` |
| Trả từ về phím đã gõ | Ctrl+Alt | `phim_khoi_phuc` |
| Đổi bảng mã | Chưa đặt | `phim_bang_ma` |
| Dùng bảng mã Unicode | Chưa đặt | `phim_unicode` |
| Dùng bảng mã TCVN3 | Chưa đặt | `phim_tcvn3` |
| Dùng bảng mã VNI | Chưa đặt | `phim_vni` |
| Bật/tắt tốc ký | Chưa đặt | `phim_toc_ky` |
| Vùng chọn: CHỮ HOA | Chưa đặt | `phim_chu_hoa` |
| Vùng chọn: chữ thường | Chưa đặt | `phim_chu_thuong` |
| Vùng chọn: bỏ dấu | Chưa đặt | `phim_bo_dau` |
| Vùng chọn: gõ lại có dấu | Chưa đặt | `phim_go_lai` |

1. Phím đang dùng cho chức năng khác thì bị từ chối, kèm tên chức năng đó.
2. Phím tắt phải có Ctrl, Alt hoặc Win, hoặc là F1 đến F12. Tổ hợp chỉ gồm phím bổ trợ phải có ít nhất hai phím.
3. Tổ hợp chỉ gồm phím bổ trợ kích hoạt khi nhả phím, và chỉ khi chưa bấm phím hay chuột nào khác. Vì vậy Ctrl+Shift+T không làm đổi chế độ gõ.
4. Nếu tệp cấu hình bị sửa tay thành trùng, chức năng đứng trước giữ phím.
5. Các chức năng "vùng chọn" chép vùng đang chọn, đổi rồi dán lại, sau đó trả lại nội dung clipboard cũ. "Gõ lại có dấu" đổi `tieengs Vieetj` thành "tiếng Việt".

### 7.4 Bộ gõ khác đang chạy

Khi khởi động, Dấu Key tìm UniKey, EVKey, OpenKey, GoTiengViet, Vietkey, WinVNKey và Ngó Sen theo tên tệp chạy. Danh sách tên tệp cần đối chiếu với bản thật của từng bộ gõ.

1. Hiện bảng cảnh báo với ba lựa chọn: đóng các bộ gõ đó, giữ nguyên và tiếp tục, hoặc thoát Dấu Key.
2. Khi đóng: gửi `WM_CLOSE`, chờ 1,5 giây, rồi `WM_QUIT`, chờ thêm 1,5 giây.
3. Chỉ buộc dừng khi người dùng đồng ý lần nữa.
4. Nếu Windows không cho phép, hướng dẫn người dùng tự thoát bộ gõ kia.

### 7.5 Nhập và xuất

Một tệp `.txt` chứa được sáu phần, chọn từng phần khi xuất và khi nhập: tùy chọn chung, phím tắt, cấu hình riêng cho ứng dụng, kiểu gõ riêng, danh sách từ giữ nguyên, bảng gõ tắt.

1. Phần không chọn hoặc không có trong tệp thì giữ như đang dùng.
2. Gõ tắt được gộp vào bảng hiện có; mục trùng lấy theo tệp. Có tùy chọn xóa bảng cũ trước.
3. Trước khi nhập, Dấu Key liệt kê các phần sẽ thay và ghi cấu hình đang dùng vào `truoc-khi-nhap.txt` trong thư mục cấu hình. Nhập lại tệp này để quay về.
4. Nhập được `daukey.ini`, tệp sao lưu của bản 0.2, và tệp chỉ có gõ tắt, gồm tệp của UniKey.
5. Không có trong tệp: đường dẫn tệp gõ tắt và tùy chọn khởi động cùng Windows, vì chúng thuộc riêng từng máy.

### 7.6 Báo bản mới

1. Mặc định tắt. Bật thì Dấu Key kiểm tra sau khi mở 1 phút và sau đó mỗi 24 giờ; nút "Kiểm tra ngay" dùng được cả khi tắt.
2. Có tùy chọn báo cả bản beta. Bản được đánh dấu "pre-release" trên GitHub, hoặc có tên thẻ dạng `v1.2.3-beta.4`, là beta. Bản chính thức có thẻ dạng `v1.2.3`. Thẻ khác bị bỏ qua.
3. Mỗi bản mới chỉ được báo một lần bằng thông báo cạnh đồng hồ. Bấm vào đó thì mở trang tải. Dấu Key không tự tải hay tự cài.
4. Việc hỏi mạng chạy ở tiến trình riêng, tự kết thúc sau khi hỏi: `daukey.exe /ban-moi` gọi `GET https://api.github.com/repos/klat-open/dau-key/releases` rồi gửi về tiến trình chính hai số phiên bản. Tên repo nằm ở hằng `REPO` trong `win/src/update.rs`.

### 7.7 Hướng dẫn và lịch sử phiên bản

1. Nút "Hướng dẫn" ở hàng dưới cùng và mục cùng tên trong menu chuột phải mở hướng dẫn theo ngôn ngữ giao diện. Nội dung nhúng trong tệp chạy, nên đúng phiên bản và không cần mạng.
2. Nguồn là `docs/huong-dan/<hệ>.<ngôn ngữ>.md`, được `win/build.rs` đổi thành HTML. Mỗi hệ điều hành có tệp riêng; hiện mới có Windows.
3. Lịch sử phiên bản lấy từ `CHANGELOG.md` và `CHANGELOG.en.md`, cũng là nguồn cho ghi chú phát hành trên GitHub (`installer/ghi-chu.sh`). Đẩy thẻ phiên bản thì GitHub Actions tự dựng và đăng dạng beta. `build.rs` dừng với lỗi nếu mục đầu khác phiên bản đang dựng, hoặc hai tệp lệch phiên bản hay thời gian.

## 8. Cấu hình

| Bản | Vị trí |
| --- | --- |
| Portable | Cùng thư mục với `daukey.exe` |
| Cài đặt | `%APPDATA%\DauKey`, riêng cho từng người dùng |

| Khóa trong `daukey.ini` | Ý nghĩa | Mặc định |
| --- | --- | --- |
| `kieu_go` | `telex`, `telex_don_gian`, `vni`, `viqr`, `telex_vni`, `tat_ca`, `tcvn`, `rieng` | `telex` |
| `bang_ma` | `unicode`, `to_hop`, `tcvn3`, `vni`, `viqr`, `viscii`, `utf8`, `ncr`, `ncr_hex`, `c`, `vps`, `vietware_x` | `unicode` |
| `kieu_rieng` | Kiểu gõ riêng, dạng `phím=tác dụng` | Như Telex |
| `tieng_viet` | Gõ tiếng Việt | 1 |
| `dau_kieu_moi` | Đặt dấu kiểu mới (hoà, thuý). Tệp của bản trước 0.3.5 (không có dòng `ban_cau_hinh`) được chuyển sang 1 | 1 |
| `kiem_tra_chinh_ta` | Kiểm tra chính tả khi bỏ dấu | 1 |
| `khoi_phuc_tu_sai` | Tự trả lại phím gốc với từ sai | 1 |
| `go_tu_do` | Gõ dấu ở vị trí bất kỳ trong từ | 1 |
| `phu_am_la` | Chấp nhận f j w z và tên riêng (Krông, Pleiku) | 0 |
| `phim_ngoac` | Dùng phím [ ] để gõ ơ ư | 0 |
| `giu_tu` | Giữ nguyên các từ sau (cách nhau bằng dấu cách) | 1 |
| `hoa_dau_cau` | Tự viết hoa đầu câu | 0 |
| `cach_doi` | Hai dấu cách thành dấu chấm | 0 |
| `go_tat` | Bật gõ tắt | 1 |
| `go_tat_khi_tat` | Gõ tắt cả khi đang gõ tiếng Anh | 1 |
| `go_tat_hoa` | Viết hoa theo chữ viết tắt (Vn, VN) | 1 |
| `toc_ky` | Bật tốc ký | 0 |
| `tat_dau` | Chỉ phụ âm đầu: f = ph, j = gi, w = qu | 0 |
| `tat_cuoi` | Chỉ phụ âm cuối: g = ng, h = nh, k = ch | 0 |
| `tu_them_sac` | Tự thêm dấu sắc cho vần c, ch, p, t (viêt = viết) | 0 |
| `go_tat_phu_am` | Gõ đôi phụ âm: cc = ch, kk = kh, nn = ng, tt = th... | 0 |
| `nho_theo_ung_dung` | Nhớ chế độ Anh/Việt riêng cho từng ứng dụng | 0 |
| `dung_clipboard` | Gửi chữ qua clipboard (chậm hơn, chỉ dùng khi ứng dụng không nhận chữ) | 0 |
| `hien_bang` | Hiện bảng điều khiển khi mở Dấu Key | 1 |
| `tieng_bip` | Phát âm báo khi đổi Anh/Việt | 0 |
| `english` | English interface | 0 |
| `chuyen_bo_dau` | Bỏ dấu | 0 |
| `tu_giu_nguyen` | Danh sách từ giữ nguyên | 196 từ |
| `sua_hoi_nga` | Sửa hỏi, ngã khi chắc chắn | 0 |
| `viet_tat_chat` | Bảng viết tắt nhắn tin có sẵn | 0 |
| `ky_hieu` | Bảng ký hiệu có sẵn | 0 |
| `bao_sai` | Phát tiếng bíp khi từ có dấu sai chính tả | 0 |
| `quyen_admin` | Luôn chạy với quyền quản trị | 0 |
| `giu_tieng_anh` | Giữ đúng từ tiếng Anh khi gõ Telex | 1 |
| `ngung_cjk` | Tạm ngừng khi dùng bàn phím Nhật, Trung, Hàn | 1 |
| `nhuong_phim_tat` | Nhường phím tắt cho ứng dụng đã loại trừ | 1 |
| `go_tat_loai_tru` | Gõ tắt cả trong ứng dụng đã loại trừ | 0 |
| `kiem_tra_ban_moi` | Tự kiểm tra bản mới mỗi ngày | 0 |
| `ban_beta` | Báo cả bản beta | 0 |
| `da_bao_ban` | Bản mới nhất đã báo, dạng số | 0 |
| `nen` | Nền: `he_thong`, `sang`, `toi` | `he_thong` |
| `tep_go_tat` | Tệp gõ tắt đang dùng | `gotat.txt` |
| `ung_dung` | Cấu hình riêng, dạng `tên.exe,chế độ,kiểu gõ,bảng mã,cách gửi`, cách nhau bằng dấu gạch đứng | Xem mục 6.1 |
| `chuyen_tu`, `chuyen_sang`, `chuyen_chu` | Lựa chọn gần nhất của công cụ chuyển mã | 0 |

Khóa `ung_dung_goi_y` và `ung_dung_loai_tru` của bản 0.1.0 được tự chuyển sang `ung_dung`.

Tệp cấu hình được ghi ra tệp tạm rồi thay thế, để mất điện giữa chừng không làm hỏng tệp cũ.

## 9. Bản cài đặt và portable

- Bản portable: một tệp `DauKey-portable-x64.exe` mở là chạy, không cần quyền Admin. Cấu hình và bảng gõ tắt được tạo cùng thư mục.
- Tệp zip chứa cùng chương trình, kèm hướng dẫn và giấy phép.
- Bộ cài: chọn "mọi người dùng" hoặc "chỉ tôi", chọn khởi động cùng Windows, có gỡ cài đặt.
- Gỡ cài đặt giữ lại cấu hình và bảng gõ tắt của người dùng.
- `build.sh` dừng với lỗi nếu có tệp vượt 1 MB.

| Tệp | x64 | x86 |
| --- | --- | --- |
| Portable một tệp | 336 KB | 319 KB |
| Portable (zip) | 167 KB | 172 KB |
| Bộ cài | 304 KB | 310 KB |
| Sau khi cài | 486 KB | 470 KB |

Các tệp chưa ký số nên Windows có thể cảnh báo khi mở lần đầu.

## 10. Bảo mật và riêng tư

1. Không ghi lại phím hay nội dung người dùng gõ.
2. Tiến trình gõ không nối mạng và không nạp thư viện mạng. Việc kiểm tra bản mới chạy ở tiến trình khác, chỉ khi người dùng bật hoặc bấm, và chỉ gửi tên chung `DauKey`; GitHub thấy địa chỉ IP như khi mở một trang web.
3. Báo cáo lỗi chỉ gồm tên ứng dụng, phiên bản và cách đưa chữ.
4. Không tự buộc dừng chương trình khác khi chưa được đồng ý.

## 11. Kiểm thử

| Tầng | Nội dung | Kết quả ngày 31/12/2026 |
| --- | --- | --- |
| Lõi | 31 nhóm, gồm từ điển hunspell hơn 6.600 mục với ba thứ tự gõ dấu, hơn 80 ví dụ của bài tốc ký, đủ mười hai bảng mã, chuyển RTF, và 36.000 chuỗi phím ngẫu nhiên | Đạt; phần từ điển sai dưới 1%, chủ yếu là từ có "oo" cần gõ `ooo` |
| Ứng dụng giả lập | Wine, x64 và x86: ô chữ thường, ô có tự điền, Notepad, đổi chế độ bằng Ctrl+Shift | Sai 0 trên 253 ký tự ở mỗi lần gõ |
| Tùy chọn | Wine, x64 và x86: tốc ký, VIQR, kiểu gõ riêng, VNI, TCVN3, clipboard, viết hoa đầu câu, chuyển mã và đổi chữ vùng chọn, giữ định dạng RTF, cấu hình riêng cho ứng dụng, sửa hỏi ngã, bảng có sẵn, gõ tắt nhiều dòng, từ tiếng Anh, ứng dụng loại trừ, bàn phím Nhật | 40 phép thử, sai 0 |
| Bảng điều khiển | Wine x64: đổi kiểu gõ, thêm gõ tắt, đặt phím tắt, từ chối phím trùng, đổi ngôn ngữ, đổi nền, lưu và xóa cấu hình riêng, nhập và xuất từng phần, nhập tệp gõ tắt UniKey | Đạt |
| Độ trễ hệ thống | Wine x64, `daukey-test do-tre`, trễ nhất của phím và chuột khi mở ứng dụng / đổi nền / mở lại bảng | 4,7 / 2,8 / 12,5 ms (bản 0.3.3: 467 / 67 / 357 ms) |
| Báo bản mới | Wine x64, máy chủ GitHub giả trong máy thử: có bản chính thức, có bản beta, không có bản mới, chưa có bản phát hành, lỗi máy chủ, tự báo một lần | Đạt; chưa thử với GitHub thật |
| Bộ cài | Wine: cài và gỡ ở cả hai chế độ | Đạt, không còn tệp trong thư mục cài |
| Chưa thử | Nhớ Anh/Việt khi chuyển qua lại giữa các ứng dụng, chuyển tệp bằng hộp chọn tệp, chạy với quyền quản trị, đổi tệp gõ tắt, nền tối trên Windows thật, nhận ứng dụng Windows Store, tiếng bíp | Đã viết |
| Ứng dụng thật | Excel, Chrome, Google Docs, IntelliJ, VS Code, Word, Photoshop trên Windows 11 | Chưa chạy |
| Linux | Ubuntu và bản phân phối khác trên máy ảo VMware | Để sau |

Điều kiện phát hành 1.0: không sai ký tự nào trong 10.000 từ mẫu, trên từng ứng dụng ưu tiên.

```
VI_DIC=/usr/share/hunspell/vi_VN.dic cargo test -p daukey-core
./build.sh
installer/wine-test.sh x64 11
installer/wine-options.sh x64 11
```

## 12. Lộ trình

| Giai đoạn | Nội dung | Điều kiện để đi tiếp |
| --- | --- | --- |
| 0. Đo thử | Lõi, bản thử hook và TSF, công cụ gõ thử | Có bảng số ký tự sai trên ứng dụng thật, chốt cách đưa chữ mặc định |
| 1. Windows alpha (đang làm) | Bảng điều khiển, tốc ký, kiểu gõ, bảng mã, chuyển mã; sửa lỗi theo kết quả trên Windows 11 thật | Dùng hằng ngày thay EVKey được |
| 2. Windows beta | Các mục "Chưa" ở mục 14, TSF, ARM64, ký số | Đạt mục tiêu trên mọi ứng dụng Windows ưu tiên |
| 3. macOS | Event tap, InputMethodKit, bản universal | Đạt mục tiêu trên Office, trình duyệt, JetBrains, Adobe |
| 4. Linux | IBus, Fcitx5, gói deb, rpm, tar.gz | Đạt mục tiêu trên Ubuntu, Kubuntu, CentOS Stream |
| 5. Bản 1.0 | Tự cập nhật, tài liệu | Không còn lỗi mất chữ đã biết |

## 13. Việc còn mở

- Kết quả gõ thử trên Windows 11 thật.
- Chạy thử trên Windows 7 và 8.
- Phiên bản macOS thấp nhất.
- Đối chiếu tính năng với cửa sổ cài đặt của bản EVKey và VietKey mới nhất, vì hai bộ gõ này có ít tài liệu công khai.

## 14. Đối chiếu với năm bộ gõ

Bảng tổng hợp từ tài liệu công khai của từng bộ gõ, đọc ngày 31/12/2026. "●" là tài liệu có nêu. Ô trống nghĩa là không thấy nêu, không có nghĩa chắc chắn là không có. Trạng thái của Dấu Key tính cho bản Windows.

| Tính năng | UniKey | EVKey | Ngó Sen | GoTiengViet | VietKey | Dấu Key |
| --- | :-: | :-: | :-: | :-: | :-: | --- |
| Telex, VNI | ● | ● | ● | ● | ● | Có |
| VIQR | ● | | | ● | ● | Có |
| Gõ lẫn Telex và VNI | | | ● | ● | | Có |
| Kiểu Microsoft / TCVN 6064 | | | | ● | ● | Có |
| Kiểu gõ tự định nghĩa | ● | | ● | ● | | Có |
| VNI bàn phím tiếng Pháp; VNU, VNA, VNSea, BKtpHCM | | | | ● | ● | Chưa; gán được bằng kiểu gõ riêng khi phím nằm trên bàn phím US |
| Đặt dấu kiểu cũ và mới | ● | | ● | | | Có |
| Gõ tự do | ● | | | | | Có |
| Kiểm tra chính tả, trả lại từ sai | ● | | ● | ● | ● | Có |
| Phím trả từ về phím đã gõ | | | ● | ● | | Có |
| Giữ nguyên từ tiếng Anh | | | ● | | ● | Một phần: theo danh sách sửa được, không đoán theo ngữ cảnh |
| `[` `]` thành ơ ư | ● | | ● | | | Có |
| Viết hoa đầu câu, hai dấu cách thành dấu chấm | | | ● | | | Có |
| Bảng gõ tắt, nhập và xuất | ● | ● | ● | ● | ● | Có |
| Gõ tắt khi tắt tiếng Việt | ● | ● | ● | | | Có |
| Gõ tắt phụ âm đầu và cuối | | | ● | ● | | Có |
| Tự thêm dấu sắc vần c, ch, p, t | | | | ● | | Có |
| Gõ tắt nguyên âm (`]` thành iê) | | | | ● | | Thay bằng vần ghép của tốc ký |
| Tốc ký đủ vần | | | | | | Có, theo mục 4.5 |
| Danh sách viết tắt chat có sẵn | | | ● | | | Có |
| Nhiều tệp gõ tắt | | | | | ● | Có: đổi tệp trong bảng điều khiển |
| Gợi ý từ | | | | ● | | Chưa |
| Kiểm tra theo từ điển | | | | ● | | Chưa: hiện kiểm tra theo cấu tạo âm tiết |
| Báo khi gõ sai chính tả | | | | | ● | Có |
| Sửa hỏi ngã | | | ● | | | Có, theo danh sách âm tiết |
| Sửa lỗi trượt phím, đoán dấu | | | ● | | | Chưa |
| Học từ người dùng hay gõ | | | ● | | | Chưa |
| Đổi dấu của từ đã gõ xong | | | ● | | | Có, khi xóa dấu cách ngay sau từ; từ cũ hơn thì gõ lại vùng chọn |
| Bảng mã Unicode, TCVN3, VNI | ● | ● | ● | ● | ● | Có |
| Unicode tổ hợp, CP 1258 | ● | | ● | | ● | Có |
| VISCII | | | ● | | | Có |
| UTF-8 Literal, NCR, chuỗi C | | | | | | Có |
| VPS, Vietware X | | | | ● | ● | Có |
| Vietware F, BK HCM, IBM CP-01129 | | | | ● | ● | Chưa: cần bảng mã đáng tin cậy để đối chiếu |
| Chuyển mã clipboard | ● | | ● | ● | | Có |
| Chuyển mã ngay tại vùng chọn | | | ● | | | Có |
| Tự nhận biết bảng mã nguồn | | | | ● | | Có |
| Đổi chữ hoa, chữ thường, bỏ dấu | ● | ● | ● | | | Có |
| Chuyển tệp .txt | ● | | | | | Có |
| Chuyển tệp .rtf, giữ định dạng khi chuyển clipboard | ● | | | | | Có |
| Sửa lỗi gợi ý trên trình duyệt và Excel | | ● | ● | | | Có |
| Gửi chữ qua clipboard | ● | ● | | ● | | Có |
| Loại trừ ứng dụng | | ● | ● | | | Có |
| Nhớ Anh/Việt theo ứng dụng | ● | | ● | ● | | Có |
| Kiểu gõ, bảng mã riêng cho từng ứng dụng | | | ● | ● | | Có, theo mục 6.1 |
| Ứng dụng Windows Store (Metro), màn hình khóa | | ● | ● | | | Chưa thử; màn hình khóa cần TSF |
| Đổi mọi phím tắt | | ● | ● | ● | | Có |
| Chuyển thêm bàn phím Pháp, Đức, Nga | | | | | ● | Chưa: Windows đã có sẵn chức năng này |
| Âm báo khi chuyển | ● | | | | | Có |
| Giao diện tiếng Việt và tiếng Anh | ● | | ● | ● | ● | Có |
| Chạy với quyền quản trị | | ● | | | | Có |
| Khởi động cùng Windows, bảng điều khiển khi mở | ● | ● | | ● | ● | Có |
| Cảnh báo bộ gõ khác | | | ● | | | Có, kèm đóng an toàn |
| Sao lưu và khôi phục | | | ● | | | Có, theo mục 7.5 |
| Nền sáng, tối | | | | | | Có |
| Kiểm tra bản mới | | | ● | | | Chưa |
| Ký hiệu LaTeX | | | ● | | | Có |
| Chế độ gạch chân, Vim | | | ● | | | Chưa |

Còn lại cho đợt sau:

- Gợi ý từ, đoán dấu, sửa trượt phím, kiểm tra theo từ điển: cần danh sách từ có giấy phép hợp với MIT. Các danh sách đã xem đều theo GPL hoặc không rõ nguồn gốc, nên chưa nhúng.
- Học từ người dùng hay gõ: phải lưu lại chữ đã gõ, trái với mục 10. Cần người dùng quyết định.
- Vietware F, BK HCM, IBM CP-01129: chờ bảng mã đáng tin cậy.
- TSF, chế độ gạch chân, Vim, kiểm tra bản mới.

Nguồn: [UniKey](https://viblo.asia/p/huong-dan-su-dung-unikeyntexe-toan-tap-giai-phau-chi-tiet-tung-thanh-phan-bA468W1BLKv), EVKey ([Quản Trị Mạng](https://quantrimang.com/cach-su-dung-bo-go-tieng-viet-evkey-149861), [FPT Shop](https://fptshop.com.vn/tin-tuc/danh-gia/evkey-la-gi-154870)), Ngó Sen ([Linux](https://github.com/ngosen/ngosen/blob/main/README.md), [Windows](https://github.com/ngosen/wingosen)), GoTiengViet ([Download.com.vn](https://download.com.vn/gotiengviet-11708), [FPT Shop](https://fptshop.com.vn/tin-tuc/thu-thuat/huong-dan-tai-va-cai-dat-gotiengviet-188549), [Chữ Việt Nhanh](https://chuvietnhanh.sourceforge.net/VietChuVietTrenAndroidPhoneTablet.htm)), VietKey ([CellphoneS](https://cellphones.com.vn/sforum/vietkey-la-gi-huong-dan-tai-va-su-dung-vietkey-2007-tren-pc), [Gõ Tiếng Việt](https://gotiengviet.com.vn/su-dung-tinh-nang-autocorrect-voi-vietkey-2000/)). Trang phát hành chính thức của EVKey trên GitHub chưa đọc được trong lần tra này.
