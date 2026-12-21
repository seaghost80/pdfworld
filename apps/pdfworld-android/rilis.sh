#!/usr/bin/env bash
# Membangun PdfWorld: pustaka Rust (arm64) -> strip -> APK situs (flavor langsung) + AAB Play (flavor play),
# keduanya ditandatangani ~/kunci/pdfworld.keystore. Hasil di apps/pdfworld-android/rilis/.
# Pakai:  bash apps/pdfworld-android/rilis.sh            (Rust + Gradle)
#         bash apps/pdfworld-android/rilis.sh --java     (hanya Gradle; libmain.so yang ada dipakai)
set -euo pipefail
cd "$(dirname "$0")"
APP=$PWD
ROOT=$(cd ../.. && pwd)
export PATH=$HOME/.cargo/bin:$PATH
export ANDROID_NDK_HOME=$HOME/opt/android/ndk/30.0.16248370
export JAVA_HOME=$HOME/opt/jdk17
export CRAFT_I18N_DIR=$HOME/build/craft-i18n
export CARGO_PROFILE_RELEASE_DEBUG=false
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
BT=$HOME/opt/android/build-tools/36.1.0
KODE=$(tr -d '[:space:]' < versi-kode.txt)
NAMA=$(tr -d '[:space:]' < versi-nama.txt)
echo "== PdfWorld $NAMA (kode $KODE)"

if [ "${1:-}" != "--java" ]; then
  (cd "$ROOT" && nice -n 19 cargo ndk -t arm64-v8a -P 31 -o apps/pdfworld-android/jniLibs build --release -p pdfworld-android)
  "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip jniLibs/arm64-v8a/libmain.so
fi
ls -la jniLibs/arm64-v8a/libmain.so

(cd android && nice -n 19 ./gradlew --no-daemon -q assembleLangsungRelease bundlePlayRelease)

mkdir -p rilis
cp android/app/build/outputs/apk/langsung/release/app-langsung-release.apk rilis/pdfworld.apk
cp android/app/build/outputs/bundle/playRelease/app-play-release.aab rilis/pdfworld-play.aab

echo "== periksa"
"$BT"/aapt2 dump badging rilis/pdfworld.apk | sed -n 1p
SIDIK=$(grep -o 'SHA256: .*' ~/kunci/pdfworld.sha256.txt | sed 's/SHA256: //; s/://g' | tr 'A-F' 'a-f')
APK_SIDIK=$(PATH=$JAVA_HOME/bin:$PATH "$BT"/apksigner verify --print-certs rilis/pdfworld.apk | grep 'SHA-256 digest' | sed -n 1p | awk '{print $NF}')
AAB_SIDIK=$("$JAVA_HOME"/bin/keytool -printcert -jarfile rilis/pdfworld-play.aab | grep 'SHA256:' | sed -n 1p | sed 's/.*SHA256: //; s/://g' | tr 'A-F' 'a-f')
echo "kunci : $SIDIK"; echo "apk   : $APK_SIDIK"; echo "aab   : $AAB_SIDIK"
[ "$SIDIK" = "$APK_SIDIK" ] && [ "$SIDIK" = "$AAB_SIDIK" ] || { echo "TANDA TANGAN TIDAK COCOK"; exit 1; }
SHA=$(sha256sum rilis/pdfworld.apk | cut -d' ' -f1)
printf '{"versi":"%s","kode":%s,"sha256":"%s"}\n' "$NAMA" "$KODE" "$SHA" > rilis/versi.json
printf '{"kode":%s,"nama":"%s","url":"https://aplikasi.seaghostcreative.com/hitung?f=pdfworld-%s.apk","catatan":"%s"}\n' "$KODE" "$NAMA" "$KODE" "${CATATAN:-}" > rilis/pdfworld-versi.json
ls -la rilis
echo "== selesai"
