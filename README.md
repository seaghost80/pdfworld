<div align="center">

<img src="assets/pdfworld/pdfworld-mark.svg" alt="PdfWorld" width="120">

# PdfWorld

**A free PDF viewer and editor for Android phones, Windows and Linux.**

**English** · [Bahasa Indonesia](README.id.md)

</div>

---

> **PdfWorld is not an original Seaghost Creative project.** It is an Android adaptation of
> **[PdfCraft](https://github.com/storytold/pdfcraft)**, the open-source PDF application made by the
> **ArtCraft team and community**. The PDF engine, the editing tools and most of the code in this
> repository are theirs. Seaghost Creative added the Android shell (phone layout, touch and keyboard
> input, file access, in-app updates) and publishes the app as PdfWorld.
>
> PdfWorld is **not affiliated with, sponsored or endorsed by the ArtCraft team**. Please report
> PdfWorld problems here, not to the PdfCraft project.

## What it does

- Read PDFs: smooth scrolling, zoom, search, bookmarks
- Highlight, comment and draw on pages
- Fill in forms and add a signature
- Edit text in existing PDFs
- Organize pages: rotate, reorder, delete, extract; merge several PDFs into one
- Compress PDFs and protect them with a password
- No account, no subscription; files are never uploaded anywhere
- English and Indonesian interface

Android: Android 12 or newer on a 64-bit (arm64) phone. Windows: Windows 10/11, 64-bit. Linux: 64-bit (x86_64), Ubuntu 22.04 / Debian 12 or newer.

## Download

The signed APK and the Windows and Linux downloads are on [aplikasi.seaghostcreative.com/pdfworld](https://aplikasi.seaghostcreative.com/pdfworld/) and in [GitHub Releases](https://github.com/seaghost80/pdfworld/releases).
The app offers new versions itself through an update banner.

## Code

| Path | What it is |
|---|---|
| `apps/pdfworld-android/` | **PdfWorld's Android shell** (Seaghost Creative): Rust host for the egui UI, phone layout (home, files, tools bar), Java activity, file access (SAF), updater |
| `vendor-android/` | Small Android patches to winit, arboard, rfd and craft-libs needed by the shell |
| `crates/`, `apps/pdfcraft*`, `assets/` | **PdfCraft** by the ArtCraft team, with small changes for the phone (touch, keyboard, Android-only paths behind `cfg(target_os = "android")`) |
| `docs/PDFCRAFT-README.md` | The original PdfCraft README |

Build instructions for the Android app: [`apps/pdfworld-android/README.md`](apps/pdfworld-android/README.md). Windows and Linux: [`packaging/pdfworld/README.md`](packaging/pdfworld/README.md) (the desktop PdfWorld is the PdfCraft desktop app with PdfWorld's name, icon and links).
The release signing key is not in this repository.

## License

Same as PdfCraft: **MIT OR Apache-2.0**, at your option ([`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE)). PdfCraft is copyright © 2026 ArtCraft Team and the PdfCraft
contributors; PdfWorld's changes are copyright © 2026 Seaghost Creative under the same license.
Bundled third-party material (fonts, icons, vendored crates) keeps its own license, listed in
[`NOTICE`](NOTICE) and [`ATTRIBUTION.md`](ATTRIBUTION.md).

The ArtCraft name and logos are trademarks of the ArtCraft Team and are not part of this license.
As PdfCraft's brand terms require for modified versions, the ArtCraft logos have been removed from
this repository and replaced by PdfWorld's own mark.

---

<div align="center">

Android adaptation by **Seaghost Creative** · Based on **PdfCraft** by the ArtCraft team

</div>
