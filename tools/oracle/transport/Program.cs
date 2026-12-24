// The bytes that ip-transport must hand to the system, produced by the original
// C# (Windows SCSI), the Linux port (SG_IO) and HidSharp (report descriptors).
using System;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using HidSharp.Reports;
using InfoPanel.Platform.Linux;
using InfoPanel.ThermalrightPanel;

[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
delegate int Ioctl(uint code, IntPtr input, uint inputSize, IntPtr output, uint outputSize);

[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
delegate void SetHandler(Ioctl handler);

static class Program
{
    private static string Hex(byte[] bytes) => Convert.ToHexString(bytes).ToLowerInvariant();

    private static byte[] Read(IntPtr pointer, int length)
    {
        var bytes = new byte[length];
        Marshal.Copy(pointer, bytes, 0, length);
        return bytes;
    }

    private static Ioctl? current;

    private static void Main()
    {
        var shim = NativeLibrary.Load(System.IO.Path.Combine(AppContext.BaseDirectory, "libkernel32shim.so"));
        DllImportResolver resolve = (name, _, _) => name is "kernel32.dll" or "libc" ? shim : IntPtr.Zero;
        NativeLibrary.SetDllImportResolver(typeof(Program).Assembly, resolve);
        var set = Marshal.GetDelegateForFunctionPointer<SetHandler>(NativeLibrary.GetExport(shim, "oracle_set_handler"));
        current = (_, _, _, _, _) => 1;
        Ioctl forward = (code, input, inputSize, output, outputSize) => current!(code, input, inputSize, output, outputSize);
        set(forward);
        Windows();
        Descriptors();
        Linux();
        Reports();
        GC.KeepAlive(forward);
    }

    // SendScsiCommand: the buffer of IOCTL_SCSI_PASS_THROUGH_DIRECT, the data
    // pointer (offset 24) printed as zeros.
    private static void Windows()
    {
        var device = ScsiPanelDevice.Open(@"\\.\PhysicalDrive1")!;
        var send = typeof(ScsiPanelDevice).GetMethod("SendScsiCommand", BindingFlags.NonPublic | BindingFlags.Instance)!;
        var cdb = typeof(ScsiPanelDevice).GetMethod("BuildCdb", BindingFlags.NonPublic | BindingFlags.Static)!;
        current = (code, input, size, _, _) =>
        {
            var bytes = Read(input, (int)size);
            Array.Clear(bytes, 24, 8);
            Console.WriteLine($"  ioctl 0x{code:X} size {size}: {Hex(bytes)}");
            return 1;
        };
        foreach (var (name, command, length, direction) in new[] { ("poll", 0xF5u, 0xE100, (byte)1), ("block 2", 0x20101F5u, 8192, (byte)0) })
        {
            var block = (byte[])cdb.Invoke(null, [command, (uint)length])!;
            Console.WriteLine($"{name}: cdb {Hex(block)} data {length} direction {direction}");
            send.Invoke(device, [block, new byte[length], direction]);
        }
        current = (_, input, _, _, _) =>
        {
            Marshal.WriteByte(input, 2, 2);
            Marshal.WriteByte(input, 62, 0xf5);
            Marshal.WriteByte(input, 72, 0x24);
            Marshal.WriteByte(input, 73, 0x01);
            return 1;
        };
        var ok = send.Invoke(device, [new byte[16], new byte[8], (byte)0]);
        object? Field(string field) => typeof(ScsiPanelDevice).GetField(field, BindingFlags.NonPublic | BindingFlags.Instance)!.GetValue(device);
        Console.WriteLine($"check condition: ok {ok} sense key {Field("_lastSenseKey")} asc {Field("_lastAsc")} ascq {Field("_lastAscq")}");
    }

    // FindDevices over a descriptor made here: header of 36 bytes, then strings.
    private static void Descriptors()
    {
        var descriptor = new byte[64];
        BitConverter.GetBytes(40).CopyTo(descriptor, 0);
        BitConverter.GetBytes(64).CopyTo(descriptor, 4);
        BitConverter.GetBytes(36).CopyTo(descriptor, 12);
        BitConverter.GetBytes(45).CopyTo(descriptor, 16);
        "USBLCD  \0"u8.ToArray().CopyTo(descriptor, 36);
        " LCD Panel \0"u8.ToArray().CopyTo(descriptor, 45);
        var calls = 0;
        current = (code, input, inputSize, output, outputSize) =>
        {
            if (calls++ == 0)
            {
                Console.WriteLine($"query 0x{code:X} in {inputSize}: {Hex(Read(input, (int)inputSize))} out {outputSize}");
                Console.WriteLine($"descriptor: {Hex(descriptor)}");
            }
            Marshal.Copy(descriptor, 0, output, descriptor.Length);
            return 1;
        };
        var found = ScsiPanelDevice.FindDevices();
        Console.WriteLine($"found {found.Count}: vendor [{found[0].VendorId}] product [{found[0].ProductId}] path {found[0].DevicePath}");
    }

    // SG_IO header, the three pointers (16, 24, 32) printed as zeros.
    private static void Linux()
    {
        var type = typeof(SgIoScsiTransport);
        var transport = (SgIoScsiTransport)Activator.CreateInstance(type, BindingFlags.NonPublic | BindingFlags.Instance, null, [7, "/dev/sg1"], null)!;
        current = (code, input, _, _, _) =>
        {
            var bytes = Read(input, 88);
            Array.Clear(bytes, 16, 24);
            Console.WriteLine($"  ioctl 0x{code:X}: {Hex(bytes)}");
            return 0;
        };
        foreach (var (length, direction, cdbLength) in new[] { (57600, ScsiDataDirection.FromDevice, 20), (8192, ScsiDataDirection.ToDevice, 20), (0, ScsiDataDirection.ToDevice, 6) })
        {
            Console.WriteLine($"sg data {length} {direction} cdb {cdbLength}");
            transport.SendCommand(new byte[cdbLength], new byte[length], direction);
        }
    }

    // HidSharp report lengths include the report number byte.
    private static void Reports()
    {
        var cases = new (string Name, string Hex)[]
        {
            ("unnumbered 512", "0600ff0901a101 0902 1500 26ff00 7508 960002 8102 0903 9102 c0"),
            ("unnumbered 1024 and feature 8", "0600ff0901a101 7508 960004 0902 8102 0903 9102 9508 0904 b102 c0"),
            ("numbered", "0600ff0901a101 8501 7508 953f 0902 8102 8502 75089610000903 9102 8503 7501 9509 0904 8102 c0"),
            ("keyboard bits", "05010906a101 7501 9508 8102 7508 9506 8100 7501 9505 9102 7503 9501 9103 c0"),
        };
        foreach (var (name, hex) in cases)
        {
            var bytes = Convert.FromHexString(hex.Replace(" ", ""));
            var parsed = new ReportDescriptor(bytes);
            Console.WriteLine($"{name}: {Hex(bytes)}");
            Console.WriteLine($"  input {parsed.MaxInputReportLength} output {parsed.MaxOutputReportLength} feature {parsed.MaxFeatureReportLength} ids {parsed.ReportsUseID}");
        }
    }
}
