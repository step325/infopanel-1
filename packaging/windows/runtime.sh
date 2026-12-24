#!/usr/bin/env bash
# Puts beside the programs of a package the DLLs of the Visual C++ runtime that they
# import, and those that these DLLs import in turn, from VCREDIST_DIR. The list comes
# from the imports; a DLL that is not there is an error. Windows looks for what the
# program imports beside it and in System32 alone (crates/ip-app/build.rs), and a DLL
# shipped without what it imports would not be covered by that.
# Usage: VCREDIST_DIR=dir packaging/windows/runtime.sh <package>
set -euo pipefail

package=$1
if [ -z "${VCREDIST_DIR:-}" ]; then
  echo "ERROR: VCREDIST_DIR is not set" >&2
  exit 1
fi
if ! command -v llvm-readobj >/dev/null; then
  echo "ERROR: llvm-readobj (LLVM) is needed to read what the programs import" >&2
  exit 1
fi

shopt -s nullglob
pending=("$package"/*.exe "$package"/*.dll)
while [ ${#pending[@]} -gt 0 ]; do
  binary=${pending[0]}
  pending=("${pending[@]:1}")
  imports=$(llvm-readobj --coff-imports "$binary" | sed -n 's/^ *Name: *//p')
  for name in ${imports,,}; do
    case $name in
      msvcp*.dll | vcruntime*.dll | concrt*.dll | vccorlib*.dll | vcomp*.dll) ;;
      *) continue ;;
    esac
    [ ! -e "$package/$name" ] || continue
    if [ ! -f "$VCREDIST_DIR/$name" ]; then
      echo "ERROR: $(basename "$binary") imports $name, which is not in $VCREDIST_DIR" >&2
      exit 1
    fi
    cp "$VCREDIST_DIR/$name" "$package/"
    pending+=("$package/$name")
  done
done
