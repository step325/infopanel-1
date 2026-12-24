// Recording stand-in for the parts of LibUsbDotNet that the vendor DLL and the
// linked sources call. The enum values are those of the real library: they are
// baked into the IL of the DLL (checked against it in app/Program.cs).
using System;
using System.Collections.Generic;

namespace LibUsbDotNet.Main
{
    public enum WriteEndpointID : byte { Ep01 = 0x01 }
    public enum ReadEndpointID : byte { Ep01 = 0x81 }
    public enum ErrorCode { None = 0, IoTimedOut = -16371 }

    public class UsbEndpointBase : IDisposable
    {
        public void Dispose() { }
    }

    public class UsbRegistry
    {
        public int Vid;
        public int Pid;
        public string DevicePath = "fake-path";
        public Dictionary<string, object> DeviceProperties = new();
        public LibUsbDotNet.UsbDevice Device => new();
        public bool Open(out LibUsbDotNet.UsbDevice device)
        {
            device = new LibUsbDotNet.UsbDevice();
            return true;
        }
    }
}

namespace LibUsbDotNet
{
    using LibUsbDotNet.Main;

    public interface IUsbDevice
    {
        bool SetConfiguration(byte config);
        bool ClaimInterface(int interfaceId);
        bool ReleaseInterface(int interfaceId);
        bool ResetDevice();
    }

    // One operation of the journal: 'F' flush, 'W' write, 'R' read.
    public record Entry(char Kind, int Endpoint, int Timeout, byte[] Data, int Capacity);

    public static class Bus
    {
        public static List<UsbRegistry> Devices = new();
        public static List<Entry> Journal = new();
        // The bytes a read gets; null is a timeout.
        public static Func<byte[]?> Reply = () => new byte[512];
        public static Action<byte[]>? OnWrite;

        public static void Note(Entry entry)
        {
            lock (Journal) Journal.Add(entry);
        }
    }

    // Like a WinUSB device, it is not an IUsbDevice.
    public class UsbDevice : IDisposable
    {
        public static List<UsbRegistry> AllDevices => Bus.Devices;
        public static void Exit() { }
        public bool IsOpen { get; private set; } = true;
        public bool Close()
        {
            IsOpen = false;
            return true;
        }
        public UsbEndpointWriter OpenEndpointWriter(WriteEndpointID id) => new((byte)id);
        public UsbEndpointReader OpenEndpointReader(ReadEndpointID id) => new((byte)id);
        public void Dispose() { }
    }

    public class UsbEndpointWriter(byte endpoint) : UsbEndpointBase
    {
        // The overload of the vendor DLL.
        public ErrorCode Write(byte[] buffer, int offset, int count, int timeout, out int transferLength) =>
            Write(buffer.AsSpan(offset, count).ToArray(), timeout, out transferLength);

        public ErrorCode Write(byte[] buffer, int timeout, out int transferLength)
        {
            transferLength = buffer.Length;
            Bus.Note(new Entry('W', endpoint, timeout, (byte[])buffer.Clone(), 0));
            Bus.OnWrite?.Invoke(buffer);
            return ErrorCode.None;
        }
    }

    public class UsbEndpointReader(byte endpoint) : UsbEndpointBase
    {
        public ErrorCode ReadFlush()
        {
            Bus.Note(new Entry('F', endpoint, 0, [], 0));
            return ErrorCode.None;
        }

        // The overload of the vendor DLL.
        public ErrorCode Read(byte[] buffer, int offset, int count, int timeout, out int transferLength)
        {
            var part = new byte[count];
            var error = Read(part, timeout, out transferLength);
            Array.Copy(part, 0, buffer, offset, transferLength);
            return error;
        }

        public ErrorCode Read(byte[] buffer, int timeout, out int transferLength)
        {
            Bus.Note(new Entry('R', endpoint, timeout, [], buffer.Length));
            var reply = Bus.Reply();
            transferLength = 0;
            if (reply is null) return ErrorCode.IoTimedOut;
            transferLength = Math.Min(buffer.Length, reply.Length);
            Array.Copy(reply, buffer, transferLength);
            return ErrorCode.None;
        }
    }
}
