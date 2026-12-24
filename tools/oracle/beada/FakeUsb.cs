// Recording stand-in for the parts of LibUsbDotNet that the linked sources call.
// The endpoint numbers are checked against the real library in Program.cs.
using System;
using System.Collections.Generic;

namespace LibUsbDotNet.Main
{
    public enum WriteEndpointID : byte { Ep01 = 0x01, Ep02 = 0x02 }
    public enum ReadEndpointID : byte { Ep01 = 0x81, Ep02 = 0x82 }
    public enum ErrorCode { None = 0, IoTimedOut = -7 }

    public class UsbRegistry
    {
        public int Vid = 0x4e58;
        public int Pid = 0x1001;
        public string DevicePath = "fake-path";
        public Dictionary<string, object> DeviceProperties = new();
        public LibUsbDotNet.UsbDevice Device => new LibUsbDotNet.UsbDevice();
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

    public static class Bus
    {
        public static List<UsbRegistry> Devices = new();
        public static byte[] PanelReply = new byte[100];
        public static List<string> Journal = new();
        public static Action<byte, byte[]>? OnWrite;
    }

    // Like a WinUSB device, it is not an IUsbDevice.
    public class UsbDevice : IDisposable
    {
        public static List<UsbRegistry> AllDevices => Bus.Devices;
        public UsbEndpointWriter OpenEndpointWriter(WriteEndpointID id) => new((byte)id);
        public UsbEndpointReader OpenEndpointReader(ReadEndpointID id) => new((byte)id);
        public void Dispose() { }
    }

    public class UsbEndpointWriter(byte endpoint) : IDisposable
    {
        public ErrorCode Write(byte[] data, int timeout, out int written)
        {
            written = data.Length;
            lock (Bus.Journal)
            {
                Bus.Journal.Add($"W {endpoint:x2} {timeout} {Describe(data)}");
            }
            Bus.OnWrite?.Invoke(endpoint, data);
            return ErrorCode.None;
        }

        // Messages are written whole; a frame as its length and repeated pair.
        private static string Describe(byte[] data)
        {
            if (data.Length <= 270) return Convert.ToHexString(data).ToLowerInvariant();
            for (var i = 0; i < data.Length; i++)
            {
                if (data[i] != data[i % 2]) return $"frame {data.Length} mixed";
            }
            return $"frame {data.Length} {data[0]:x2}{data[1]:x2}";
        }

        public void Dispose() { }
    }

    public class UsbEndpointReader(byte endpoint) : IDisposable
    {
        public ErrorCode Read(byte[] buffer, int timeout, out int read)
        {
            read = Math.Min(buffer.Length, Bus.PanelReply.Length);
            Array.Copy(Bus.PanelReply, buffer, read);
            lock (Bus.Journal)
            {
                Bus.Journal.Add($"R {endpoint:x2} {timeout} {buffer.Length}");
            }
            return ErrorCode.None;
        }

        public void Dispose() { }
    }
}
