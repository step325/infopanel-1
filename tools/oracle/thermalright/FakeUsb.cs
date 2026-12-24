// Recording stand-ins for the parts of LibUsbDotNet and HidSharp that the linked
// sources call. Every write is journaled as its deadline, length, FNV-1a hash
// and first 64 bytes.
using System;
using System.Collections.Generic;
using System.Linq;

public static class Bus
{
    public static readonly List<string> Journal = new();
    public static readonly Queue<byte[]> Replies = new();
    public static List<LibUsbDotNet.Main.UsbRegistry> Devices = new();
    // Set by the first write that starts a picture.
    public static bool FrameSeen;

    public static void Reset()
    {
        lock (Journal) { Journal.Clear(); Replies.Clear(); Devices = new(); FrameSeen = false; }
    }

    public static void Note(string line)
    {
        lock (Journal) Journal.Add(line);
    }

    // The first bytes of a picture: ChiZhu (command 2 or 3), Trofeo, LY or ALi.
    public static void Watch(byte[] data, int at, int count)
    {
        if (count - at < 8) return;
        var chizhu = data[at] == 0x12 && data[at + 4] is 2 or 3 && data[at + 56] == 2;
        var trofeo = data[at] == 0xda && data[at + 4] == 2;
        var ly = data[at] == 0x01 && data[at + 1] == 0xff;
        var ali = data[at] == 0xf5 && data[at + 1] == 0x01;
        if (chizhu || trofeo || ly || ali) FrameSeen = true;
    }

    public static string Describe(byte[] data, int offset, int count)
    {
        var hash = 0xcbf29ce484222325UL;
        for (var i = offset; i < offset + count; i++) hash = unchecked((hash ^ data[i]) * 0x100000001b3UL);
        var head = Convert.ToHexString(data, offset, Math.Min(count, 64)).ToLowerInvariant();
        return $"{count} {hash:x16} {(head.Length == 0 ? "-" : head)}";
    }

    // The next reply; none is a read that times out.
    public static int Take(byte[] buffer, int at)
    {
        lock (Journal)
        {
            if (!Replies.TryDequeue(out var reply) || reply.Length == 0) return 0;
            var count = Math.Min(buffer.Length - at, reply.Length);
            Array.Copy(reply, 0, buffer, at, count);
            return count;
        }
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
        public int GetMaxOutputReportLength() => 513;
        public HidStream Open() => new();
    }

    public class HidStream : IDisposable
    {
        public int WriteTimeout { get; set; }
        public int ReadTimeout { get; set; }

        public void Write(byte[] buffer, int offset, int count)
        {
            Bus.Note($"H {WriteTimeout} {Bus.Describe(buffer, offset, count)}");
            Bus.Watch(buffer, offset + 1, offset + count);
        }

        // HidSharp puts the report number in front of the data.
        public int Read(byte[] buffer, int offset, int count)
        {
            Bus.Note($"h {ReadTimeout} {count}");
            buffer[0] = 0;
            var read = Bus.Take(buffer, 1);
            if (read == 0) throw new TimeoutException();
            return read + 1;
        }

        public void Dispose() { }
    }
}

namespace LibUsbDotNet.Main
{
    public enum WriteEndpointID : byte { Ep01 = 0x01, Ep02 = 0x02 }
    public enum ReadEndpointID : byte { Ep01 = 0x81, Ep02 = 0x82 }
    public enum ErrorCode { None = 0, IoTimedOut = -7 }

    public class UsbRegistry
    {
        public int Vid;
        public int Pid;
        public Dictionary<string, object> DeviceProperties = new();
        // Out endpoints and IN endpoints of each interface, by address.
        public byte[][] Interfaces = [];
        public LibUsbDotNet.UsbDevice Device => new(Interfaces);
    }
}

namespace LibUsbDotNet
{
    using LibUsbDotNet.Main;

    public interface IUsbDevice
    {
        bool SetConfiguration(byte config);
        bool ClaimInterface(int interfaceId);
    }

    public record Endpoint(EndpointDescriptor Descriptor);
    public record EndpointDescriptor(byte EndpointID, byte Attributes);
    public record InterfaceDescriptor(int InterfaceID);
    public record Interface(InterfaceDescriptor Descriptor, List<Endpoint> EndpointInfoList);
    public record Config(List<Interface> InterfaceInfoList);

    // Like a WinUSB device, it is not an IUsbDevice.
    public class UsbDevice(byte[][] interfaces) : IDisposable
    {
        public static List<UsbRegistry> AllDevices => Bus.Devices;
        public List<Config> Configs =>
        [
            new(interfaces.Select((endpoints, i) => new Interface(new(i),
                endpoints.Select(a => new Endpoint(new(a, 2))).ToList())).ToList())
        ];
        public UsbEndpointWriter OpenEndpointWriter(WriteEndpointID id) => new((byte)id);
        public UsbEndpointReader OpenEndpointReader(ReadEndpointID id) => new((byte)id);
        public void Dispose() { }
    }

    public class UsbEndpointWriter(byte endpoint) : IDisposable
    {
        public ErrorCode Write(byte[] data, int timeout, out int written) =>
            Write(data, 0, data.Length, timeout, out written);

        public ErrorCode Write(byte[] data, int offset, int count, int timeout, out int written)
        {
            written = count;
            Bus.Note($"W {endpoint:x2} {timeout} {Bus.Describe(data, offset, count)}");
            Bus.Watch(data, offset, offset + count);
            return ErrorCode.None;
        }

        public void Abort() { }
        public void Reset() => Bus.Note($"reset {endpoint:x2}");
        public void Dispose() { }
    }

    public class UsbEndpointReader(byte endpoint) : IDisposable
    {
        public ErrorCode Read(byte[] buffer, int timeout, out int read)
        {
            Bus.Note($"R {endpoint:x2} {timeout} {buffer.Length}");
            read = Bus.Take(buffer, 0);
            return read == 0 ? ErrorCode.IoTimedOut : ErrorCode.None;
        }

        public void Abort() { }
        public void Reset() => Bus.Note($"reset {endpoint:x2}");
        public void Dispose() { }
    }
}
