#!/usr/bin/env bash
# Membuat ulang vendor-android/craft-libs: craft-libs di rev yang dipakai PdfCraft + tambalan
# clipboard Android (craft-libs-android.patch). arboard/ dan rfd/ sudah ada di git.
set -euo pipefail
cd "$(dirname "$0")"
REV=9888a585552d872ec94734daf064f96a0a25c41e
[ -d craft-libs ] && { echo "craft-libs sudah ada"; exit 0; }
git clone --filter=blob:none https://github.com/storytold/craft-libs craft-libs
git -C craft-libs checkout -q "$REV"
git -C craft-libs apply ../craft-libs-android.patch
echo "siap: craft-libs @ $REV + tambalan Android"
