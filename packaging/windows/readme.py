#!/usr/bin/env python3
"""Writes LEGGIMI.txt of the package from the one of the repository.

Usage: python3 -I readme.py <LEGGIMI.txt> <output> <last line> [--without-vcredist]

The version line goes at the end and the line ends become those of Windows, which Notepad
wants. Without the Visual C++ DLLs the paragraph that says they are there is replaced by
the one that says what to install.
"""

import sys
from pathlib import Path

RUNTIME = "https://aka.ms/vs/17/release/vc_redist.x64.exe"
# The first line of the paragraph about the DLLs; it ends at the line with the address.
FIRST = "- Niente da installare"
WITHOUT = [
    "- .NET è già nella cartella. Le DLL di Visual C++ NON ci sono: prima di avviare installa",
    "  il pacchetto Visual C++ Redistributable 2015-2022 x64 di Microsoft:",
    "  " + RUNTIME,
]


def without_the_dlls(lines):
    start = next((i for i, line in enumerate(lines) if line.startswith(FIRST)), None)
    after = range(start, len(lines)) if start is not None else ()
    end = next((i for i in after if RUNTIME in lines[i]), None)
    if end is None:
        sys.exit("ERROR: readme: the paragraph about the Visual C++ DLLs is not found")
    return lines[:start] + WITHOUT + lines[end + 1:]


def main(source, output, last, option=None):
    if option not in (None, "--without-vcredist"):
        sys.exit(__doc__)
    lines = Path(source).read_text(encoding="utf-8").splitlines()
    if option:
        lines = without_the_dlls(lines)
    text = "".join(line + "\r\n" for line in [*lines, "", last])
    Path(output).write_bytes(text.encode("utf-8"))


if __name__ == "__main__":
    if len(sys.argv) not in (4, 5):
        sys.exit(__doc__)
    main(*sys.argv[1:])
