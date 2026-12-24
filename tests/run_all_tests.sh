#!/usr/bin/env bash
# Controlli del workspace Rust, un crate alla volta per tenere bassa la RAM.
# Uso: tests/run_all_tests.sh [crate ...]   (senza argomenti: tutti i crate)
set -euo pipefail
cd "$(dirname "$0")/.."

crates=("$@")
if [ ${#crates[@]} -eq 0 ]; then
  mapfile -t crates < <(find crates -mindepth 1 -maxdepth 1 -type d -printf '%f\n' | sort)
fi

# L'aiutante di LibreHardwareMonitor è C#: i controlli di ip-sensors compilano ed eseguono
# anche le sue prove e la catena vera aiutante-client, con hardware simulato.
saltato=""
aiutante_libre() {
  echo "== aiutante LibreHardwareMonitor (C#)"
  if ! command -v dotnet >/dev/null; then
    saltato+=" (SALTATO: aiutante C#, dotnet non trovato)"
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
    saltato+=" (SALTATO: host dei plugin C#, dotnet non trovato)"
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

# Il codice Windows di ip-plugins (src/host/windows, src/image/windows.rs) su Linux non è
# compilato né da clippy né dai test: si controlla per il target Windows. Le sue prove
# (tests/host_windows.rs, tests/image_windows.rs) qui sono vuote e non provano nulla.
codice_windows() {
  echo "== clippy Windows ip-plugins"
  if command -v cargo-xwin >/dev/null; then
    cargo xwin clippy -p ip-plugins --all-targets --target x86_64-pc-windows-msvc -j 4 -- -D warnings
  else
    saltato+=" (SALTATO: codice Windows di ip-plugins, cargo-xwin non trovato)"
    echo "SALTATO: cargo-xwin non trovato, codice Windows non compilato"
  fi
  if [ "$(uname -s)" = Linux ]; then
    saltato+=" (SALTATO: prove host_windows e image_windows, girano solo su Windows)"
    echo "SALTATO: tests/host_windows.rs e tests/image_windows.rs non provano nulla fuori da Windows"
  fi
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
    codice_windows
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
echo "TUTTO VERDE: ${crates[*]}$saltato"
