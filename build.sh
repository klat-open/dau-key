#!/bin/bash
# Dựng bản portable và bộ cài cho x64 và x86, rồi kiểm tra giới hạn 1 MB.
set -e
cd "$(dirname "$0")"; mkdir -p dist
# Giấy phép của Dấu Key và của danh sách từ tiếng Anh đi kèm mọi bản phát hành.
(cat LICENSE; printf '\n\n'; cat THIRD-PARTY.txt) | sed 's/\r*$/\r/' > dist/GIAY-PHEP.txt
for a in "x64 x86_64" "x86 i686"; do set -- $a
  T=$2-pc-windows-gnu; cargo build -q --release -p daukey-win --target $T
  R=target/$T/release; P=dist/DauKey-portable-$1; rm -rf $P $P.zip; mkdir $P
  cp $R/daukey.exe $P.exe  # một tệp, mở là chạy
  cp $R/daukey.exe dist/GIAY-PHEP.txt $P/; sed 's/$/\r/' installer/HUONG-DAN.txt > $P/HUONG-DAN.txt
  (cd dist && python3 -c "import shutil,sys;shutil.make_archive(sys.argv[1],'zip','.',sys.argv[1])" DauKey-portable-$1)
  makensis -V2 $([ $1 = x64 ] && echo -DX64) -DEXE=$PWD/$R/daukey.exe -DOUT=$PWD/dist/DauKey-setup-$1.exe installer/daukey.nsi
done
cp target/x86_64-pc-windows-gnu/release/daukey-test.exe dist/
for f in dist/*.zip dist/DauKey-*.exe; do
  s=$(stat -c %s $f); echo "$s $f"; [ $s -le 1048576 ] || { echo "VƯỢT 1 MB: $f"; exit 1; }
done
