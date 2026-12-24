// Recording stand-ins for HidSharp and Serilog. A write is journaled with its
// deadline: a command in full up to its last non-zero byte, a picture packet as
// length, FNV-1a hash and first 64 bytes.
using System;
using System.Collections.Generic;

public static class Bus
{
    public static readonly List<string> Journal = new();
    public static readonly Queue<byte[]> Replies = new();

    public static void Reset()
    {
        Journal.Clear();
        Replies.Clear();
    }

    public static string Hex(byte[] data, int count) =>
        count == 0 ? "-" : Convert.ToHexString(data, 0, count).ToLowerInvariant();

    public static string Line(byte[] data)
    {
        var hash = 0xcbf29ce484222325UL;
        foreach (var value in data) hash = unchecked((hash ^ value) * 0x100000001b3UL);
        return $"{data.Length} {hash:x16} {Hex(data, Math.Min(data.Length, 64))}";
    }
}

namespace HidSharp
{
    public class DeviceList
    {
        public static DeviceList Local { get; } = new();
        public IEnumerable<HidDevice> GetHidDevices(int vid, int pid) => [new HidDevice()];
    }

    public class HidDevice
    {
        public string DevicePath => "fake-hid";
        public int GetMaxOutputReportLength() => 1025;
        public HidStream Open() => new();
    }

    public class HidStream : IDisposable
    {
        public int WriteTimeout { get; set; }
        public int ReadTimeout { get; set; }

        public void Write(byte[] buffer, int offset, int count)
        {
            var report = buffer.AsSpan(offset, count).ToArray();
            if (report[1] == 0x5a)
            {
                var used = report.Length;
                while (used > 0 && report[used - 1] == 0) used--;
                Bus.Journal.Add($"C {WriteTimeout} {count} {Bus.Hex(report, used)}");
            }
            else
            {
                Bus.Journal.Add($"H {WriteTimeout} {Bus.Line(report)}");
            }
        }

        // HidSharp puts the report number in front of the data.
        public int Read(byte[] buffer, int offset, int count)
        {
            Bus.Journal.Add($"h {ReadTimeout} {count}");
            if (!Bus.Replies.TryDequeue(out var reply) || reply.Length == 0) throw new TimeoutException();
            buffer[0] = 0;
            Array.Copy(reply, 0, buffer, 1, reply.Length);
            return reply.Length + 1;
        }

        public void Dispose() { }
    }
}

namespace Serilog
{
    public interface ILogger
    {
        void Debug(string message, params object?[] values) { }
        void Debug(Exception error, string message, params object?[] values) { }
        void Information(string message, params object?[] values) { }
        void Warning(string message, params object?[] values) { }
        void Warning(Exception error, string message, params object?[] values) { }
        void Error(string message, params object?[] values) { }
    }

    public class Silent : ILogger { }

    public static class Log
    {
        private static readonly ILogger Logger = new Silent();
        public static ILogger ForContext<T>() => Logger;
        public static ILogger ForContext(Type type) => Logger;
    }
}
