#!/usr/bin/env bash
# Rebuilds Copied.g.cs: header.cs.txt plus verbatim line ranges of InfoPanel/HWHash/HWHash.cs.
set -euo pipefail
cd "$(dirname "$0")"
src=../../../InfoPanel/HWHash/HWHash.cs
{
  cat header.cs.txt
  for r in 276,298 300,332 334,371 373,434 437,472 507,514 525,565 600,641 643,710 712,723; do
    echo "    // --- HWHash.cs:${r/,/-}"
    sed -n "${r}p" "$src" | tr -d '\r'
    echo
  done
  echo "}"
} > Copied.g.cs
