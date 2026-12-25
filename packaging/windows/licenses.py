#!/usr/bin/env python3
"""Writes the file of third-party licences of the Windows package, from what is in it.

Usage: python3 -I licenses.py <repository> <package folder> <output> [<ORIGIN.txt of vcredist>]

The Rust crates are those `cargo metadata` links into the two executables; the .NET
libraries are those of the published deps.json that bring a file, read from the NuGet
cache; the licence of Skia is the one that travels with its binaries, those of the
libraries inside them are in skia-licenses.txt, the Mozilla licence in mpl-2.0.txt. No path of this computer is written.
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

# `python3 -I` leaves the folder of the script out of the path.
sys.path.append(str(Path(__file__).resolve().parent))
from licenses_net import dotnet_parts  # noqa: E402

ROOTS = ("ip-app", "ip-svg")
TARGET = "x86_64-pc-windows-msvc"
NAMES = ("LICEN", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE", "OFL", "UFL", "THIRD-PARTY")


def licence_files(folder, depth=2):
    for entry in sorted(folder.iterdir()):
        if entry.is_dir() and depth > 1:
            yield from licence_files(entry, depth - 1)
        elif entry.is_file() and entry.name.upper().startswith(NAMES):
            if entry.suffix not in (".rs", ".py", ".sh"):
                yield entry


def linked(repository):
    """The external crates the executables link: normal dependencies, no proc macros."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked",
               "--filter-platform", TARGET]
    said = subprocess.run(command, cwd=repository, capture_output=True, text=True, check=True)
    metadata = json.loads(said.stdout)
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    pending = [id for id, package in packages.items() if package["name"] in ROOTS]
    seen = set()
    while pending:
        id = pending.pop()
        macro = any("proc-macro" in t["kind"] for t in packages[id]["targets"])
        if id in seen or macro:
            continue
        seen.add(id)
        for dependency in nodes[id]["deps"]:
            if any(kind["kind"] is None for kind in dependency["dep_kinds"]):
                pending.append(dependency["pkg"])
    found = [packages[id] for id in seen if packages[id]["source"]]
    return sorted(found, key=lambda package: (package["name"], package["version"]))


def rust_parts(packages, texts):
    lines = []
    for package in packages:
        name = f"{package['name']} {package['version']}"
        authors = ", ".join(a.split("<")[0].strip() for a in package["authors"])
        lines.append(f"- {name}: {package['license']}; {package['repository'] or ''}"
                     + (f"; {authors}" if authors else ""))
        for file in licence_files(Path(package["manifest_path"]).parent):
            texts.setdefault(file.read_text(errors="replace").strip(), []).append(name)
    return lines


def skia_licence(repository):
    found = sorted((repository / "target" / TARGET / "release" / "build").glob(
        "skia-bindings-*/out/skia/LICENSE_SKIA"), key=os.path.getmtime)
    if not found:
        sys.exit("ERROR: licences: build ip-app for Windows first (LICENSE_SKIA)")
    return found[-1].read_text(errors="replace").strip()


SKIA_LIBRARIES = Path(__file__).resolve().parent / "skia-licenses.txt"


def skia_libraries(path=SKIA_LIBRARIES, version=None):
    """The libraries compiled into the binaries of Skia, which LICENSE_SKIA leaves out.
    Their texts are those of one `version` of skia-bindings, the one the head names."""
    if not path.is_file():
        sys.exit(f"ERROR: licences: {path.name}, of the libraries inside Skia, is missing")
    text = path.read_text(encoding="utf-8").strip()
    of = re.search(r"rust-skia ([0-9.]+[0-9])", text)
    if version and (not of or of.group(1) != version):
        sys.exit(f"ERROR: licences: {path.name} is for rust-skia {of and of.group(1)}, "
                 f"skia-bindings {version} is linked: renew it")
    return text


MPL = Path(__file__).resolve().parent / "mpl-2.0.txt"


def mpl_text(path=MPL):
    """The Mozilla Public License, which the libraries under it do not all bring."""
    if not path.is_file():
        sys.exit(f"ERROR: licences: {path.name} is missing")
    return path.read_text(encoding="utf-8").strip()


MIT_TEXT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal in the
Software without restriction, including without limitation the rights to use, copy,
modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
to permit persons to whom the Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE
FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE."""


def visual_cpp(origin):
    """What is said of the Microsoft DLLs: `origin` tells where those shipped come from."""
    if not origin:
        return ["== Microsoft Visual C++ runtime", "",
                "Not in this package: install it from "
                "https://aka.ms/vs/17/release/vc_redist.x64.exe"]
    return [
        "== Microsoft Visual C++ runtime (msvcp*.dll, vcruntime*.dll beside the program)",
        "",
        "These DLLs belong to Microsoft Corporation. They are unchanged files of the official",
        "Visual C++ Redistributable, distributed under the licence terms of Visual Studio for",
        "redistributable code (https://visualstudio.microsoft.com/license-terms/ ;",
        "https://learn.microsoft.com/visualstudio/releases/2022/redistribution).",
        "",
        origin.read_text().strip(),
    ]


def head(origin):
    return [
        "THIRD-PARTY SOFTWARE IN THIS PACKAGE / SOFTWARE DI TERZI IN QUESTO PACCHETTO",
        "",
        "infopanel-rs is a rewrite in Rust of InfoPanel, Copyright (C) 2024 Habib Rehman,",
        "and is distributed under the GNU General Public License v3.0 (file LICENSE).",
        "Sources: https://github.com/step325/infopanel-1 ; whoever gave you this package",
        "gives you, on request, the sources of this very version.",
        "",
        "Not in the package: FFmpeg, PawnIO, HWiNFO.",
        "",
        *visual_cpp(origin),
    ]


def main(repository, package, output, origin=None):
    texts = {}
    packages = linked(repository)
    skia = next((p["version"] for p in packages if p["name"] == "skia-bindings"), "none")
    rust = rust_parts(packages, texts)
    dotnet = dotnet_parts(package, texts)
    out = head(origin)
    out += ["", "== Rust libraries in infopanel-rs.exe and infopanel-svg.exe",
            "(plus the Rust standard library, MIT or Apache-2.0)", ""] + rust
    out += ["", "== .NET libraries and runtime in dotnet/ and plugins/", ""] + dotnet
    out += ["", "== Skia, in infopanel-rs.exe", "", skia_licence(repository)]
    out += ["", "== Libraries inside the binaries of Skia, in infopanel-rs.exe", "",
            skia_libraries(version=skia)]
    out += ["", "== MIT License, for the libraries above that come without its text",
            "(the copyright is that of their authors)", "", MIT_TEXT]
    out += ["", "== Mozilla Public License 2.0, for the libraries above under it",
            "(their sources are at the addresses of their lines)", "", mpl_text()]
    out += ["", "== Licence texts that come with the libraries"]
    for text, users in sorted(texts.items(), key=lambda item: sorted(item[1])):
        out += ["", "-" * 78, "Used by: " + ", ".join(sorted(set(users))), "-" * 78, "", text]
    body = "\r\n".join("\n".join(out).splitlines()) + "\r\n"
    output.write_bytes(body.encode("utf-8-sig"))


if __name__ == "__main__":
    if len(sys.argv) not in (4, 5):
        sys.exit(__doc__)
    main(*(Path(argument).resolve() for argument in sys.argv[1:]))
