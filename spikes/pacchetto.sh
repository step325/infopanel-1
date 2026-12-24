#!/usr/bin/env bash
# Raccoglie in dist/ gli eseguibili già compilati delle prove e crea lo zip da mandare.
set -euo pipefail

prove="$(cd "$(dirname "$0")" && pwd)"
dist="$prove/../dist"
kit="$dist/kit-prova"

mkdir -p "$kit"
copia() {
    cp "$prove/$1/target/x86_64-pc-windows-msvc/release/$1.exe" "$kit/$2.exe"
}
copia s1-skia-xwin 1-disegno
copia s3-overlay 2-overlay
copia s4-egui 3-interfaccia
copia s5-dispositivi 4-dispositivi
# BOM e fine riga Windows: il Blocco note mostra bene le lettere accentate.
{ printf '\xef\xbb\xbf'; sed 's/$/\r/' "$prove/LEGGIMI.txt"; } > "$kit/LEGGIMI.txt"

rm -f "$dist/kit-prova-amico.zip"
(cd "$dist" && python3 -I -m zipfile -c kit-prova-amico.zip kit-prova &&
    python3 -I -m zipfile -l kit-prova-amico.zip)
