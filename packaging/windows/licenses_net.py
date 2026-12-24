"""The .NET part of licenses.py: what the published deps.json ship, with the licence each
package of the NuGet cache declares."""

import json
import os
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NAMES = ("LICEN", "THIRD-PARTY", "NOTICE", "COPYING")


def cache():
    return Path(os.environ.get("NUGET_PACKAGES") or Path.home() / ".nuget" / "packages")


def shipped(package):
    """(name, version) of what brings a file into the package, projects aside."""
    found = set()
    for deps in sorted(package.rglob("*.deps.json")):
        said = json.loads(deps.read_text(encoding="utf-8-sig"))
        for target in said["targets"].values():
            for library, brings in target.items():
                kind = said["libraries"][library]["type"]
                files = [f for part in ("runtime", "native", "runtimeTargets", "resources")
                         for f in brings.get(part, {}) if not f.endswith("/_._")]
                if kind != "project" and files:
                    name, version = library.rsplit("/", 1)
                    found.add((name.removeprefix("runtimepack."), version))
    return sorted(found, key=lambda pair: (pair[0].lower(), pair[1]))


def declared(folder, name):
    """Licence, project and copyright as the .nuspec of the package says them. The file
    is that of a package NuGet restored for the build."""
    spec = folder / f"{name.lower()}.nuspec"
    if not spec.is_file():
        sys.exit(f"ERROR: licences: {name} is not in the NuGet cache ({folder.name})")
    # A file of a package whose code is built and shipped here: nothing it says could do
    # more than that code. Expat limits the expansion of entities and reads none from outside.
    root = ET.parse(spec).getroot()
    values = {}
    for node in root.iter():
        values.setdefault(node.tag.split("}")[-1], (node.text or "").strip())
    licence = values.get("license") or values.get("licenseUrl") or "see the project"
    if licence.endswith((".txt", ".md", ".TXT")):
        licence = "text below"
    elif licence == "see the project" or "deprecate" in licence:
        licence = "see the project"
    return licence, values.get("projectUrl", ""), values.get("copyright", "")


def dotnet_parts(package, texts):
    """One line per library; the texts that come with them are added to `texts`."""
    lines = []
    for name, version in shipped(package):
        folder = cache() / name.lower() / version.lower()
        licence, project, owner = declared(folder, name)
        label = f"{name} {version}"
        lines.append("- " + "; ".join(part for part in (label + ": " + licence, project, owner)
                                      if part))
        for file in sorted(folder.iterdir()):
            if file.is_file() and file.name.upper().startswith(NAMES):
                texts.setdefault(file.read_text(errors="replace").strip(), []).append(label)
    return lines
