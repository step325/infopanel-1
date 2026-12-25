#!/usr/bin/env python3
"""The DLLs of the Visual C++ runtime, taken from the official redistributable of
Microsoft and from nowhere else.

Usage: python3 -I vcredist.py <folder>
Leaves <folder>/dll/*.dll and <folder>/ORIGIN.txt (where they come from, version, signer).
Needs openssl and cabextract. The download is kept in <folder> and verified at every run.

Verified: the Authenticode digest of the file, its signature, and the chain of the signer
up to the Microsoft Root Certificate Authority 2011, pinned by its SHA-256. The time of
the countersignature is not verified, so neither is the expiry of the certificates.
The revocation of the certificates is not verified either, and the version of the
redistributable is not pinned: whatever the address gives, signed by Microsoft, is taken.
The two cabinets of the DLLs are then held to the hashes of the manifest of the bundle,
which is part of the signed file.
"""

import datetime
import hashlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

URL = "https://aka.ms/vs/17/release/vc_redist.x64.exe"
ROOT_URL = "https://www.microsoft.com/pki/certs/MicRooCerAut2011_2011_03_22.crt"
ROOT_SHA256 = "847df6a78497943f27fc72eb93f9a637320a02b561d0a91b09e87a7807ed7c61"
SIGNER = "O=Microsoft Corporation"
RUNTIME = ("msvcp", "vcruntime", "concrt", "vccorlib", "vcomp")
CABINETS = (
    r"packages\vcRuntimeMinimum_amd64\cab1.cab",
    r"packages\vcRuntimeAdditional_amd64\cab1.cab",
)


def fail(why):
    sys.exit(f"ERROR: vcredist: {why}")


def fetch(url, file):
    """Downloads once; the address the file came from is kept beside it."""
    source = file.with_name(file.name + ".url")
    if not (file.exists() and source.exists()):
        with urllib.request.urlopen(url, timeout=600) as answer:
            final = answer.geturl()
            host = urllib.parse.urlsplit(final).hostname or ""
            ours = host == "microsoft.com" or host.endswith(".microsoft.com")
            if not final.startswith("https://") or not ours:
                fail(f"{url} leads to {final}")
            file.write_bytes(answer.read())
        source.write_text(final)
    return source.read_text()


def run(*command):
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode != 0:
        fail(f"{command[0]}: {done.stderr.strip()}")
    return done.stdout


def certificate_table(data):
    """Where the signature of a PE file starts, after the fields of the header it leaves
    out of what it signs. The table is one entry that ends where the file ends: nothing
    of the file is outside both the signature and the table."""
    optional = struct.unpack_from("<I", data, 0x3C)[0] + 24
    wide = struct.unpack_from("<H", data, optional)[0] == 0x20B
    entry = optional + (112 if wide else 96) + 4 * 8
    at, size = struct.unpack_from("<II", data, entry)
    if not at or size < 8 or at + size != len(data):
        fail("the file is not signed, or its certificate table is not at its end")
    length = struct.unpack_from("<I", data, at)[0]
    if length < 8 or (length + 7) & ~7 != size or any(data[at + length :]):
        fail("the certificate table holds more than one entry")
    return optional + 64, entry, at, length


def der_length(blob):
    """The bytes the DER sequence at the start of `blob` takes, header included."""
    if len(blob) < 2 or blob[0] != 0x30 or blob[1] == 0x80:
        fail("the signature is not a DER sequence")
    if blob[1] < 0x80:
        return 2 + blob[1]
    count = blob[1] & 0x7F
    return 2 + count + int.from_bytes(blob[2 : 2 + count], "big")


def signed_part(data):
    """The PKCS#7 blob of a PE file and the Authenticode SHA-256 of what it signs."""
    checksum, entry, at, length = certificate_table(data)
    blob = data[at + 8 : at + length]
    taken = der_length(blob)
    if taken > len(blob) or any(blob[taken:]):
        fail("the signature does not take the whole of its entry")
    covered = (data[:checksum], data[checksum + 4 : entry], data[entry + 8 : at])
    return blob, hashlib.sha256(b"".join(covered)).digest()


def verify(exe, work):
    """The subject of the signer, once the whole chain holds."""
    blob, digest = signed_part(exe.read_bytes())
    signature, content = work / "signature.der", work / "content.der"
    root, pem, signer = work / "root.crt", work / "root.pem", work / "signer.pem"
    signature.write_bytes(blob)
    fetch(ROOT_URL, root)
    if hashlib.sha256(root.read_bytes()).hexdigest() != ROOT_SHA256:
        fail("the root certificate is not the expected one")
    run("openssl", "x509", "-inform", "DER", "-in", root, "-out", pem)
    run("openssl", "smime", "-verify", "-inform", "DER", "-in", signature, "-binary",
        "-CAfile", pem, "-no-CApath", "-no-CAstore", "-purpose", "any", "-no_check_time",
        "-signer", signer, "-out", content)
    if not content.read_bytes().endswith(digest):
        fail("the signature is not that of this file")
    subject = run("openssl", "x509", "-in", signer, "-noout", "-subject", "-nameopt", "RFC2253")
    if SIGNER not in subject:
        fail(f"signed by somebody else: {subject}")
    return subject.strip().removeprefix("subject=")


def cabinets(exe, work):
    """The two x64 cabinets of the bundle, held to the hashes of its manifest."""
    parts, signed = work / "bundle", work / "signed.exe"
    # cabextract looks for archives anywhere in a file: it gets the signed bytes alone,
    # with the two fields of the header that the digest leaves out made blank.
    data = exe.read_bytes()
    checksum, entry, at, _ = certificate_table(data)
    copy = bytearray(data[:at])
    copy[checksum : checksum + 4] = bytes(4)
    copy[entry : entry + 8] = bytes(8)
    signed.write_bytes(copy)
    run("cabextract", "-q", "-d", parts, signed)
    # Parsed only after verify(): the manifest is part of the file Microsoft signed.
    manifest = ET.parse(parts / "0").getroot()
    space = manifest.tag.split("}")[0] + "}"
    found = {}
    for payload in manifest.iter(space + "Payload"):
        name, source = payload.get("FilePath"), payload.get("SourcePath")
        if name not in CABINETS:
            continue
        cabinet, wanted = parts / source, (payload.get("Hash") or "").lower()
        kind = {40: "sha1", 64: "sha256", 128: "sha512"}.get(len(wanted))
        if not kind or hashlib.new(kind, cabinet.read_bytes()).hexdigest() != wanted:
            fail(f"{name} is not the file of the manifest")
        found[name] = cabinet
    if len(found) != len(CABINETS):
        fail("the bundle does not hold the expected cabinets")
    return found.values()


def version_of(data):
    text = data.decode("utf-16le", "ignore") + data[1:].decode("utf-16le", "ignore")
    found = re.search(r"FileVersion\x00+([0-9.]+)", text)
    return found.group(1) if found else fail("no version in the file")


def main(folder):
    folder.mkdir(parents=True, exist_ok=True)
    exe = folder / "vc_redist.x64.exe"
    final = fetch(URL, exe)
    with tempfile.TemporaryDirectory(dir=folder) as temporary:
        work = Path(temporary)
        signer = verify(exe, work)
        raw = work / "raw"
        for cabinet in cabinets(exe, work):
            run("cabextract", "-q", "-d", raw, cabinet)
        out = folder / "dll"
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir()
        for file in sorted(raw.iterdir()):
            name = file.name.removesuffix("_amd64").lower()
            if name.startswith(RUNTIME) and name.endswith(".dll"):
                shutil.copyfile(file, out / name)
    data = exe.read_bytes()
    lines = [
        "Microsoft Visual C++ 2015-2022 Redistributable (x64)",
        f"version: {version_of(data)}",
        f"from: {URL}",
        f"served by: {final}",
        f"sha256: {hashlib.sha256(data).hexdigest()}",
        f"signed by: {signer}",
        "chain: up to Microsoft Root Certificate Authority 2011, verified with openssl",
        "countersignature time: not verified",
        f"verified on: {datetime.date.today().isoformat()}",
    ]
    (folder / "ORIGIN.txt").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        fail("usage: vcredist.py <folder>")
    main(Path(sys.argv[1]).resolve())
