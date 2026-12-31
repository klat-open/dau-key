#!/bin/bash
# Thử các tùy chọn bằng Wine: wine-options.sh <x64|x86> <số màn hình>
A=$1; D=:$2; cd "$(dirname "$0")/.."
T=$([ $A = x64 ] && echo x86_64 || echo i686)-pc-windows-gnu; K=/tmp/dko-$A; P=${3:-/tmp/wine-$A}
W="env -i HOME=/root PATH=$PATH LANG=C.UTF-8 WINEPREFIX=$P DISPLAY=$D WINEDEBUG=-all WINEDLLOVERRIDES=mscoree,mshtml="
rm -rf $K; mkdir $K; cp target/$T/release/daukey{,-test}.exe $K; cd $K
(Xvfb $D -screen 0 1024x768x24 >/dev/null 2>&1 &); sleep 1
[ -e $P/system.reg ] || timeout 60 $W wine wineboot -i >/dev/null 2>&1
# <dòng cấu hình, cách nhau bằng ;> rồi tham số của daukey-test
go() {
  printf "hien_bang=0\n${1//;/\\n}\n" > daukey.ini; shift
  $W wine daukey.exe >/dev/null 2>&1 & sleep 1.5
  timeout 30 $W wine daukey-test.exe "$@" 2>/dev/null
  $W wine taskkill /im daukey.exe >/dev/null 2>&1; wait
}
E=daukey-test.exe
go "" go "a " "a" >/dev/null  # làm nóng Wine
go "" chuot-caps
# Kiểu mới là mặc định, kể cả với tệp của bản cũ; lựa chọn đã lưu ở bản mới thì được giữ.
go "dau_kieu_moi=0" go "hoaf thuyr khoer " "hoà thuỷ khoẻ"
go "ban_cau_hinh=2;dau_kieu_moi=0" go "hoaf thuyr khoer " "hòa thủy khỏe"
go "toc_ky=1" go "fair laf uggs cuiis nguwiif tilf dduwggf " "phải là uống cuối người tiền đường"
go "toc_ky=1;kieu_go=vni" go "ngu7j2 fu7z vis5 " "người phương việc"
go "kieu_go=viqr" go "tie^'ng Vie^.t (ho?i) " "tiếng Việt (hỏi)"
go "kieu_go=rieng;kieu_rieng=q=sac v=nang a=mu_a" go "aaqm taqp aap avn " "ấm táp âp ạn"
go "bang_ma=vni" go "Vieetj Nam nguwowif<<owif " "Vieät Nam ngöôøi"
go "bang_ma=tcvn3" go "Vieetj Nam " "ViÖt Nam"
go "hoa_dau_cau=1;cach_doi=1" go "chaof.  banj  tooi " "chào.  Bạn. Tôi"
go "dung_clipboard=1" go "tieengs vieetj vn " "tiếng việt Việt Nam"
go "" go "test vn/ko tieengs " "test Việt Nam/không tiếng"
go "" vung-chon F9 "Vieät Nam ñeïp" "Việt Nam đẹp"
go "phim_chu_hoa=Ctrl+Shift+F8" vung-chon F8 "tiếng Việt" "TIẾNG VIỆT"
go "phim_go_lai=Ctrl+Shift+F8" vung-chon F8 "tieengs Vieetj" "tiếng Việt"
go "phim_bo_dau=Ctrl+Shift+F8" vung-chon F8 "tiếng Việt" "tieng Viet"
go "ung_dung=$E,,vni,," go "ngu7o7i2 a6m1 " "người ấm"
go "ung_dung=$E,,,vni," go "Vieetj " "Vieät"
go "ung_dung=$E,,,,clipboard" go "tieengs vieetj " "tiếng việt"
go "ung_dung=$E,,,,goi_y" go "tieengs vieetj " "tiếng việt"
go "ung_dung=$E,anh,,," go "tieengs " "tieengs"
go "tieng_viet=0;ung_dung=$E,viet,,," go "tieengs " "tiếng"
go "ung_dung=$E,tat,,," go "tieengs " "tieengs"
go "ung_dung_loai_tru=$E" go "tieengs " "tieengs"
go "" dinh-dang F9
cp gotat.txt gotat.cu; printf 'ck=Dòng một\\nDòng hai\r\n' >> gotat.txt
go "ung_dung=$E,,,,clipboard" nhieu-dong "ck " "Dòng một|Dòng hai"
go "" nhieu-dong "ck " "Dòng một|Dòng hai"
mv gotat.cu gotat.txt
go "sua_hoi_nga=1" go "nhuwngr Mooir nghir " "những Mỗi nghỉ"
go "viet_tat_chat=1;ky_hieu=1" go "dc \\alpha \\leq " "được α ≤"
go "bang_ma=vps" go "aas " "$(python3 -c 'print(bytes([0xc3]).decode("cp1252"))')"
# Từ tiếng Anh, gõ tắt đã hoàn tác, bàn phím Nhật, ứng dụng đã loại trừ.
go "" go "different Office reference virus off tesst " "different Office reference virus of test"
go "giu_tieng_anh=0" go "office " "ofice"
go "" go "vn <<n ko " "Việt Nam không"
go "ung_dung=$E,tat,,," go "vn tieengs " "vn tieengs"
go "go_tat_loai_tru=1;ung_dung=$E,tat,,," go "vn tieengs vn/ko " "Việt Nam tieengs Việt Nam/không"
go "phim_chu_hoa=Ctrl+Shift+F8;ung_dung=$E,tat,,," vung-chon F8 "tiếng Việt" "tiếng Việt"
go "nhuong_phim_tat=0;phim_chu_hoa=Ctrl+Shift+F8;ung_dung=$E,tat,,," vung-chon F8 "tiếng Việt" "TIẾNG VIỆT"
for x in "1 1" "0 0"; do set -- $x
  go "ban_cau_hinh=2;tieng_viet=1;nhuong_phim_tat=$1;ung_dung=$E,tat,,," ctrl-shift
  grep -q "^tieng_viet=$2" daukey.ini && echo "Ctrl+Shift, nhường=$1: đúng" || echo "SAI: Ctrl+Shift, nhường=$1"
done
# Wine lấy bàn phím theo ngôn ngữ hệ thống.
if locale -a | grep -q ja_JP; then
  W=${W/C.UTF-8/ja_JP.UTF-8}
  go "" go "tieengs " "tieengs"
  go "ngung_cjk=0" go "tieengs " "tiếng"
fi
