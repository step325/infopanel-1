#!/usr/bin/env bash
# Builds the Windows package, from Linux (cargo-xwin) or from Windows (Git Bash):
#   <out>/InfoPanel-Rust/          the program, its SVG helper and the .NET parts
#   <out>/InfoPanel-Rust-<v>.zip   the same, to be sent
# Usage: packaging/windows/build.sh [out]                       (default: dist/windows)
#
#   SKIP_DOTNET=1     leave out the .NET parts (plugin host, sensor helper, plugins):
#                     without them LibreHardwareMonitor is not read
#   VCREDIST_DIR=dir  folder with the redistributable DLLs of Visual C++, copied beside
#                     the program; without it the PC needs the Visual C++ Redistributable
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "${1:-$root/dist/windows}"
out=$(cd "${1:-$root/dist/windows}" && pwd)
package="$out/InfoPanel-Rust"
marker="$package/.build-package"
target=x86_64-pc-windows-msvc
built="$root/target/$target/release"
# Needed by the executables beside what Windows 10 brings itself (see llvm-readobj
# --coff-imports).
runtime=(msvcp140.dll vcruntime140.dll)

# Only a folder this script made is emptied.
if [ -e "$package" ] && [ ! -e "$marker" ]; then
  echo "ERROR: $package exists and is not from this script" >&2
  exit 1
fi
rm -rf "$package"
mkdir -p "$package"
touch "$marker"

# One compilation at a time: the machine has little memory.
cd "$root"
for crate in ip-app ip-svg; do
  echo "== build $crate"
  cargo xwin build --release -p "$crate" --target "$target" -j 4
done
cp "$built/infopanel-rs.exe" "$built/infopanel-svg.exe" "$package/"

if [ -z "${SKIP_DOTNET:-}" ]; then
  "$root/packaging/windows/build-dotnet.sh" "$package"
else
  echo "== .NET parts left out (SKIP_DOTNET)"
fi

cp "$root/LICENSE" "$root/LICENSES.md" "$package/"
# Notepad wants the line ends of Windows.
sed 's/$/\r/' "$root/packaging/windows/LEGGIMI.txt" >"$package/LEGGIMI.txt"

if [ -n "${VCREDIST_DIR:-}" ]; then
  for dll in "${runtime[@]}"; do
    cp "$VCREDIST_DIR/$dll" "$package/"
  done
else
  printf '%s\r\n' "" \
    "Serve il pacchetto Microsoft Visual C++ Redistributable (x64):" \
    "https://aka.ms/vs/17/release/vc_redist.x64.exe" >>"$package/LEGGIMI.txt"
fi

rm -f "$marker" "$package/.build-dotnet"
version=$(sed -n '/^\[workspace.package\]/,/^version/s/^version = "\(.*\)"/\1/p' "$root/Cargo.toml")
archive="$out/InfoPanel-Rust-$version.zip"
rm -f "$archive"
if command -v zip >/dev/null; then
  (cd "$out" && zip -qr "$archive" InfoPanel-Rust)
else
  (cd "$out" && python3 -m zipfile -c "$archive" InfoPanel-Rust)
fi
# For the next run of this script.
touch "$marker"

echo "== package"
(cd "$package" && find . -maxdepth 1 -mindepth 1 ! -name .build-package -printf '%f\n' | LC_ALL=C sort)
du -sh "$package" "$archive"
[ -n "${VCREDIST_DIR:-}" ] || echo "NOTE: the Visual C++ runtime DLLs are not in the package"
