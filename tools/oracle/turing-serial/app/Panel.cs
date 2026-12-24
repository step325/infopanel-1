// The panel at the other end of the port: it answers the messages that the
// library reads an answer to.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.IO.Ports;

namespace OracleTuringSerial;

public class Panel(byte[] hello)
{
    public const string Fine = "needReSend:0";

    // The next answers to QueryStatus; "" is silence.
    public Queue<string> Status { get; } = new();

    private static byte[] Answered(string text, int length)
    {
        var data = new byte[length];
        Encoding.ASCII.GetBytes(text).CopyTo(data, 0);
        Wire.Note('A', $"{length} {(text.Length == 0 ? "-" : Convert.ToHexString(Encoding.ASCII.GetBytes(text)).ToLowerInvariant())}");
        return data;
    }

    private static bool Is(byte[] block, byte command) =>
        block.Length == 250 && block[0] == command && block[1] == 0xef && block[2] == 0x69;

    public byte[]? Answer(byte[] block)
    {
        if (Is(block, 0x01))
        {
            Wire.Note('A', $"{hello.Length} {(hello.Length == 0 ? "-" : Convert.ToHexString(hello).ToLowerInvariant())}");
            return hello;
        }
        if (Is(block, 0x86)) return Answered("pre", 1024);
        if (!Is(block, 0xcf)) return null;
        var text = Status.Count > 0 ? Status.Dequeue() : Fine;
        return Answered(text, text.Length == 0 ? 0 : 1024);
    }
}
