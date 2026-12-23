#!/usr/bin/env bash
# Controlli del workspace Rust, un crate alla volta per tenere bassa la RAM.
# Uso: tests/run_all_tests.sh [crate ...]   (senza argomenti: tutti i crate)
set -euo pipefail
cd "$(dirname "$0")/.."

crates=("$@")
if [ ${#crates[@]} -eq 0 ]; then
  mapfile -t crates < <(find crates -mindepth 1 -maxdepth 1 -type d -printf '%f\n' | sort)
fi

echo "== fmt"
cargo fmt --all -- --check

for crate in "${crates[@]}"; do
  echo "== clippy $crate"
  cargo clippy -p "$crate" --all-targets -j 4 -- -D warnings
  echo "== test $crate"
  cargo test -p "$crate" -j 4
done

echo "== audit"
cargo audit

echo "== righe per file (massimo 200)"
lunghi=$(find crates -name '*.rs' -not -path '*/target/*' -exec wc -l {} + | awk '$2 != "total" && $2 != "totale" && $1 > 200 {print}')
if [ -n "$lunghi" ]; then
  echo "$lunghi"
  echo "ERRORE: file oltre 200 righe" >&2
  exit 1
fi
echo "TUTTO VERDE: ${crates[*]}"
