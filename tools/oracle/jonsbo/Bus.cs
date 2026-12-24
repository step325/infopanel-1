// The journal every fake writes to, in the order things happen.
using System;
using System.Collections.Generic;

public static class Bus
{
    public static readonly List<string> Journal = new();
    public static byte[] Edid = new byte[128];
    // Bytes of each thing the serial panel says, one per request written.
    public static readonly Queue<byte[]> Replies = new();
    // Told after each picture leaves, with how many have.
    public static Action<int>? OnPicture;
    public static int Pictures;

    public static void Reset(byte[]? edid = null)
    {
        lock (Journal)
        {
            Journal.Clear();
            Replies.Clear();
            Edid = edid ?? new byte[128];
            OnPicture = null;
            Pictures = 0;
        }
    }

    public static void Note(string line)
    {
        lock (Journal) Journal.Add(line);
    }

    public static void Picture()
    {
        OnPicture?.Invoke(++Pictures);
    }

    public static List<string> Take()
    {
        lock (Journal) return new(Journal);
    }

    public static string Hex(byte[] data, int offset, int count) =>
        count == 0 ? "-" : Convert.ToHexString(data, offset, count).ToLowerInvariant();

    // Length, FNV-1a hash and first 32 bytes.
    public static string Describe(byte[] data, int offset, int count)
    {
        var hash = 0xcbf29ce484222325UL;
        for (var i = offset; i < offset + count; i++) hash = unchecked((hash ^ data[i]) * 0x100000001b3UL);
        return $"{count} {hash:x16} {Hex(data, offset, Math.Min(count, 32))}";
    }
}

// Thread.Sleep of the linked device classes: recorded, not waited. A type of the
// enclosing namespace wins over the one of `using System.Threading`.
namespace InfoPanel.JonsboPanel
{
    public static class Thread
    {
        public static void Sleep(int ms) => global::Bus.Note($"sleep {ms}");
    }
}

namespace InfoPanel.VmaxPanel
{
    public static class Thread
    {
        public static void Sleep(int ms) => global::Bus.Note($"sleep {ms}");
    }
}

// The device tasks import both of the above, which would be ambiguous there.
namespace InfoPanel.Services
{
    public static class Thread
    {
        public static System.Threading.Thread CurrentThread => System.Threading.Thread.CurrentThread;
    }
}
