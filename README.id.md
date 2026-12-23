<div align="center">

<img src="assets/pdfworld/pdfworld-mark.svg" alt="PdfWorld" width="120">

# PdfWorld

**Penampil dan penyunting PDF gratis untuk HP Android, Windows, dan Linux.**

[English](README.md) · **Bahasa Indonesia**

</div>

---

> **PdfWorld bukan proyek murni Seaghost Creative.** PdfWorld adalah adaptasi Android dari
> **[PdfCraft](https://github.com/storytold/pdfcraft)**, aplikasi PDF open-source buatan
> **tim dan komunitas ArtCraft**. Mesin PDF, alat penyuntingan, dan sebagian besar kode di repositori
> ini adalah karya mereka. Seaghost Creative menambahkan lapisan Android (tata letak HP, sentuhan dan
> keyboard, akses berkas, pembaruan dari dalam app) dan menerbitkannya sebagai PdfWorld.
>
> PdfWorld **tidak berafiliasi dengan, tidak disponsori, dan tidak didukung oleh tim ArtCraft**.
> Laporkan masalah PdfWorld di sini, bukan ke proyek PdfCraft.

## Fitur

- Baca PDF: gulir mulus, perbesar, cari, penanda
- Sorot, beri komentar, dan coret di halaman
- Isi formulir dan bubuhkan tanda tangan
- Sunting teks di PDF yang sudah ada
- Atur halaman: putar, urutkan ulang, hapus, ekstrak; gabungkan beberapa PDF
- Kecilkan ukuran PDF dan lindungi dengan sandi
- Tanpa akun, tanpa langganan; berkas tidak pernah diunggah ke mana pun
- Tampilan bahasa Inggris dan Indonesia

Android: Android 12 ke atas di HP 64-bit (arm64). Windows: Windows 10/11 64-bit. Linux: 64-bit (x86_64), Ubuntu 22.04 / Debian 12 atau lebih baru.

## Unduh

APK bertanda tangan serta unduhan Windows dan Linux ada di [aplikasi.seaghostcreative.com/pdfworld](https://aplikasi.seaghostcreative.com/pdfworld/) dan di [GitHub Releases](https://github.com/seaghost80/pdfworld/releases).
Versi baru ditawarkan dari dalam app lewat banner pembaruan.

## Kode

| Jalur | Isinya |
|---|---|
| `apps/pdfworld-android/` | **Lapisan Android PdfWorld** (Seaghost Creative): host Rust untuk UI egui, tata letak HP (Beranda, File, bilah Alat), activity Java, akses berkas (SAF), pembaruan |
| `vendor-android/` | Tambalan kecil Android untuk winit, arboard, rfd, dan craft-libs |
| `crates/`, `apps/pdfcraft*`, `assets/` | **PdfCraft** karya tim ArtCraft, dengan sedikit perubahan untuk HP (sentuhan, keyboard, jalur khusus Android di balik `cfg(target_os = "android")`) |
| `docs/PDFCRAFT-README.md` | README asli PdfCraft |

Cara membangun app Android: [`apps/pdfworld-android/README.md`](apps/pdfworld-android/README.md). Windows dan Linux: [`packaging/pdfworld/README.md`](packaging/pdfworld/README.md) (PdfWorld desktop = app desktop PdfCraft dengan nama, ikon, dan tautan PdfWorld).
Kunci tanda tangan rilis tidak ada di repositori ini.

## Lisensi

Sama dengan PdfCraft: **MIT ATAU Apache-2.0**, silakan pilih ([`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE)). Hak cipta PdfCraft © 2026 ArtCraft Team dan kontributor PdfCraft;
perubahan PdfWorld © 2026 Seaghost Creative dengan lisensi yang sama. Materi pihak ketiga (font,
ikon, crate yang disertakan) tetap memakai lisensinya sendiri, tercantum di [`NOTICE`](NOTICE) dan
[`ATTRIBUTION.md`](ATTRIBUTION.md).

Nama dan logo ArtCraft adalah merek dagang ArtCraft Team dan tidak termasuk dalam lisensi ini.
Sesuai syarat merek PdfCraft untuk versi ubahan, logo ArtCraft sudah dihapus dari repositori ini
dan diganti logo PdfWorld sendiri.

---

<div align="center">

Adaptasi Android oleh **Seaghost Creative** · Berbasis **PdfCraft** karya tim ArtCraft

</div>
