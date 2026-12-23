#!/usr/bin/env bash
# PdfWorld desktop untuk Linux: .tar.gz (portabel + pasang.sh) dan .deb.
#   bash packaging/pdfworld/paket-linux.sh           (bangun + paket)
#   bash packaging/pdfworld/paket-linux.sh --paket   (paket saja)
# Dibangun dengan cargo-zigbuild untuk glibc 2.35 (Ubuntu 22.04 / Debian 12 ke atas): biner `cargo build` biasa
# di minipc menuntut glibc minipc sendiri (2.43) dan tak jalan di Ubuntu 22.04/24.04.
# Butuh: ~/tools/zig-x86_64-linux-*/ dan ~/tools/cargo-zigbuild-*/cargo-zigbuild.
# Hasil: rilis-desktop/PdfWorld-<versi>-linux-x86_64.{tar.gz,deb}
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSI=$(tr -d '[:space:]' < apps/pdfworld-android/versi-nama.txt)
GLIBC=2.35
if [ "${1:-}" != "--paket" ]; then
  export PATH="$(ls -d "$HOME"/tools/zig-x86_64-linux-* | tail -1):$(ls -d "$HOME"/tools/cargo-zigbuild-* | tail -1):$PATH"
  nice -n 10 cargo zigbuild --release -p pdfcraft --target x86_64-unknown-linux-gnu.$GLIBC
fi
BIN=target/x86_64-unknown-linux-gnu/release/pdfcraft
OUT=rilis-desktop
IKON=assets/pdfworld/app-icon
ID=com.seaghostcreative.pdfworld
[ -x "$BIN" ] || { echo "belum ada $BIN" >&2; exit 1; }
mkdir -p "$OUT"; tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

# akar berkas bersama (dipakai tar.gz dan deb)
akar() { # $1 = prefix
  install -Dm755 "$BIN" "$1/bin/pdfworld"
  install -Dm644 packaging/pdfworld/$ID.desktop "$1/share/applications/$ID.desktop"
  for n in 16 32 48 64 128 256 512; do install -Dm644 "$IKON/pdfworld-$n.png" "$1/share/icons/hicolor/${n}x${n}/apps/$ID.png"; done
  for f in LICENSE-MIT LICENSE-APACHE NOTICE README.md; do install -Dm644 "$f" "$1/share/doc/pdfworld/$f"; done
}
strip_bin() { strip --strip-unneeded "$1/bin/pdfworld" 2>/dev/null || true; }

# --- tar.gz ---
T="$tmp/PdfWorld-$VERSI-linux-x86_64"; akar "$T"; strip_bin "$T"
cat > "$T/pasang.sh" <<'SH'
#!/usr/bin/env bash
# Pasang PdfWorld untuk pengguna ini (tanpa sudo) ke ~/.local, lengkap dengan menu & ikon.
# Hapus: bash pasang.sh --hapus
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); P="$HOME/.local"; ID=com.seaghostcreative.pdfworld
if [ "${1:-}" = "--hapus" ]; then
  rm -f "$P/bin/pdfworld" "$P/share/applications/$ID.desktop" 
  rm -f "$P"/share/icons/hicolor/*/apps/$ID.png; rm -rf "$P/share/doc/pdfworld"; echo "PdfWorld dihapus."; exit 0; fi
mkdir -p "$P"; cp -r "$D/bin" "$D/share" "$P/"
command -v update-desktop-database >/dev/null && update-desktop-database "$P/share/applications" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$P/share/icons/hicolor" 2>/dev/null || true
echo "PdfWorld terpasang: cari 'PdfWorld' di menu, atau jalankan $P/bin/pdfworld"
SH
chmod 755 "$T/pasang.sh"
tar -C "$tmp" -czf "$OUT/PdfWorld-$VERSI-linux-x86_64.tar.gz" "PdfWorld-$VERSI-linux-x86_64"

# --- deb ---
D="$tmp/deb"; akar "$D/usr"; strip_bin "$D/usr"
mkdir -p "$D/DEBIAN"
UKURAN=$(du -sk "$D/usr" | cut -f1)
cat > "$D/DEBIAN/control" <<CTL
Package: pdfworld
Version: $VERSI
Section: graphics
Priority: optional
Architecture: amd64
Maintainer: Seaghost Creative <halo@seaghostcreative.com>
Installed-Size: $UKURAN
Depends: libc6 (>= $GLIBC), libgcc-s1, libxkbcommon0, libxkbcommon-x11-0, libvulkan1 | libegl1
Recommends: libwayland-client0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, mesa-vulkan-drivers, xdg-desktop-portal, cups-client
Homepage: https://aplikasi.seaghostcreative.com/pdfworld/
Description: PDF app by Seaghost Creative, based on PdfCraft
 Read, comment, fill and sign forms, organize, combine, compress and protect PDFs.
 Based on PdfCraft by the ArtCraft team (not affiliated). MIT OR Apache-2.0.
CTL
printf '#!/bin/sh\nset -e\ncommand -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true\n' > "$D/DEBIAN/postinst"
chmod 755 "$D/DEBIAN/postinst"
dpkg-deb --root-owner-group -Zxz --build "$D" "$OUT/PdfWorld-$VERSI-linux-x86_64.deb" >/dev/null
(cd "$OUT" && ls -la PdfWorld-$VERSI-linux-* && sha256sum PdfWorld-$VERSI-linux-*)
