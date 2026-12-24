// A serial port that writes what is done to it in one journal and answers as a
// script says.
using System;
using System.Collections.Generic;

namespace System.IO.Ports
{
    public enum Parity { None, Odd, Even, Mark, Space }
    public enum StopBits { None, One, Two, OnePointFive }

    /// What happened: kind, text and, for a write, its bytes.
    public record Event(char Kind, string Text, byte[] Data);

    public static class Wire
    {
        public static readonly List<Event> Journal = new();
        /// What the panel sends back after a write.
        public static Func<byte[], byte[]?> Answer = _ => null;
        public static readonly Queue<byte> Input = new();

        public static void Note(char kind, string text, byte[]? data = null)
        {
            lock (Journal) Journal.Add(new Event(kind, text, data ?? []));
        }

        public static void Reset()
        {
            lock (Journal) Journal.Clear();
            Input.Clear();
        }
    }

    public class SerialPort(string portName) : IDisposable
    {
        public int BaudRate { get; set; } = 9600;
        public int DataBits { get; set; } = 8;
        public Parity Parity { get; set; } = Parity.None;
        public StopBits StopBits { get; set; } = StopBits.One;
        public bool DtrEnable { get; set; }
        public bool RtsEnable { get; set; }
        public int ReadTimeout { get; set; } = -1;
        public int WriteTimeout { get; set; } = -1;
        public bool IsOpen { get; private set; }

        public SerialPort(string name, int baudRate) : this(name) => BaudRate = baudRate;

        public void Open()
        {
            IsOpen = true;
            Wire.Note('C', $"open {portName} baud={BaudRate} data={DataBits} parity={Parity} stop={StopBits} " +
                $"dtr={DtrEnable} rts={RtsEnable} read={ReadTimeout} write={WriteTimeout}");
        }

        public void Close()
        {
            if (!IsOpen) return;
            IsOpen = false;
            Wire.Note('C', "close");
        }

        public void Dispose() => Close();

        public void DiscardInBuffer()
        {
            Wire.Input.Clear();
            Wire.Note('C', "discard-in");
        }

        public void DiscardOutBuffer() => Wire.Note('C', "discard-out");

        public void Write(byte[] buffer, int offset, int count)
        {
            var data = buffer.AsSpan(offset, count).ToArray();
            Wire.Note('W', WriteTimeout.ToString(), data);
            foreach (var b in Wire.Answer(data) ?? []) Wire.Input.Enqueue(b);
        }

        public int ReadByte()
        {
            Wire.Note('R', ReadTimeout.ToString());
            return Wire.Input.Count > 0 ? Wire.Input.Dequeue() : throw new TimeoutException();
        }

        public int Read(byte[] buffer, int offset, int count)
        {
            Wire.Note('R', ReadTimeout.ToString());
            if (Wire.Input.Count == 0) throw new TimeoutException();
            var taken = 0;
            while (taken < count && Wire.Input.Count > 0) buffer[offset + taken++] = Wire.Input.Dequeue();
            return taken;
        }
    }
}
