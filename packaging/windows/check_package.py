#!/usr/bin/env python3
"""Verifies the folder of the Windows package and the zip made of it.

Usage: python3 -I check_package.py <package folder> <zip>

The folder holds everything contents.txt lists; no symbol files; every .NET program has its
startup hooks off (an elevated program must not run the code an environment variable
names). The zip holds that one folder and the same files. Then lists them with their sizes.
"""

import json
import sys
import zipfile
from pathlib import Path

HOOKS = "System.StartupHookProvider.IsSupported"


def fail(why):
    sys.exit(f"ERROR: package: {why}")


def wanted():
    listed = Path(__file__).resolve().parent / "contents.txt"
    lines = (line.strip() for line in listed.read_text().splitlines())
    return [line for line in lines if line and not line.startswith("#")]


def hooks_off(package):
    """Every program of dotnet/ that has a configuration of the runtime turns them off;
    those that must have one are the ones of contents.txt."""
    programs = [Path(name) for name in wanted() if name.startswith("dotnet/")]
    needed = {package / program.with_suffix(".runtimeconfig.json") for program in programs}
    found = set((package / "dotnet").rglob("*.runtimeconfig.json"))
    for config in sorted(needed | found):
        if not config.is_file():
            fail(f"{config.relative_to(package)} is missing")
        said = json.loads(config.read_text(encoding="utf-8-sig"))
        if said["runtimeOptions"].get("configProperties", {}).get(HOOKS) is not False:
            fail(f"{config.relative_to(package)} does not turn the startup hooks off")
        print(f"startup hooks off: {config.relative_to(package).as_posix()}")


def main(package, archive):
    for name in wanted():
        if not (package / name).is_file():
            fail(f"{name} is missing")
    files = {f.relative_to(package).as_posix(): f.stat().st_size
             for f in package.rglob("*") if f.is_file()}
    extra = [name for name in files if name.endswith(".pdb") or name.startswith(".")]
    if extra:
        fail(f"files that are not to be sent: {extra}")
    hooks_off(package)
    with zipfile.ZipFile(archive) as packed:
        inside = {i.filename: i.file_size for i in packed.infolist() if not i.is_dir()}
    expected = {f"{package.name}/{name}": size for name, size in files.items()}
    if inside != expected:
        fail(f"the zip differs from the folder: {sorted(set(inside) ^ set(expected))[:10]}")
    print("== files (bytes)")
    for name, size in sorted(files.items()):
        print(f"{size:>10}  {package.name}/{name}")
    print(f"{sum(files.values()):>10}  total, {len(files)} files")
    print(f"{archive.stat().st_size:>10}  {archive.name}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
