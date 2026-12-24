// The SCSI sessions of the original device task and ScsiPanelDevice, which runs
// unchanged: the kernel32 it calls is shim.c, and each command is journaled as
// direction, timeout in seconds, size of the structure, block, length and hash.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.Models;
using InfoPanel.Services;
using InfoPanel.ThermalrightPanel;
using Model = InfoPanel.ThermalrightPanel.ThermalrightPanelModel;

namespace OracleThermalright;

// Poll answers in order; an empty one is a command the system refuses.
public record ScsiCase(string Name, byte[][] Replies, int Data)
{
    public bool RefuseInit { get; init; }
}

public static partial class Sessions
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int Ioctl(uint code, IntPtr buffer, uint size);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void SetHandler(Ioctl handler);

    private static ScsiCase _scsi = new("", [], 0);
    private static readonly Ioctl Handler = OnIoctl;

    private static void LoadShim()
    {
        var library = NativeLibrary.Load(System.IO.Path.Combine(AppContext.BaseDirectory, "libkernel32shim.so"));
        NativeLibrary.SetDllImportResolver(typeof(ScsiPanelDevice).Assembly,
            (name, _, _) => name == "kernel32.dll" ? library : IntPtr.Zero);
        var set = Marshal.GetDelegateForFunctionPointer<SetHandler>(
            NativeLibrary.GetExport(library, "oracle_set_handler"));
        set(Handler);
    }

    private static int OnIoctl(uint code, IntPtr buffer, uint size)
    {
        if (code != 0x4D014) return 0;
        var cdb = new byte[Marshal.ReadByte(buffer, 6)];
        Marshal.Copy(buffer + 36, cdb, 0, cdb.Length);
        var read = Marshal.ReadByte(buffer, 8) == 1;
        var data = new byte[Marshal.ReadInt32(buffer, 12)];
        var pointer = Marshal.ReadIntPtr(buffer, 24);
        var head = $"{Marshal.ReadInt32(buffer, 16)} {size} {Convert.ToHexString(cdb).ToLowerInvariant()}";
        if (read)
        {
            Bus.Note($"S in {head} {data.Length}");
            if (!Bus.Replies.TryDequeue(out var reply) || reply.Length == 0) return 0;
            Marshal.Copy(reply, 0, pointer, Math.Min(reply.Length, data.Length));
            return 1;
        }
        Marshal.Copy(pointer, data, 0, data.Length);
        Bus.Note($"S out {head} {Bus.Describe(data, 0, data.Length)}");
        if (cdb[0] == 0xf5 && cdb[2] == 0x01) Bus.FrameSeen = true;
        return _scsi.RefuseInit && cdb[2] == 0x00 && cdb[1] == 0x01 ? 0 : 1;
    }

    private static async Task<IEnumerable<string>> RunScsi(ScsiCase scenario)
    {
        Bus.Reset();
        _scsi = scenario;
        foreach (var reply in scenario.Replies) Bus.Replies.Enqueue(reply);
        var device = new ThermalrightPanelDevice
        {
            Model = Model.EliteVisionScsi,
            DeviceLocation = @"\\.\PhysicalDrive1",
        };
        var task = new ThermalrightPanelDeviceTask(device);
        ConfigModel.Instance.Profile = null;
        typeof(ThermalrightPanelDeviceTask)
            .GetField("_blackFrame", BindingFlags.Instance | BindingFlags.NonPublic)!
            .SetValue(task, Pattern(scenario.Data));

        await task.StartAsync();
        for (var i = 0; i < 1200 && task.IsRunning && !Bus.FrameSeen; i++) await Task.Delay(25);
        await Task.Delay(400);
        await task.StopAsync();

        var lines = new List<string> { $"case {scenario.Name}", $"data {scenario.Data}" };
        lines.AddRange(scenario.Replies.Select(reply => $"reply {Hex(reply)}"));
        lock (Bus.Journal) lines.AddRange(Bus.Journal);
        return lines;
    }

    public static async Task<List<string>> Scsi()
    {
        LoadShim();
        static byte[] Poll(byte first) => [first, 0, 0, 0, 0, 0, 0, 0];
        static byte[] Booting() => [0x64, 0, 0, 0, 0xa1, 0xa2, 0xa3, 0xa4];
        ScsiCase One(string name, byte first, int data) => new(name, [Poll(first)], data);
        var cases = new List<ScsiCase>
        {
            One("240x240", 0x24, 115200),
            One("320x240-2", 0x32, 153600),
            One("320x240-3", 0x33, 153600),
            One("320x320-d", 0x64, 204800),
            One("320x320-e", 0x65, 204800),
            One("unknown-byte", 0x41, 204800),
            new("boot-once", [Booting(), Poll(0x32)], 153600),
            new("boot-always", [Booting(), Booting(), Booting(), Booting(), Booting()], 204800),
            new("refused-twice", [[], [], Poll(0x24)], 115200),
            new("refused-always", [], 204800),
        };
        var lines = new List<string>();
        foreach (var scenario in cases)
        {
            lines.AddRange(await RunScsi(scenario));
            Console.WriteLine(scenario.Name);
        }
        return lines;
    }

    // The block of a command, from the private BuildCdb and Crc32.
    public static List<string> Cdbs()
    {
        const BindingFlags hidden = BindingFlags.Static | BindingFlags.NonPublic;
        var build = typeof(ScsiPanelDevice).GetMethod("BuildCdb", hidden)!;
        var crc = typeof(ScsiPanelDevice).GetMethod("Crc32", hidden)!;
        var check = System.Text.Encoding.ASCII.GetBytes("123456789");
        var lines = new List<string> { $"crc {(uint)crc.Invoke(null, [check, 0, check.Length])!:x8}" };
        foreach (var (command, length) in new (uint, uint)[]
        {
            (0xF5, 0xE100), (0x1F5, 0xE100), (0x101F5, 0xE100), (0x101F5, 0x10000),
            (0x10101F5, 0x10000), (0x30101F5, 0x2000), (0x20101F5, 0x9600), (0xff, 0),
        })
        {
            var cdb = (byte[])build.Invoke(null, [command, length])!;
            lines.Add($"cdb {command:x8} {length} {Convert.ToHexString(cdb).ToLowerInvariant()}");
        }
        return lines;
    }
}
