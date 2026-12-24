// Single packets and values, from the original C# functions.
using System;
using System.Buffers.Binary;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using InfoPanel.LianLiPanel;
using InfoPanel.TuringPanel;
using LibUsbDotNet;

namespace OracleTuring;

public static class Vectors
{
    public const uint Noon = 43_200_000;

    private static string Hex(byte[] data) => data.Length == 0 ? "-" : Convert.ToHexString(data).ToLowerInvariant();

    private static byte[] Path(string path, int length = -1)
    {
        var text = Encoding.ASCII.GetBytes(path);
        var args = new byte[8 + text.Length];
        BinaryPrimitives.WriteInt32BigEndian(args, length < 0 ? text.Length : length);
        text.CopyTo(args, 8);
        return args;
    }

    private static byte[] BigEndian(params int[] values) =>
        values.SelectMany(v => new[] { (byte)(v >> 24), (byte)(v >> 16), (byte)(v >> 8), (byte)v }).ToArray();

    // The commands of analysis 05 section 3.4, in the order of the document.
    private static IEnumerable<(byte Id, uint Time, byte[] Args)> Commands()
    {
        const string video = "/tmp/sdcard/mmcblk0p1/video/test.h264";
        yield return (10, 0, []);
        yield return (10, Noon, []);
        yield return (11, Noon, []);
        yield return (13, Noon, [2]);
        yield return (14, Noon, [100]);
        yield return (14, Noon, [0]);
        yield return (38, Noon, Path(video));
        yield return (39, Noon, [.. BigEndian(1_048_576, 1000), 1]);
        yield return (42, Noon, Path(video));
        yield return (99, Noon, Path("/tmp/sdcard/mmcblk0p1/video/"));
        yield return (100, Noon, []);
        yield return (101, Noon, BigEndian(123_456));
        yield return (102, Noon, BigEndian(123_456));
        yield return (110, Noon, Path(video));
        yield return (111, Noon, []);
        yield return (113, Noon, Path("/tmp/sdcard/mmcblk0p1/img/test.png"));
        yield return (125, Noon, [102, 0, 0, 0, 0]);
    }

    // TuringDevice: the original header and encryption, with the time overwritten.
    public static List<string> Turing()
    {
        var device = new TuringDevice();
        var lines = new List<string>();
        foreach (var (id, time, args) in Commands())
        {
            var header = device.BuildCommandPacketHeader(id);
            BinaryPrimitives.WriteUInt32LittleEndian(header.AsSpan(4), time);
            args.CopyTo(header, 8);
            var packet = device.EncryptCommandPacket(header);
            lines.Add($"{id} {time} {Hex(args)} {Hex(packet)}");
            Console.WriteLine($"turing {id} {Hex(SHA256.HashData(packet))}");
        }
        return lines;
    }

    // LianLiUsbScreenDevice: its private header and encryption, through reflection.
    public static List<string> LianLi()
    {
        var device = new LianLiUsbScreenDevice(new UsbDevice());
        var type = typeof(LianLiUsbScreenDevice);
        const BindingFlags Private = BindingFlags.NonPublic | BindingFlags.Instance;
        var buffer = (byte[])type.GetField("_commandBuffer", Private)!.GetValue(device)!;
        var prepare = type.GetMethod("PrepareCommandHeader", Private)!;
        var encrypt = type.GetMethod("EncryptCommandPacket", Private)!;
        var clock = new byte[] { 0x07, 0xea, 12, 24, 15, 4, 5, 2 };
        (byte, uint, byte[])[] commands =
        [
            (10, Noon, []), (10, 137_045_000, []), (14, Noon, [100]), (14, Noon, [0]), (15, Noon, [30]),
            (51, Noon, clock), (52, Noon, [0]), (101, Noon, BigEndian(123_456)),
            (102, Noon, BigEndian(123_456)), (122, Noon, []), (123, Noon, []),
        ];
        var lines = new List<string>();
        foreach (var (id, time, args) in commands)
        {
            prepare.Invoke(device, [id]);
            BinaryPrimitives.WriteUInt32LittleEndian(buffer.AsSpan(4), time);
            args.CopyTo(buffer, 8);
            var packet = (byte[])encrypt.Invoke(device, null)!;
            lines.Add($"{id} {time} {Hex(args)} {Hex(packet)}");
        }
        return lines;
    }

    // The time expressions with the instants given instead of DateTime.Now:
    // start_unix_ms offset_s now_unix_ms offset_s turing_ms lianli_ms clock_args
    public static List<string> Times()
    {
        (string Start, int StartOffset, string Now, int Offset)[] cases =
        [
            ("2026-12-24T14:00:00.000Z", 3600, "2026-12-24T14:04:05.000Z", 3600),
            ("2026-12-24T23:30:00.250Z", 3600, "2026-12-24T23:30:00.250Z", 3600),
            ("2026-03-01T02:00:00.000Z", -18000, "2026-03-01T02:00:00.999Z", -18000),
            ("2026-01-01T00:00:00.000Z", 0, "2026-01-03T12:30:45.500Z", 0),
            ("2028-02-28T20:00:00.000Z", 19800, "2028-02-29T06:07:08.009Z", 19800),
        ];
        var lines = new List<string>();
        foreach (var (startText, startOffset, nowText, offset) in cases)
        {
            var start = DateTimeOffset.Parse(startText, CultureInfo.InvariantCulture);
            var utc = DateTimeOffset.Parse(nowText, CultureInfo.InvariantCulture);
            var appStartTime = start.ToOffset(TimeSpan.FromSeconds(startOffset)).DateTime.Date.AddDays(-1.0);
            var now = utc.ToOffset(TimeSpan.FromSeconds(offset)).DateTime;
            var turing = (int)now.TimeOfDay.TotalMilliseconds;
            var lianli = unchecked((int)(utc.UtcDateTime - appStartTime).TotalMilliseconds);
            // LianLiUsbScreenDevice.SyncClockOnly
            byte[] clock =
            [
                (byte)(now.Year >> 8), (byte)(now.Year & 0xFF), (byte)now.Month, (byte)now.Day,
                (byte)now.Hour, (byte)now.Minute, (byte)now.Second, 2,
            ];
            lines.Add($"{start.ToUnixTimeMilliseconds()} {startOffset} {utc.ToUnixTimeMilliseconds()} {offset} {turing} {lianli} {Hex(clock)}");
        }
        return lines;
    }

    // family enum vid pid width height name
    public static List<string> Models() =>
    [
        .. TuringPanelModelDatabase.Models.Values.Where(m => m.IsUsbDevice)
            .Select(m => $"turing {m.Model} {m.VendorId:x4} {m.ProductId:x4} {m.Width} {m.Height} {m.Name}"),
        .. LianLiPanelModelDatabase.Models.Values
            .Select(m => $"lianli {m.Model} {m.VendorId:x4} {m.ProductId:x4} {m.Width} {m.Height} {m.Name}"),
    ];
}
