#!/bin/bash
# Thử trọn vẹn một kiến trúc bằng Wine: wine-test.sh <x64|x86> <số màn hình>
A=$1; D=:$2; cd "$(dirname "$0")/.."; ROOT=$PWD
T=$([ $A = x64 ] && echo x86_64 || echo i686)-pc-windows-gnu; K=/tmp/dk-$A; P=/tmp/wine-$A
rm -rf $K; mkdir $K; cp target/$T/release/daukey{,-test}.exe $K; cd $K; export DISPLAY=$D
W="env -i HOME=/root PATH=$PATH LANG=C.UTF-8 WINEPREFIX=$P DISPLAY=$D WINEDEBUG=-all WINEDLLOVERRIDES=mscoree,mshtml="
(Xvfb $D -screen 0 1024x768x24 >/dev/null 2>&1 &); sleep 1
[ -e $P/system.reg ] || timeout 60 $W wine wineboot -i >/dev/null 2>&1
go() { $W wine daukey.exe >/dev/null 2>&1 & sleep 2; }
t() { timeout 40 $W wine daukey-test.exe "$@" 2>/dev/null; }
printf 'ung_dung_goi_y=daukey-test.exe\r\nhien_bang=0\r\n' > daukey.ini; go
t tu-kiem 10; t tu-kiem 0; t goi-y 10; t goi-y 0; t phim-tat 5
$W wine notepad.exe >/dev/null 2>&1 & sleep 1; t van-ban 5
cat daukey.ini; pkill -f "^$K.*daukey.exe" ; $W wine taskkill /f /im daukey.exe /im notepad.exe >/dev/null 2>&1
S=$ROOT/dist/DauKey-setup-$A.exe
for m in CurrentUser AllUsers; do timeout 25 $W wine $S /S /$m; echo "cài $m:"; find $P/drive_c -ipath '*DauKey*' -type f -printf '  %s %p\n'
  timeout 25 $W wine "$(find $P/drive_c -path '*DauKey/uninstall.exe' | head -1)" /S /$m; sleep 3; echo "  còn sau khi gỡ: $(find $P/drive_c -ipath '*DauKey*' | wc -l)"; done
