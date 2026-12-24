#!/usr/bin/env bash
# Controlli del workspace Rust, un crate alla volta per tenere bassa la RAM.
# Uso: tests/run_all_tests.sh [crate ...]   (senza argomenti: tutti i crate)
set -euo pipefail
cd "$(dirname "$0")/.."

crates=("$@")
if [ ${#crates[@]} -eq 0 ]; then
  mapfile -t crates < <(find crates -mindepth 1 -maxdepth 1 -type d -printf '%f\n' | sort)
fi

saltati=()

# L'aiutante di LibreHardwareMonitor è C#: i controlli di ip-sensors compilano ed eseguono
# anche le sue prove e la catena vera aiutante-client, con hardware simulato.
aiutante_libre() {
  echo "== aiutante LibreHardwareMonitor (C#)"
  if ! command -v dotnet >/dev/null; then
    saltati+=("aiutante C# (manca dotnet)")
    echo "SALTATO: dotnet non trovato, aiutante C# non compilato né provato"
    return
  fi
  local progetto
  for progetto in InfoPanel.Sensors.Libre.Tests InfoPanel.Sensors.Libre; do
    dotnet build -c Release "dotnet/$progetto" --nologo -v quiet --disable-build-servers
  done
  local uscita="bin/Release/net8.0/win-x64"
  dotnet "dotnet/InfoPanel.Sensors.Libre.Tests/$uscita/InfoPanel.Sensors.Libre.Tests.dll"
  IP_LIBRE_SIMULATE=1 \
    IP_LIBRE_HELPER="$PWD/dotnet/InfoPanel.Sensors.Libre/$uscita/InfoPanel.Sensors.Libre.dll" \
    cargo test -p ip-sensors -j 4 --test libre_live -- --ignored
}

# L'host dei plugin è C#: i controlli di ip-plugins compilano quello originale dai suoi
# sorgenti, col plugin di prova, e lo fanno guidare dal gestore Rust.
host_plugin() {
  echo "== host dei plugin (C#)"
  if ! command -v dotnet >/dev/null; then
    saltati+=("host dei plugin C# (manca dotnet)")
    echo "SALTATO: dotnet non trovato, host C# non compilato né provato"
    return
  fi
  local progetto
  for progetto in plugin-host plugin-wire/plugin; do
    dotnet build -c Release "tools/oracle/$progetto" --nologo -v quiet --disable-build-servers
  done
  local uscita="bin/Release/net8.0"
  IP_PLUGIN_HOST="$PWD/tools/oracle/plugin-host/$uscita/InfoPanel.Plugins.Host.dll" \
    IP_PLUGIN_DLL="$PWD/tools/oracle/plugin-wire/plugin/$uscita/WirePlugin.dll" \
    cargo test -p ip-plugins -j 4 --test host_live -- --ignored
}

# Un crate con codice di Windows: ogni feature si compila da sola, e il codice
# di Windows, la piattaforma principale, si controlla con cargo-xwin.
platform_checks() {
  local crate=$1 feature
  local features
  features=$(sed -n '/^\[features\]/,/^\[[a-z]/s/^\([a-z0-9_-]*\) *=.*/\1/p' "crates/$crate/Cargo.toml")
  for feature in $features; do
    echo "== clippy $crate, solo $feature"
    cargo clippy -p "$crate" --no-default-features --features "$feature" -j 4 -- -D warnings
  done
  if ! cargo xwin --version >/dev/null 2>&1; then
    saltati+=("$crate su Windows (manca cargo-xwin)")
    return 0
  fi
  local windows=(--target x86_64-pc-windows-msvc -p "$crate" -j 4)
  echo "== clippy $crate, Windows"
  cargo xwin clippy "${windows[@]}" --all-targets -- -D warnings
  for feature in $features; do
    echo "== clippy $crate, Windows, solo $feature"
    cargo xwin clippy "${windows[@]}" --no-default-features --features "$feature" -- -D warnings
  done
  # Some tests only exist on Windows; wine is enough to run them.
  if ! command -v wine >/dev/null 2>&1; then
    saltati+=("test di $crate su Windows (manca wine)")
    return 0
  fi
  echo "== test $crate, Windows (wine)"
  cargo xwin test "${windows[@]}"
}

echo "== fmt"
cargo fmt --all -- --check

for crate in "${crates[@]}"; do
  echo "== clippy $crate"
  cargo clippy -p "$crate" --all-targets -j 4 -- -D warnings
  echo "== test $crate"
  cargo test -p "$crate" -j 4
  if [ "$crate" = ip-sensors ]; then
    aiutante_libre
  fi
  if [ "$crate" = ip-plugins ]; then
    host_plugin
  fi
  if grep -q "cfg(windows)" "crates/$crate/Cargo.toml"; then
    platform_checks "$crate"
  fi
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
if [ ${#saltati[@]} -ne 0 ]; then
  echo "SALTATI: ${saltati[*]}"
fi
echo "TUTTO VERDE: ${crates[*]}"
