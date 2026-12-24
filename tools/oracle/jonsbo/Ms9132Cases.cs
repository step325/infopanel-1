// The original device tasks run against the recording HID and USB.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.JonsboPanel;
using InfoPanel.Models;
using InfoPanel.Services;

namespace OracleJonsbo;

public static class Ms9132Cases
{
    public static byte[] MakeEdid(int width, int height, string name)
    {
        var e = new byte[128];
        for (var i = 1; i < 7; i++) e[i] = 0xFF;
        e[0x36] = 0x10; e[0x37] = 0x27;
        e[0x38] = (byte)width; e[0x3A] = (byte)((width >> 8) << 4);
        e[0x3B] = (byte)height; e[0x3D] = (byte)((height >> 8) << 4);
        if (name.Length > 0)
        {
            e[0x5A + 3] = 0xFC;
            var text = Encoding.Latin1.GetBytes((name + "\n").PadRight(13).Substring(0, 13));
            Array.Copy(text, 0, e, 0x5A + 5, 13);
        }
        return e;
    }

    private static readonly (string Name, byte[] Edid)[] Edids =
    [
        ("ds339", MakeEdid(376, 960, "VMAXB01")),
        ("vmax", MakeEdid(320, 960, "VMAX46")),
        ("tall", MakeEdid(600, 1600, "")),
        ("v360", MakeEdid(320, 240, "V360 ")),
        ("odd", MakeEdid(800, 1280, "A\u00e9B")),
        ("nosize", MakeEdid(0, 960, "NAMED")),
        ("zeros", new byte[128]),
    ];

    // What the C# reads of each EDID, and its table of mode indexes.
    public static IEnumerable<string> Edid()
    {
        var parse = typeof(JonsboMs9132Device).GetMethod("ParseEdid", BindingFlags.Instance | BindingFlags.NonPublic)!;
        foreach (var (name, edid) in Edids)
        {
            var device = (JonsboMs9132Device)Activator.CreateInstance(typeof(JonsboMs9132Device))!;
            parse.Invoke(device, [edid]);
            var size = device.EdidResolution is { } s ? $"{s.Width}x{s.Height}" : "-";
            yield return $"edid {name} {Convert.ToHexString(edid).ToLowerInvariant()} {size} [{device.EdidPanelName}]";
        }
        foreach (var (w, h) in new[] { (480, 480), (240, 320), (320, 240), (240, 240), (480, 272), (360, 960), (376, 960), (320, 960), (600, 1600), (600, 576) })
            yield return $"vic {w}x{h} {JonsboMs9132Device.GetVicForResolution(w, h)?.ToString() ?? "-"}";
    }

    private static async Task<IEnumerable<string>> Run(string name, BackgroundTask task, PanelDevice device, int frames, string last)
    {
        Bus.OnPicture = n => { if (n == frames) _ = task.StopAsync(); };
        await task.StartAsync();
        for (var i = 0; i < 2000 && !Bus.Take().Contains(last); i++) await Task.Delay(10);
        await task.StopAsync();
        return new[] { $"case {name}" }.Concat(Bus.Take()).Append($"name {device.RuntimeProperties.Name}");
    }

    private static async Task<IEnumerable<string>> Jonsbo(string name, byte[] edid, int width, int height, int brightness, int frames)
    {
        Bus.Reset(edid);
        ConfigModel.Instance.Profile = new Profile();
        (PanelDrawTask.Width, PanelDrawTask.Height) = (width, height);
        // GenerateBgrFrame reads a disposed bitmap when EnsureBitmapSize gives
        // the rendered one back (no rotation, profile of the size of the panel):
        // the native library then crashes. A half turn makes a new bitmap.
        PanelDrawTask.HalfTurned = true;
        var device = new JonsboPanelDevice
        {
            Model = JonsboPanelModel.DS339,
            Brightness = brightness,
            TargetFrameRate = 60,
            Rotation = InfoPanel.ViewModels.LCD_ROTATION.Rotate180FlipNone,
        };
        return await Run(name, new JonsboPanelDeviceTask(device), device, frames, "close usb");
    }

    public static async Task<List<string>> Ds339()
    {
        var lines = new List<string>();
        lines.AddRange(await Jonsbo("native", Edids[0].Edid, 376, 960, 100, 3));
        lines.AddRange(await Jonsbo("dimmed", Edids[0].Edid, 376, 960, 50, 1));
        lines.AddRange(await Jonsbo("vmax-edid", Edids[1].Edid, 320, 960, 100, 1));
        lines.AddRange(await Jonsbo("tall-edid", Edids[2].Edid, 376, 960, 100, 1));
        lines.AddRange(await Jonsbo("no-edid", Edids[6].Edid, 376, 960, 100, 1));
        return lines;
    }

    private static async Task<IEnumerable<string>> VmaxRun(string name, int brightness, bool on, int frames)
    {
        Bus.Reset(Edids[1].Edid);
        ConfigModel.Instance.Profile = new Profile();
        (PanelDrawTask.Width, PanelDrawTask.Height) = (320, 960);
        PanelDrawTask.HalfTurned = false;
        var device = new VmaxPanelDevice { Brightness = brightness, ScreenSwitch = on };
        return await Run(name, new VmaxPanelDeviceTask(device), device, frames, "close usb");
    }

    public static async Task<List<string>> Vmax()
    {
        var lines = new List<string>();
        lines.AddRange(await VmaxRun("default", 99, true, 3));
        lines.AddRange(await VmaxRun("full", 100, true, 1));
        lines.AddRange(await VmaxRun("half-off", 50, false, 2));
        return lines;
    }
}
