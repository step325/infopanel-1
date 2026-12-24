using System.Text;

Encoding.RegisterProvider(CodePagesEncodingProvider.Instance);
var output = args.Length > 0 ? args[0] : ".";
const uint Live = 0x53695748; // "HWiS"; the reader only rejects "DEAD"
const uint Dead = 0x44454144;

// The Rust parser reads the Windows-1252 bytes; the C# reader, on Linux, reads the UTF-8 twin
// (its "ANSI" there), so both see the same text.
File.WriteAllBytes(Path.Combine(output, "hwinfo_sample.bin"), HwHashCopy.Build(Encoding.GetEncoding(1252), Live));

var lines = HwHashCopy.Dump(HwHashCopy.Build(Encoding.UTF8, Live), -1).ToList();
lines.Add(HwHashCopy.Alive(Live));
lines.Add(HwHashCopy.Alive(Dead));
lines.Add(HwHashCopy.Relink(-1, 0xF0000300, 0, 0x01000000, "CPU Fan"));
lines.Add(HwHashCopy.Relink(-1, 1, 2, 3, "CPU Fan"));
lines.Add(HwHashCopy.Relink(-1, 1, 2, 3, "Clock"));
lines.Add(HwHashCopy.Relink(-1, 1, 2, 3, "cpu fan"));
lines.Add(HwHashCopy.Relink(-1, 1, 2, 3, "Duplicate name"));
lines.Add(HwHashCopy.Relink(1, 1, 2, 3, "CPU Fan"));
File.WriteAllLines(Path.Combine(output, "hwinfo_sample.tsv"), lines);
File.WriteAllLines(Path.Combine(output, "code_pages.tsv"), CodePages.Dump());
File.WriteAllLines(Path.Combine(output, "connections.tsv"), Connections.Dump());
