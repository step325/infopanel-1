// Replies to GetPanelInfo and what the original parser makes of them.
using System;
using System.Collections.Generic;
using System.Text;
using InfoPanel.BeadaPanel;

namespace OracleBeada;

public static class ParserVectors
{
    public static byte[] Reply(byte model, byte platform, byte linkVersion, ushort resX, ushort resY, string serial)
    {
        var reply = new byte[100];
        Encoding.ASCII.GetBytes("STATUS-LINK").CopyTo(reply, 0);
        reply[11] = 1;
        reply[12] = 1;
        reply[16] = 100;
        reply[20] = 2;
        reply[21] = 3;
        reply[22] = linkVersion;
        reply[23] = 1;
        reply[24] = platform;
        reply[25] = model;
        for (var i = 0; i < serial.Length; i++) reply[26 + i] = (byte)serial[i];
        BitConverter.GetBytes(resX).CopyTo(reply, 90);
        BitConverter.GetBytes(resY).CopyTo(reply, 92);
        BitConverter.GetBytes(0x04030201u).CopyTo(reply, 94);
        reply[98] = 100;
        reply[99] = 50;
        return reply;
    }

    private static IEnumerable<(string, byte[])> Cases()
    {
        byte[] Good(string serial = "ABC123") => Reply(2, 1, 2, 480, 1280, serial);
        yield return ("good", Good());
        foreach (var (name, at, value) in new (string, int, byte)[]
        {
            ("bad-name", 0, (byte)'s'), ("bad-type", 12, 2), ("code-1", 25, 1),
            ("code-5", 25, 5), ("code-200", 25, 200), ("other-version", 11, 9),
        })
        {
            var reply = Good();
            reply[at] = value;
            yield return (name, reply);
        }
        var serials = new[]
        {
            "", "  AB12  ", "AB-12", "AB 12", "AB\0CD", "AB12\0 ", " \0AB12", "AB12\n", "\tAB12\r\n",
            "AB\u00e912", new string('A', 64),
        };
        for (var i = 0; i < serials.Length; i++) yield return ($"serial-{i}", Good(serials[i]));
        yield return ("short-99", Good().AsSpan(0, 99).ToArray());
        var zeroed = new byte[100];
        Good().AsSpan(0, 30).CopyTo(zeroed);
        yield return ("padded", zeroed);
    }

    public static IEnumerable<string> Lines()
    {
        foreach (var (name, reply) in Cases())
        {
            var info = BeadaPanelParser.ParsePanelInfoResponse(reply);
            var result = info == null
                ? "null"
                : $"{info.FirmwareVersion} {info.PanelLinkVersion} {info.StatusLinkVersion} {info.Platform} " +
                  $"{(byte)info.Model} {info.ResolutionX} {info.ResolutionY} {info.StorageSizeKB} " +
                  $"{info.MaxBrightness} {info.CurrentBrightness} {Vectors.Hex(Encoding.ASCII.GetBytes(info.SerialNumber))}";
            yield return $"{name} {Vectors.Hex(reply)} {result}";
        }
    }
}
