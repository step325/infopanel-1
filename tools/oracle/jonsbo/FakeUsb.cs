// Recording stand-ins for the parts of HidSharp and LibUsbDotNet the linked
// sources call.
using System;
using System.Collections.Generic;
using LibUsbDotNet.Main;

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
        public string GetSerialNumber() => "SER1";
        public int GetMaxFeatureReportLength() => 9;
        public int GetMaxInputReportLength() => 0;
        public int GetMaxOutputReportLength() => 0;
        public HidStream Open() => new();
        public bool TryOpen(out HidStream stream)
        {
            stream = new HidStream();
            return true;
        }
    }

    public class HidStream : IDisposable
    {
        private byte[] _last = new byte[9];
        public int WriteTimeout { get; set; }
        public int ReadTimeout { get; set; }

        public void SetFeature(byte[] report)
        {
            _last = (byte[])report.Clone();
            Bus.Note($"set {Bus.Hex(report, 0, report.Length)}");
        }

        // The reply echoes the request; B5 C0 xx gives four bytes of the EDID
        // and register 00 32 says a panel is there.
        public void GetFeature(byte[] report)
        {
            Array.Copy(_last, report, 4);
            if (_last[1] == 0xB5 && _last[2] == 0xC0) Array.Copy(Bus.Edid, _last[3], report, 4, 4);
            if (_last[1] == 0xB5 && _last[2] == 0x00 && _last[3] == 0x32) report[4] = 1;
            Bus.Note("get");
        }

        public void Dispose() => Bus.Note("close hid");
    }
}

namespace LibUsbDotNet
{
    public interface IUsbDevice
    {
        bool SetConfiguration(byte config);
        bool ClaimInterface(int number);
        bool ReleaseInterface(int number);
    }

    public class UsbDevice : IUsbDevice
    {
        public static List<UsbRegistry> AllDevices => [new UsbRegistry()];
        public static UsbDevice OpenUsbDevice(UsbDeviceFinder finder) => new();
        public List<UsbConfigInfo> Configs => [new UsbConfigInfo()];
        public bool IsOpen => true;
        public bool SetConfiguration(byte config) { Bus.Note($"configuration {config}"); return true; }
        public bool ClaimInterface(int number) { Bus.Note($"claim {number}"); return true; }
        public bool ReleaseInterface(int number) { Bus.Note($"release {number}"); return true; }
        public void Close() => Bus.Note("close usb");
        public UsbEndpointWriter OpenEndpointWriter(WriteEndpointID endpoint) => new((int)endpoint);
    }

    public class UsbEndpointWriter(int endpoint) : IDisposable
    {
        public ErrorCode Write(byte[] buffer, int offset, int count, int timeout, out int written)
        {
            Bus.Note($"W {endpoint} {timeout} {Bus.Describe(buffer, offset, count)}");
            written = count;
            var end = offset + count;
            if (count >= 8 && buffer[end - 8] == 0xFF && buffer[end - 7] == 0xC0 && buffer[end - 1] == 0) Bus.Picture();
            return ErrorCode.None;
        }

        public bool Reset() { Bus.Note("reset"); return true; }
        public void Dispose() { }
    }
}

namespace LibUsbDotNet.Main
{
    public enum ErrorCode { None, IoTimedOut }
    public enum WriteEndpointID { Ep01 = 1, Ep02, Ep03, Ep04 }
    public class UsbDeviceFinder(int vid, int pid) { public int Vid = vid; public int Pid = pid; }

    public class UsbRegistry
    {
        public int Vid => 0x345F;
        public int Pid => 0x9132;
        public Dictionary<string, object> DeviceProperties { get; } = new() { ["DeviceID"] = "" };
        public string DevicePath => "fake-usb";
        public LibUsbDotNet.UsbDevice Device => new();
    }

    public class UsbConfigInfo { public List<UsbInterfaceInfo> InterfaceInfoList => [new()]; }
    public class UsbInterfaceInfo
    {
        public Descriptors Descriptor => new();
        public List<UsbEndpointInfo> EndpointInfoList => [new()];
    }
    public class UsbEndpointInfo { public Descriptors Descriptor => new(); }
    public class Descriptors
    {
        public byte EndpointID => 0x04;
        public byte InterfaceID => 3;
    }
}
