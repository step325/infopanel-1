// The journal of the fake port as text: writes in a row become one line with the
// length and the FNV-1a hash of their bytes, reads in a row one letter.
using System;
using System.Collections.Generic;
using System.Linq;
using System.IO.Ports;

namespace OracleTuringSerial;

public static class Journal
{
    private static string Hex(IEnumerable<byte> data) => Convert.ToHexString(data.ToArray()).ToLowerInvariant();

    // FNV-1a, 64 bits: short to write on the Rust side without a package.
    private static ulong Hash(byte[] data) =>
        data.Aggregate(0xcbf29ce484222325UL, (hash, b) => unchecked((hash ^ b) * 0x100000001b3UL));

    private static string Burst(List<Event> writes)
    {
        var all = writes.SelectMany(w => w.Data).ToArray();
        var sizes = writes.Select(w => w.Data.Length).ToList();
        return $"W {writes[0].Text} {writes.Count} {all.Length} {sizes.Min()} {sizes.Max()} " +
            $"{Hash(all):x16} {Hex(all.Take(16))}";
    }

    public static List<string> Lines(string scenario)
    {
        var lines = new List<string>();
        var writes = new List<Event>();
        var previous = ' ';
        lock (Wire.Journal)
        {
            foreach (var e in Wire.Journal.Append(new Event('.', "", [])))
            {
                if (e.Kind != 'W' && writes.Count > 0)
                {
                    lines.Add($"{scenario} {Burst(writes)}");
                    writes.Clear();
                }
                // An answer line sits between a write and its read.
                if (e.Kind == 'W') writes.Add(e);
                else if (e.Kind == 'R') { if (previous != 'R') lines.Add($"{scenario} R {e.Text}"); }
                else if (e.Kind != '.') lines.Add($"{scenario} {e.Kind} {e.Text}");
                previous = e.Kind;
            }
        }
        return lines;
    }
}
