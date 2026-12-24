#!/usr/bin/env bash
# Builds the Windows package, from Linux (cargo-xwin) or from Windows (Git Bash):
#   <out>/windows/infopanel-rs/        the program, its SVG helper, the .NET parts, documents
#   <out>/infopanel-rs-windows-x64.zip that one folder, to be sent
# Usage: packaging/windows/build.sh [out]                              (default: dist)
#
# Needs cargo-xwin, the .NET SDK 8, python3, openssl, cabextract and llvm-readobj. The DLLs
# of Visual C++ come from the official redistributable of Microsoft and nowhere else
# (vcredist.py), and only those the programs import are shipped (runtime.sh).
#
#   WITHOUT_VCREDIST=1  build without them, on purpose: the PC then needs the Visual C++
#                     Redistributable of Microsoft, and LEGGIMI.txt says so
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
here="$root/packaging/windows"
mkdir -p "${1:-$root/dist}/windows"
out=$(cd "${1:-$root/dist}" && pwd)
package="$out/windows/infopanel-rs"
marker="$out/windows/.build-package"
archive="$out/infopanel-rs-windows-x64.zip"
runtime="$root/target/vcredist"
target=x86_64-pc-windows-msvc
built="$root/target/$target/release"

# Only a folder this script made is emptied.
if [ -e "$package" ] && [ ! -e "$marker" ]; then
  echo "ERROR: $package exists and is not from this script" >&2
  exit 1
fi
touch "$marker"
rm -rf "$package" "$archive"
mkdir -p "$package"

# Before the long work: without the DLLs there is no package.
if [ -z "${WITHOUT_VCREDIST:-}" ]; then
  echo "== Visual C++ runtime"
  python3 -I "$here/vcredist.py" "$runtime"
fi

# One compilation at a time: the machine has little memory.
cd "$root"
for crate in ip-app ip-svg; do
  echo "== build $crate"
  cargo xwin build --release -p "$crate" --target "$target" -j 4
done
cp "$built/infopanel-rs.exe" "$built/infopanel-svg.exe" "$package/"

"$here/build-dotnet.sh" "$package"
rm -f "$package/.build-dotnet"

origin=()
if [ -z "${WITHOUT_VCREDIST:-}" ]; then
  VCREDIST_DIR="$runtime/dll" "$here/runtime.sh" "$package"
  origin=("$runtime/ORIGIN.txt")
fi

version=$(sed -n '/^\[workspace.package\]/,/^version/s/^version = "\(.*\)"/\1/p' "$root/Cargo.toml")
commit=$(git -C "$root" rev-parse --short HEAD)
[ -z "$(git -C "$root" status --porcelain -- crates dotnet packaging Cargo.toml Cargo.lock)" ] ||
  commit="$commit, con modifiche non salvate"

cp "$root/LICENSE" "$package/"
python3 -I "$here/licenses.py" "$root" "$package" "$package/LICENZE-TERZE-PARTI.txt" "${origin[@]}"
# Notepad wants the line ends of Windows.
{
  cat "$here/LEGGIMI.txt"
  printf '\nVersione %s (commit %s).\n' "$version" "$commit"
  if [ -n "${WITHOUT_VCREDIST:-}" ]; then
    printf '\nATTENZIONE: in questo pacchetto le DLL di Visual C++ NON ci sono. Prima di\n'
    printf 'avviare installa https://aka.ms/vs/17/release/vc_redist.x64.exe\n'
  fi
} | sed 's/$/\r/' >"$package/LEGGIMI.txt"

(cd "$out/windows" && python3 -m zipfile -c "$archive" infopanel-rs)
echo "== package"
python3 -I "$here/check_package.py" "$package" "$archive"
[ -z "${WITHOUT_VCREDIST:-}" ] || echo "NOTE: the Visual C++ runtime DLLs are not in the package"
