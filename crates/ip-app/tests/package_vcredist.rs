//! What `vcredist.py` trusts of the redistributable it downloads, tried on made-up files:
//! only what the signature covers may reach the package.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod documents;
mod scripts;

use scripts::{said, with_module};

/// A made-up signed program: `pe` builds it, `refused` wants `signed_part` to stop.
const MADE_UP: &str = r"
import struct
AT = 0x200
def der(n): return b'\x30\x82' + struct.pack('>H', n) + b'\x55' * n
def pe(blob=der(20), pad=None, after=b'', size=None, extra=0, checksum=0):
    length = 8 + len(blob) + extra
    table = struct.pack('<IHH', length, 0x200, 2) + blob + bytes(extra)
    table += pad if pad is not None else bytes((-len(table)) % 8)
    head = bytearray(AT)
    struct.pack_into('<I', head, 0x3C, 0x40)
    struct.pack_into('<H', head, 0x58, 0x20B)
    struct.pack_into('<I', head, 0x58 + 64, checksum)
    struct.pack_into('<II', head, 0x58 + 144, AT, size or len(table))
    return bytes(head) + table + after
def refused(data, why):
    try:
        vcredist.signed_part(data)
    except SystemExit as stop:
        assert 'ERROR: vcredist' in str(stop), stop
    else:
        sys.exit('accepted: ' + why)
";

fn holds(code: &str) {
    let output = with_module("vcredist", &format!("{MADE_UP}\n{code}"));
    assert!(output.status.success(), "{}", said(&output));
}

#[test]
fn the_certificates_are_one_entry_that_ends_where_the_file_ends() {
    holds(
        r"
assert vcredist.signed_part(pe())[0].startswith(der(20))
assert vcredist.signed_part(pe(extra=4))[0].startswith(der(20))
refused(pe(after=b'PK' * 8), 'data after the signature')
refused(pe(after=bytes(8)), 'a table that is not at the end')
refused(pe(size=len(pe()) - AT + 8), 'a table longer than the file')
refused(pe(size=len(pe()) - AT - 8), 'a table shorter than what follows')
refused(pe(pad=b'\x00\x01\x00\x00'), 'padding that is not zero')
refused(pe(pad=bytes(12)), 'a size that is not that of the entry')
",
    );
}

#[test]
fn the_signature_block_takes_the_whole_of_the_entry() {
    holds(
        r"
refused(pe(blob=der(20) + b'hidden!!'), 'bytes beside the block')
refused(pe(blob=der(20)[:-4]), 'a block longer than the entry')
refused(pe(blob=b'\x04\x02ab'), 'not a sequence')
",
    );
}

#[test]
fn the_cabinets_are_looked_for_only_in_the_signed_bytes() {
    holds(
        r"
import pathlib, tempfile
with tempfile.TemporaryDirectory() as folder:
    work = pathlib.Path(folder)
    exe = work / 'whole.exe'
    exe.write_bytes(pe(checksum=0xDEADBEEF))
    seen = []
    def run(*command):
        seen.append(pathlib.Path(command[-1]).read_bytes())
        raise SystemExit('stop here')
    vcredist.run = run
    try:
        vcredist.cabinets(exe, work)
    except SystemExit:
        pass
    # The fields the digest leaves out are blank: the checksum and the entry.
    wanted = bytearray(pe()[:AT])
    wanted[0x58 + 144 : 0x58 + 152] = bytes(8)
    assert seen == [bytes(wanted)], [len(data) for data in seen]
",
    );
}

#[test]
fn a_download_that_ends_on_another_host_is_refused() {
    holds(
        r"
import io, pathlib, tempfile
def answering(final):
    class Answer(io.BytesIO):
        def geturl(self): return final
    vcredist.urllib.request.urlopen = lambda url, timeout: Answer(b'data')
with tempfile.TemporaryDirectory() as folder:
    for number, final in enumerate([
        'https://microsoft.com.evil.example/a.exe', 'https://evilmicrosoft.com/a.exe',
        'https://microsoft.com@evil.example/a.exe', 'https://evil.example/microsoft.com',
        'http://download.microsoft.com/a.exe']):
        answering(final)
        file = pathlib.Path(folder) / str(number)
        try:
            vcredist.fetch('https://aka.ms/x', file)
        except SystemExit:
            assert not file.exists()
        else:
            sys.exit('accepted: ' + final)
    for number, final in enumerate(['https://microsoft.com/a', 'https://download.microsoft.com/a']):
        answering(final)
        assert vcredist.fetch('https://aka.ms/x', pathlib.Path(folder) / ('ok' + str(number))) == final
",
    );
}

#[test]
fn the_digest_covers_every_byte_but_the_checksum_and_the_entry() {
    holds(
        r"
def digest(data): return vcredist.signed_part(data)[1]
whole = digest(pe())
for at in (0, 0x58 + 63, 0x58 + 68, 0x58 + 143, 0x58 + 152, AT - 1):
    changed = bytearray(pe())
    changed[at] ^= 1
    assert digest(bytes(changed)) != whole, hex(at)
assert digest(pe(checksum=0xDEADBEEF)) == whole
# A longer table: another size in the entry, the same bytes signed.
assert pe(blob=der(100))[0x58 + 144 : 0x58 + 152] != pe()[0x58 + 144 : 0x58 + 152]
assert digest(pe(blob=der(100))) == whole
",
    );
}
