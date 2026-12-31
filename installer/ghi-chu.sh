#!/bin/bash
# Ghi chú phát hành, lấy từ mục đầu của hai tệp CHANGELOG.
cd "$(dirname "$0")/.."
sec() { awk '/^## /{n++; next} n==1' "$1"; }
echo '> Bản đăng dạng beta mới được thử trên Windows giả lập, chưa thử trên máy thật. Tệp chưa có chữ ký số nên Windows có thể cảnh báo khi mở lần đầu.'
sec CHANGELOG.md
echo '**Tải về:** `DauKey-portable-x64.exe` mở là chạy, `DauKey-setup-x64.exe` là bộ cài. Windows 32 bit dùng tệp x86.'
printf '\n---\n\n'
echo '> Betas have only been tested on emulated Windows, not on a real PC. The files are not digitally signed yet, so Windows may show a warning the first time.'
sec CHANGELOG.en.md
echo '**Download:** `DauKey-portable-x64.exe` runs without installing, `DauKey-setup-x64.exe` is the installer. Use the x86 files on 32-bit Windows.'
