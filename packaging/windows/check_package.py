#!/usr/bin/env python3
"""Verifies the folder of the Windows package and the zip made of it.

Usage: python3 -I check_package.py <package folder> <zip>

The folder holds everything contents.txt lists; no symbol files; every DLL of Visual C++
the programs import, unless WITHOUT_VCREDIST is set; the icon in infopanel-rs.exe, unless
WITHOUT_ICON is set; no program or library with a folder
of this computer in it; every .NET program has its startup hooks off (an elevated program
must not run the code an environment variable names). The zip holds that one folder and
the same files. Then lists them with their sizes.
"""

import json
import os
import subprocess
import sys
import zipfile
from pathlib import Path

HOOKS = "System.StartupHookProvider.IsSupported"
# What runtime.sh takes from the redistributable of Microsoft.
VISUAL_CPP = ("msvcp", "vcruntime", "concrt", "vccorlib", "vcomp")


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


def binaries(folder):
    return sorted(f for f in folder if f.suffix.lower() in (".exe", ".dll") and f.is_file())


def runtime_there(package):
    """The DLLs of Visual C++ that the programs beside each other import."""
    if os.environ.get("WITHOUT_VCREDIST"):
        return
    there = {f.name.lower() for f in package.iterdir()}
    for binary in binaries(package.iterdir()):
        said = subprocess.run(["llvm-readobj", "--coff-imports", str(binary)],
                              capture_output=True, text=True, check=True).stdout
        for line in said.splitlines():
            name = line.strip().removeprefix("Name: ").lower()
            imported = name.startswith(VISUAL_CPP) and name.endswith(".dll")
            if imported and name not in there:
                fail(f"{binary.name} imports {name}, which is not in the package")


def icon_there(package):
    """build.rs only warns when it cannot make the icon, and cargo may keep a program
    that was built without it."""
    if os.environ.get("WITHOUT_ICON"):
        return
    program = package / "infopanel-rs.exe"
    said = subprocess.run(["llvm-readobj", "--coff-resources", str(program)],
                          capture_output=True, text=True, check=True).stdout
    if not any(line.strip().startswith("Type: GROUP_ICON ") for line in said.splitlines()):
        fail(f"{program.name} has no icon")


def no_folder_of_this_computer(package):
    """Neither the folder of the user nor those of the sources and of cargo."""
    folders = [Path.home(), Path(__file__).resolve().parents[2]]
    folders += [Path(os.environ["CARGO_HOME"])] if os.environ.get("CARGO_HOME") else []
    written = {str(folder).replace(old, new) + new for folder in folders
               for old, new in (("\\", "/"), ("/", "\\"))}
    marks = [text.encode(code) for text in written for code in ("utf-8", "utf-16-le")]
    for binary in binaries(package.rglob("*")):
        content = binary.read_bytes()
        if any(mark in content for mark in marks):
            fail(f"{binary.relative_to(package)} holds a folder of this computer")


def main(package, archive):
    for name in wanted():
        if not (package / name).is_file():
            fail(f"{name} is missing")
    files = {f.relative_to(package).as_posix(): f.stat().st_size
             for f in package.rglob("*") if f.is_file()}
    extra = [name for name in files if name.endswith(".pdb") or name.startswith(".")]
    if extra:
        fail(f"files that are not to be sent: {extra}")
    runtime_there(package)
    icon_there(package)
    no_folder_of_this_computer(package)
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
