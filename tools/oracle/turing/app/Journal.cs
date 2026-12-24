// The recorded USB operations as text. The time of each command is checked
// against the clock of this machine and then zeroed, as are the date fields.
using System;
using System.Buffers.Binary;
using System.Collections.Generic;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using LibUsbDotNet;

namespace OracleTuring;

public static class Journal
{
    public static bool IsPacket(byte[] data) =>
        data.Length >= 512 && data[510] == 161 && data[511] == 26 && data[504..510].All(b => b == 0);

    public static byte[] Decrypt(byte[] packet)
    {
        using var des = DES.Create();
        des.Key = Encoding.ASCII.GetBytes("slv3tuzx");
        return des.DecryptCbc(packet.AsSpan(0, 504), des.Key, PaddingMode.None);
    }

    private static string Kind(ReadOnlySpan<byte> data) =>
        data is [0x89, 0x50, 0x4e, 0x47, ..] ? "png" : data is [0xff, 0xd8, ..] ? "jpeg" : "other";

    private static string Hex(byte[] data) => Convert.ToHexString(data).ToLowerInvariant();

    private static void CheckTime(byte[] plain, bool lianLi)
    {
        var sent = BinaryPrimitives.ReadInt32LittleEndian(plain.AsSpan(4));
        var expected = lianLi
            ? (DateTime.UtcNow - DateTime.Today.AddDays(-1.0)).TotalMilliseconds
            : DateTime.Now.TimeOfDay.TotalMilliseconds;
        if (Math.Abs(sent - expected) > 120_000)
            throw new InvalidOperationException($"time {sent} instead of about {expected}");
    }

    private static string Command(byte[] data, bool lianLi)
    {
        var plain = Decrypt(data);
        CheckTime(plain, lianLi);
        plain.AsSpan(4, 4).Clear();
        if (plain[0] == 51)
        {
            var year = (plain[8] << 8) | plain[9];
            if (year != DateTime.Now.Year || plain[15] != 2) throw new InvalidOperationException("clock fields");
            plain.AsSpan(8, 7).Clear();
        }
        var length = 500;
        while (length > 8 && plain[length - 1] == 0) length--;
        return $"cmd {Hex(plain[..length])} {Hex(plain[500..504])}";
    }

    public static string Line(Entry entry, bool lianLi) => entry.Kind switch
    {
        'F' => $"F {entry.Endpoint:x2}",
        'R' => $"R {entry.Endpoint:x2} {entry.Timeout} {entry.Capacity}",
        _ when !IsPacket(entry.Data) => $"W {entry.Endpoint:x2} {entry.Timeout} data {entry.Data.Length} {Kind(entry.Data)}",
        _ => $"W {entry.Endpoint:x2} {entry.Timeout} {Command(entry.Data, lianLi)}"
            + (entry.Data.Length > 512 ? $" +{entry.Data.Length - 512} {Kind(entry.Data.AsSpan(512))}" : ""),
    };
}
