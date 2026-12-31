#!/bin/bash
# Gõ thử tự động bằng Wine trên Linux. Cần Xvfb đang chạy ở :9.
cd "$(dirname "$0")/../target/x86_64-pc-windows-gnu/release" || exit 1
rm -rf /tmp/bt && mkdir /tmp/bt && cp bogo.exe bogo-test.exe /tmp/bt && cd /tmp/bt
W="env -i HOME=/root PATH=$PATH LANG=C.UTF-8 WINEPREFIX=/tmp/wp4 WINEARCH=win64 DISPLAY=:9 WINEDEBUG=-all /usr/lib/wine/wine64"
run() { timeout 80 $W bogo-test.exe "$@" 2>/dev/null; }
printf 'ung_dung_goi_y=%s\r\n' "$1" > bogo.ini
$W bogo.exe >/dev/null 2>&1 & 
sleep 3
for ms in 10 0; do run tu-kiem $ms; done
for ms in 10 0; do run goi-y $ms; done
import -display :9 -window root /tmp/bt/screen.png
pkill -f 'bogo\.exe$'
true
