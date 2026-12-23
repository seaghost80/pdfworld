# PdfWorld for Windows and Linux

The desktop PdfWorld is the PdfCraft desktop app (`apps/pdfcraft`) with PdfWorld's name, icon and links:
window title, About, Help links, no ArtCraft Discord button or community card, and Help ▸ Check for
updates opens https://aplikasi.seaghostcreative.com/pdfworld/ (PdfCraft's self-updater is not used).
The version name is shared with the Android app (`apps/pdfworld-android/versi-nama.txt`).

## Build

Linux (x86_64), on Linux:

    cargo build --release -p pdfcraft
    bash packaging/pdfworld/paket-linux.sh      # -> rilis/PdfWorld-<version>-linux-x86_64.{tar.gz,deb}

Windows (x86_64), cross-compiled on Linux with [llvm-mingw](https://github.com/mstorsjo/llvm-mingw)
unpacked in `~/tools/` and `rustup target add x86_64-pc-windows-gnullvm`:

    bash packaging/pdfworld/paket-windows.sh    # -> rilis/PdfWorld-<version>-windows-x86_64.zip (portable)

Output goes to `rilis-desktop/` (not in git).
