# PdfWorld for Android: building

The Android shell of PdfWorld (package `com.seaghostcreative.pdfworld`): a Rust library
(`libmain.so`, egui on winit's Android backend) loaded by a small Java activity.

| File | What it does |
|---|---|
| `src/lib.rs` | Entry point, touch and keyboard input, one-finger scrolling |
| `src/phone.rs` | Phone layout: Home, Files and the tools bar over the PdfCraft editor |
| `src/saf.rs`, `src/files.rs` | Opening and saving through Android's Storage Access Framework |
| `src/pembaruan.rs` | In-app update banner |
| `android/` | Gradle project: activity, SAF bridge, text prompt, icons |
| `rilis.sh` | Release build: Rust library, APK (`langsung` flavor) and Play bundle (`play` flavor) |

## Requirements

- Rust with the `aarch64-linux-android` target and [`cargo-ndk`](https://github.com/bbqsrc/cargo-ndk)
- Android NDK (tested with 30.0.16248370), Android SDK build-tools 36.1.0, JDK 17
- A checkout of [storytold/craft-i18n](https://github.com/storytold/craft-i18n) at the commit in
  `craft-i18n.rev`, pointed to by `CRAFT_I18N_DIR`

## Steps

```sh
bash vendor-android/siapkan.sh        # craft-libs at the pinned rev + the Android clipboard patch
export ANDROID_NDK_HOME=/path/to/ndk CRAFT_I18N_DIR=/path/to/craft-i18n
cargo ndk -t arm64-v8a -P 31 -o apps/pdfworld-android/jniLibs build --release -p pdfworld-android
cd apps/pdfworld-android/android && ./gradlew assembleLangsungDebug
```

`rilis.sh` does the same for a signed release. It reads the signing key from
`~/kunci/pdfworld.keystore.txt` (`KEYSTORE=`, `ALIAS=`, `SANDI=`), which is not in this repository;
without it, build a debug APK as above.

Version code and name: `versi-kode.txt`, `versi-nama.txt`.
