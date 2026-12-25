#!/usr/bin/env bash
# Builds the Windows package, from Linux (cargo-xwin) or from Windows (Git Bash):
#   <out>/windows/infopanel-rs/        the program, its SVG helper, the .NET parts, documents
#   <out>/infopanel-rs-windows-x64.zip that one folder, to be sent
# Usage: packaging/windows/build.sh [out]                              (default: dist)
#
# Needs cargo-xwin, the .NET SDK 8, python3, openssl, cabextract, llvm-readobj and llvm-rc
# (the icon of the program; without it the program builds all the same, with none, so this
# script stops). The DLLs
# of Visual C++ come from the official redistributable of Microsoft and nowhere else
# (vcredist.py), and only those the programs import are shipped (runtime.sh).
#
#   WITHOUT_VCREDIST=1  build without them, on purpose: the PC then needs the Visual C++
#                     Redistributable of Microsoft, and LEGGIMI.txt says so
#   WITHOUT_ICON=1      build with no llvm-rc, on purpose: the program has no icon
#   LLVM_RC=<program>   the llvm-rc to use, as for crates/ip-app/build.rs
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
here="$root/packaging/windows"

# Asked first, before anything is made: build.rs would only warn.
if ! command -v "${LLVM_RC:-llvm-rc}" >/dev/null; then
  if [ -z "${WITHOUT_ICON:-}" ]; then
    echo "ERROR: ${LLVM_RC:-llvm-rc} is not found: the program would have no icon." >&2
    echo "Install llvm-rc (LLVM) or name it with LLVM_RC; WITHOUT_ICON=1 builds without." >&2
    exit 1
  fi
  echo "NOTE: no llvm-rc: the program is built with no icon" >&2
fi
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

# The programs keep the paths of their sources in their messages: those of this computer
# are replaced by neutral ones, and check_package.py verifies that none is left.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
repository=$root
if command -v cygpath >/dev/null; then
  cargo_home=$(cygpath -m "$cargo_home")
  repository=$(cygpath -m "$root")
fi
case "$cargo_home$repository" in
  *" "*) echo "ERROR: a space in $cargo_home or $repository: they cannot be replaced" >&2; exit 1 ;;
esac
remap="--remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$repository=/infopanel-rs"
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="${CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS:-} $remap"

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
variant=()
[ -z "${WITHOUT_VCREDIST:-}" ] || variant=(--without-vcredist)
python3 -I "$here/readme.py" "$here/LEGGIMI.txt" "$package/LEGGIMI.txt" \
  "Versione $version (commit $commit)." "${variant[@]}"

(cd "$out/windows" && python3 -m zipfile -c "$archive" infopanel-rs)
echo "== package"
python3 -I "$here/check_package.py" "$package" "$archive"
[ -z "${WITHOUT_VCREDIST:-}" ] || echo "NOTE: the Visual C++ runtime DLLs are not in the package"
