// A recording stand-in for System.IO.Ports.SerialPort. A panel answers each
// request with the next queued reply; an empty one is silence.
using System;
using System.Collections.Generic;

namespace System.IO.Ports
{
    public enum Handshake { None }

    public class SerialPort(string name, int baud) : IDisposable
    {
        private readonly Queue<byte> _input = new();
        public int ReadTimeout { get; set; }
        public int WriteTimeout { get; set; }
        public bool DtrEnable { get; set; }
        public bool RtsEnable { get; set; }
        public Handshake Handshake { get; set; }
        public bool IsOpen { get; private set; }
        public int BytesToRead => _input.Count;

        public void Open()
        {
            IsOpen = true;
            Bus.Note($"open {name} {baud} dtr={DtrEnable} rts={RtsEnable} {Handshake} read={ReadTimeout} write={WriteTimeout}");
        }

        public void DiscardInBuffer()
        {
            _input.Clear();
            Bus.Note("discard-in");
        }

        public void Write(byte[] buffer, int offset, int count)
        {
            Bus.Note($"W {WriteTimeout} {Bus.Describe(buffer, offset, count)}");
            var data = buffer.AsSpan(offset, count);
            var asks = (count == 4 && data[0] == 0xF0) || (count == 7 && data[0] == 0x55 && data[4] == 0x06);
            if (asks && Bus.Replies.TryDequeue(out var reply))
                foreach (var b in reply) _input.Enqueue(b);
            // A picture has left: the end mark of the JL, or the bare file of the
            // DS916 (the pattern of the scenarios).
            var terminator = count == 4 && data[0] == 0xFF && data[1] == 0xD9;
            var bare = count > 100 && data[0] == 1 && data[1] == 2;
            if (terminator || bare) Bus.Picture();
        }

        private byte Next()
        {
            if (_input.Count == 0) throw new TimeoutException();
            return _input.Dequeue();
        }

        public int ReadByte()
        {
            Read();
            return Next();
        }

        public int Read(byte[] buffer, int offset, int count)
        {
            Read();
            var n = 0;
            while (n < count && _input.Count > 0) buffer[offset + n++] = Next();
            return n;
        }

        // Reads in a row are one line.
        private static void Read()
        {
            lock (Bus.Journal)
                if (Bus.Journal.Count == 0 || Bus.Journal[^1] != "R") Bus.Journal.Add("R");
        }

        public void Close()
        {
            if (!IsOpen) return;
            IsOpen = false;
            Bus.Note("close");
        }

        public void Dispose() => Close();
    }
}
