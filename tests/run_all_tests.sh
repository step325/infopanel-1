#!/usr/bin/env bash
# Controlli del workspace Rust, un crate alla volta per tenere bassa la RAM.
# Uso: tests/run_all_tests.sh [crate ...]   (senza argomenti: tutti i crate)
set -euo pipefail
cd "$(dirname "$0")/.."
# Nessuna prova apre finestre sullo schermo dell'utente, nemmeno quelle sotto Wine.
unset DISPLAY WAYLAND_DISPLAY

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

# La distribuzione .NET per Windows: packaging/windows/build-dotnet.sh, poi le prove sul suo
# risultato. Con Wine l'host distribuito viene anche avviato davvero con i plugin inclusi:
# dice cosa fa Wine, non cosa fa Windows.
distribuzione_windows() {
  echo "== distribuzione .NET per Windows"
  if ! command -v dotnet >/dev/null; then
    saltato+=" (SALTATO: distribuzione .NET, dotnet non trovato)"
    echo "SALTATO: dotnet non trovato, distribuzione .NET non costruita"
    return
  fi
  local registro="$PWD/target/build-dotnet.log"
  mkdir -p target
  if ! packaging/windows/build-dotnet.sh >"$registro" 2>&1; then
    cat "$registro"
    return 1
  fi
  sed -n '/^== totals/,$p' "$registro"
  IP_DIST="$PWD/target/windows-dist" cargo test -p ip-plugins -j 4 --test dist -- --ignored
  if [ "$(uname -s)" != Linux ]; then
    return
  fi
  if command -v wine >/dev/null && command -v cargo-xwin >/dev/null; then
    host_sotto_wine
  else
    saltato+=" (SALTATO: host distribuito non avviato, manca wine o cargo-xwin)"
    echo "SALTATO: host distribuito non avviato, manca wine o cargo-xwin"
  fi
}

percorso_wine() {
  printf 'Z:%s' "$(printf '%s' "$1" | tr '/' '\\')"
}

# Prepara il prefisso di Wine delle prove: va chiamata in una sotto-shell.
prefisso_wine() {
  export WINEPREFIX="$PWD/target/wine-dist" WINEDEBUG=-all
  mkdir -p target
  # Il prefisso nasce senza Mono e Gecko (niente richieste di scaricarli); poi mscoree
  # deve restare attivo, perché Wine gli affida le librerie .NET di solo IL.
  [ -d "$WINEPREFIX" ] || WINEDLLOVERRIDES="mscoree,mshtml=" wineboot -i >/dev/null 2>&1
  unset WINEDLLOVERRIDES
}

# Un prefisso in cui Wine usa il driver grafico nullo: senza, senza schermo non crea
# nemmeno una finestra nascosta, e con lo schermo metterebbe l'icona di prova nella barra
# dell'utente. Lo usano ip-platform e ip-overlay, gli altri crate restano sul loro. In una
# sotto-shell.
prefisso_wine_senza_schermo() {
  export WINEPREFIX="$PWD/target/wine-null" WINEDEBUG=-all
  mkdir -p target
  [ ! -d "$WINEPREFIX" ] || return 0
  WINEDLLOVERRIDES="mscoree,mshtml=" wineboot -i >/dev/null 2>&1
  wine reg add 'HKCU\Software\Wine\Drivers' /v Graphics /d null /f >/dev/null 2>&1
  wineserver -k >/dev/null 2>&1 || true
}

host_sotto_wine() {
  local lavoro="$PWD/target/dotnet-work" plugin
  dotnet build -c Release tools/oracle/plugin-frameworks --artifacts-path "$lavoro" \
    --nologo -v quiet --disable-build-servers
  plugin="$lavoro/bin/FrameworksPlugin/release_win-x64/FrameworksPlugin.dll"
  (
    prefisso_wine
    IP_DIST="$(percorso_wine "$PWD/target/windows-dist")" \
      IP_PLUGIN_FRAMEWORKS="$(percorso_wine "$plugin")" \
      timeout 600 cargo xwin test -p ip-plugins --target x86_64-pc-windows-msvc -j 4 \
      --test dist -- --ignored --test-threads=1
    wineserver -k >/dev/null 2>&1 || true
  )
  saltato+=" (host distribuito e suoi plugin avviati SOLO SOTTO WINE)"
}

# Il codice Windows di ip-plugins (src/host/windows, src/image/windows.rs) su Linux non è
# compilato né da clippy né dai test: si controlla per il target Windows. Le sue prove
# (tests/host_windows.rs, tests/image_windows.rs) su Linux sono vuote: girano sotto Wine.
codice_windows() {
  echo "== clippy Windows ip-plugins"
  if command -v cargo-xwin >/dev/null; then
    cargo xwin clippy -p ip-plugins --all-targets --target x86_64-pc-windows-msvc -j 4 -- -D warnings
  else
    saltato+=" (SALTATO: codice Windows di ip-plugins, cargo-xwin non trovato)"
    echo "SALTATO: cargo-xwin non trovato, codice Windows non compilato"
  fi
  if [ "$(uname -s)" = Linux ]; then
    prove_windows_sotto_wine
  fi
}

prove_windows_sotto_wine() {
  echo "== prove Windows di ip-plugins sotto Wine"
  if ! command -v wine >/dev/null || ! command -v cargo-xwin >/dev/null; then
    saltato+=" (SALTATO: prove host_windows e image_windows, manca wine o cargo-xwin)"
    echo "SALTATO: manca wine o cargo-xwin, tests/host_windows.rs e image_windows.rs non provati"
    return
  fi
  (
    prefisso_wine
    timeout 600 cargo xwin test -p ip-plugins --target x86_64-pc-windows-msvc -j 4 \
      --test host_windows --test image_windows
    wineserver -k >/dev/null 2>&1 || true
  )
  saltato+=" (host_windows e image_windows provate SOLO SOTTO WINE, albero dei processi escluso)"
}

# Un crate con codice di Windows: ogni feature si compila da sola, e il codice di Windows,
# la piattaforma principale, si controlla con cargo-xwin e si prova sotto Wine.
controlli_piattaforma() {
  local crate=$1 feature features
  features=$(sed -n '/^\[features\]/,/^\[[a-z]/s/^\([a-z0-9_-]*\) *=.*/\1/p' "crates/$crate/Cargo.toml")
  for feature in $features; do
    echo "== clippy $crate, solo $feature"
    cargo clippy -p "$crate" --no-default-features --features "$feature" -j 4 -- -D warnings
  done
  if ! command -v cargo-xwin >/dev/null; then
    saltato+=" (SALTATO: codice Windows di $crate, cargo-xwin non trovato)"
    echo "SALTATO: cargo-xwin non trovato, codice Windows di $crate non compilato"
    return
  fi
  local windows=(--target x86_64-pc-windows-msvc -p "$crate" -j 4)
  echo "== clippy $crate, Windows"
  cargo xwin clippy "${windows[@]}" --all-targets -- -D warnings
  for feature in $features; do
    echo "== clippy $crate, Windows, solo $feature"
    cargo xwin clippy "${windows[@]}" --no-default-features --features "$feature" -- -D warnings
  done
  if ! command -v wine >/dev/null; then
    saltato+=" (SALTATO: prove Windows di $crate, wine non trovato)"
    echo "SALTATO: wine non trovato, prove Windows di $crate non eseguite"
    return
  fi
  echo "== test $crate, Windows (wine)"
  (
    # ip-overlay crea la finestra nascosta di controllo: serve il driver grafico nullo.
    if [ "$crate" = ip-platform ] || [ "$crate" = ip-overlay ]; then
      prefisso_wine_senza_schermo
    else
      prefisso_wine
    fi
    # Come sul sistema di sviluppo: le prove di ip-app leggono gli SVG con l'aiutante.
    if [ "$crate" = ip-app ]; then
      cargo xwin build --target x86_64-pc-windows-msvc -p ip-svg -j 4
    fi
    timeout 900 cargo xwin test "${windows[@]}"
    wineserver -k >/dev/null 2>&1 || true
    if [ "$crate" = ip-platform ]; then
      apertura_sotto_wine
    fi
    if [ "$crate" = ip-app ]; then
      sistema_sotto_wine
    fi
  )
  saltato+=" (prove Windows di $crate eseguite SOLO SOTTO WINE)"
  prove_con_finestre "$crate"
}

# Il programma dietro il thread di sistema vero, con i messaggi di Windows mandati alla
# sua finestra: serve il driver grafico nullo. Nella sotto-shell delle prove di ip-app.
sistema_sotto_wine() {
  echo "== eventi di sistema di ip-app sotto Wine"
  wineserver -k >/dev/null 2>&1 || true
  prefisso_wine_senza_schermo
  timeout 600 cargo xwin test --target x86_64-pc-windows-msvc -p ip-app -j 4 \
    --test system_windows -- --ignored
  wineserver -k >/dev/null 2>&1 || true
}

# L'apertura tramite la shell, una prova alla volta: con l'Esplora file di Wine, poi
# impedendogli di partire. Nella sotto-shell che ha già scelto il prefisso.
apertura_sotto_wine() {
  local prova=(--target x86_64-pc-windows-msvc -p ip-platform -j 4 --test open_windows
    -- --ignored --exact)
  echo "== apertura sotto Wine, con e senza Esplora file"
  timeout 600 cargo xwin test "${prova[@]}" wine_explorer_takes_the_request_and_starts_nothing
  wineserver -k >/dev/null 2>&1 || true
  WINEDLLOVERRIDES="explorer.exe=d" timeout 600 cargo xwin test "${prova[@]}" \
    without_the_shell_of_the_user_nothing_is_opened
  wineserver -k >/dev/null 2>&1 || true
}

# Le prove che aprono finestre vere e muovono il mouse sono #[ignore]: il runner non le
# esegue, e il codice che provano è solo compilato e controllato da clippy.
prove_con_finestre() {
  local file="crates/$1/tests/real_windows.rs" quante
  [ -f "$file" ] || return 0
  quante=$(grep -c '^#\[ignore' "$file" || true)
  [ "$quante" -gt 0 ] || return 0
  echo "SALTATE: $quante prove con finestre vere in $file (comando in testa al file)"
  saltato+=" (SALTATE: $quante prove con finestre vere di $1, comando in testa a $file)"
}

# Le prove di ip-video e di ip-render con file veri escono subito, e passano, se ffmpeg
# non c'è.
prove_video() {
  if ! command -v ffmpeg >/dev/null; then
    saltato+=" (SALTATO: prove video, ffmpeg non trovato)"
    echo "SALTATO: ffmpeg non trovato, nessun video provato"
  elif ! command -v ffprobe >/dev/null; then
    saltato+=" (SALTATO: lettura con ffprobe, non trovato)"
    echo "SALTATO: ffprobe non trovato, lettura dei video provata solo con ffmpeg"
  fi
}

echo "== collegamenti"
python3 scripts/collegamenti/collegamenti.py verifica

echo "== fmt"
cargo fmt --all -- --check

for crate in "${crates[@]}"; do
  echo "== clippy $crate"
  cargo clippy -p "$crate" --all-targets -j 4 -- -D warnings
  echo "== test $crate"
  # I test di ip-render e di ip-app leggono gli SVG con l'aiutante di ip-svg.
  if [ "$crate" = ip-render ] || [ "$crate" = ip-app ]; then
    cargo build -p ip-svg -j 4
  fi
  cargo test -p "$crate" -j 4
  if [ "$crate" = ip-sensors ]; then
    aiutante_libre
  fi
  if [ "$crate" = ip-plugins ]; then
    host_plugin
    distribuzione_windows
    codice_windows
  fi
  # ip-plugins e ip-sensors hanno qui sopra i loro controlli per Windows.
  case "$crate" in
    ip-plugins | ip-sensors) ;;
    *)
      if grep -q "cfg(windows)" "crates/$crate/Cargo.toml"; then
        controlli_piattaforma "$crate"
      fi
      ;;
  esac
  if [ "$crate" = ip-video ] || [ "$crate" = ip-render ]; then
    prove_video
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
