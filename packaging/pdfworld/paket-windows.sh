#!/usr/bin/env bash
# PdfWorld desktop untuk Windows (x86_64), dikompilasi silang dari Linux dengan llvm-mingw (target x86_64-pc-windows-gnullvm).
#   bash packaging/pdfworld/paket-windows.sh          (bangun + paket)
#   bash packaging/pdfworld/paket-windows.sh --paket  (paket saja dari biner yang sudah ada)
# Butuh: ~/tools/llvm-mingw-*/ (github.com/mstorsjo/llvm-mingw) + `rustup target add x86_64-pc-windows-gnullvm`.
# Hasil: rilis-desktop/PdfWorld-<versi>-windows-x86_64.zip (portabel: pdfworld.exe + DLL runtime + lisensi)
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSI=$(tr -d '[:space:]' < apps/pdfworld-android/versi-nama.txt)
T=x86_64-pc-windows-gnullvm
LM=$(ls -d "$HOME"/tools/llvm-mingw-*-x86_64 | tail -1)
export PATH="$LM/bin:$PATH"
if [ "${1:-}" != "--paket" ]; then
  export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang CXX_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang++
  export AR_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-ar CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
  export RC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-windres WINDRES=x86_64-w64-mingw32-windres
  export AWS_LC_SYS_PREBUILT_NASM=1 PDFCRAFT_REQUIRE_WINRES=1
  nice -n 10 cargo build --release -p pdfcraft --target $T
fi
EXE=target/$T/release/pdfcraft.exe
OUT=rilis-desktop; mkdir -p "$OUT"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
Z="$tmp/PdfWorld-$VERSI-windows-x86_64"; mkdir -p "$Z"
cp "$EXE" "$Z/pdfworld.exe"; x86_64-w64-mingw32-strip "$Z/pdfworld.exe"
# DLL runtime llvm-mingw yang diimpor exe (libunwind/libc++); DLL sistem Windows tak ikut
for dll in $(x86_64-w64-mingw32-objdump -p "$Z/pdfworld.exe" | sed -n 's/.*DLL Name: //p'); do
  [ -f "$LM/x86_64-w64-mingw32/bin/$dll" ] && cp "$LM/x86_64-w64-mingw32/bin/$dll" "$Z/"
done
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$f" "$Z/$f.txt"; done
cat > "$Z/BACA-SAYA.txt" <<TXT
PdfWorld $VERSI untuk Windows (portabel) - Seaghost Creative
https://aplikasi.seaghostcreative.com/pdfworld/

Cara pakai: ekstrak folder ini, lalu klik dua kali pdfworld.exe.
Windows mungkin menampilkan "Windows protected your PC" karena aplikasi belum bertanda tangan
digital: klik "More info" lalu "Run anyway".

PdfWorld berbasis PdfCraft karya tim ArtCraft (tidak berafiliasi). Lisensi MIT OR Apache-2.0.
Kode sumber: https://github.com/seaghost80/pdfworld
TXT
sed -i 's/$/\r/' "$Z/BACA-SAYA.txt"
rm -f "$OUT/PdfWorld-$VERSI-windows-x86_64.zip"
(cd "$tmp" && python3 -c 'import sys,os,zipfile
with zipfile.ZipFile(sys.argv[1],"w",zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for r,_,fs in os.walk(sys.argv[2]):
        for f in sorted(fs): z.write(os.path.join(r,f))' "$OLDPWD/$OUT/PdfWorld-$VERSI-windows-x86_64.zip" "PdfWorld-$VERSI-windows-x86_64")
ls "$Z"; (cd "$OUT" && ls -la PdfWorld-$VERSI-windows-* && sha256sum PdfWorld-$VERSI-windows-*)
