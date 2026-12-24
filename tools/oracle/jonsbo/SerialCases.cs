// The original serial devices and their tasks on the recording port.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.JlPanel;
using InfoPanel.JonsboPanel;
using InfoPanel.Models;
using InfoPanel.Services;

namespace OracleJonsbo;

public static class SerialCases
{
    private static byte[] Pattern(int length) => Enumerable.Range(0, length).Select(i => (byte)(i % 251 + 1)).ToArray();
    private static string Hex(byte[] data) => data.Length == 0 ? "-" : Convert.ToHexString(data).ToLowerInvariant();
    private static byte[] Text(string text) => Encoding.Latin1.GetBytes(text);
    private static byte[] Reply(string json) => JlSerialDevice.BuildFrame(6, Encoding.UTF8.GetBytes(json));

    private static readonly string[] Identities =
    [
        "VMAXB160462*1920S261301227", "VMAXB160462*1920S261301227\r\n\0", " \0VMAXB16462*1920X",
        "VMAXB160462*1920", "VMAX\u00e9B160462*1920S1", "VMAXB1600462*1920S1", "VMAXB160462x1920S1",
        "VMAXB162*1920S1", "VMAXB160462*19201S 9", "SHORT", "VMAXB160000*0000Z",
    ];

    private static readonly (string Name, byte[] Data)[] Replies =
    [
        ("good", Reply("{\"status\":200,\"uid\":\"U1\",\"model\":\"TXW818\",\"version\":\"Ver1.0\",\"width\":480,\"height\":960,\"angle\":0,\"region\":\"sulcs\"}")),
        ("noise", [0x00, 0x12, .. Reply("{\"status\":200,\"width\":1920,\"height\":462}")]),
        ("case", Reply("{\"Status\":200,\"WIDTH\":320,\"Height\":240,\"extra\":[1]}\0\0")),
        ("nostatus", Reply("{\"width\":480,\"height\":960}")),
        ("refused", Reply("{\"status\":500}")),
        ("textwidth", Reply("{\"status\":200,\"width\":\"480\"}")),
        ("nullheight", Reply("{\"status\":200,\"height\":null}")),
        ("float", Reply("{\"status\":200.0}")),
        ("textangle", Reply("{\"status\":200,\"angle\":\"0\"}")),
        ("error-byte", JlSerialDevice.BuildFrame(6, [0x02])),
        ("not-json", Reply("hello")),
        ("trailing", Reply("{\"status\":200} x")),
        ("bad-magic", [0x55, 0x55, 0xAA, 0x08, 0x00, 0x06, 0x01, 0x0E, 0x01]),
        ("short-length", [0x55, 0xAA, 0x06, 0x00, 0x06, 0x00]),
        ("silent", []),
    ];

    public static List<string> Protocol()
    {
        var lines = new List<string>();
        Bus.Reset();
        foreach (var (cmd, payload) in new (byte, byte[])[] { (6, []), (0x11, []), (3, [0]), (3, [50]), (3, [100]), (0x21, []) })
            lines.Add($"command {cmd} {Hex(payload)} {Hex(JlSerialDevice.BuildFrame(cmd, payload))}");

        var jl = JlSerialDevice.Open("COM5")!;
        foreach (var jpeg in new[] { new byte[] { 0xFF, 0xD8, 0xFF, 0xD9 }, Enumerable.Repeat((byte)0xFF, 1000).ToArray(), Pattern(70000) })
        {
            Bus.Reset();
            jl.SendJpegFrame(jpeg);
            lines.Add($"envelope {jpeg.Length}");
            lines.AddRange(Bus.Take());
        }
        Bus.Reset();
        foreach (var value in new[] { -1, 0, 101 }) jl.SetBrightness(value);
        lines.Add("light");
        lines.AddRange(Bus.Take());

        foreach (var (name, data) in Replies)
        {
            Bus.Reset();
            Bus.Replies.Enqueue(data);
            var info = jl.GetDeviceInfo();
            var seen = info == null ? "-" : $"{info.Status};{info.Width};{info.Height};{info.Model};{info.Uid};{info.Version}";
            lines.Add($"info {name} {Hex(data)} {seen}");
        }
        jl.Dispose();

        var ds916 = JonsboSerialDevice.Open("COM5")!;
        foreach (var raw in Identities)
        {
            Bus.Reset();
            Bus.Replies.Enqueue(Text(raw));
            var id = ds916.GetIdentity();
            var seen = id == null ? "-" : $"{id.Model};{id.Width};{id.Height};{id.Serial}";
            lines.Add($"identity {Hex(Text(raw))} {seen}");
        }
        ds916.Dispose();
        return lines;
    }

    private static void SetBlack(object task, int length) =>
        task.GetType().GetField("_cachedBlackJpeg", BindingFlags.Instance | BindingFlags.NonPublic)!
            .SetValue(task, Pattern(length));

    private static async Task<IEnumerable<string>> Run(string name, BackgroundTask task, PanelDevice device, Action<int> onPicture, Func<bool> done)
    {
        Bus.OnPicture = onPicture;
        await task.StartAsync();
        for (var i = 0; i < 1000 && !done(); i++) await Task.Delay(10);
        await task.StopAsync();
        for (var i = 0; i < 300 && !Bus.Take().Contains("close"); i++) await Task.Delay(10);
        return new[] { $"case {name}" }.Concat(Bus.Take())
            .Append($"name {device.RuntimeProperties.Name}").Append($"error {device.Error}");
    }

    private static async Task<IEnumerable<string>> Ds916(string name, int frames, params string[] replies)
    {
        Bus.Reset();
        foreach (var reply in replies) Bus.Replies.Enqueue(Text(reply));
        ConfigModel.Instance.Profile = null;
        var device = new JonsboPanelDevice { Model = JonsboPanelModel.DS916, TargetFrameRate = 5 };
        var task = new JonsboPanelDeviceTask(device);
        SetBlack(task, 1000);
        return await Run(name, task, device, n => { if (n == frames) _ = task.StopAsync(); }, () => Bus.Pictures >= frames);
    }

    private static async Task<IEnumerable<string>> Jl(string name, int frames, byte[] reply)
    {
        Bus.Reset();
        Bus.Replies.Enqueue(reply);
        ConfigModel.Instance.Profile = null;
        var device = new JlPanelDevice { Model = JlPanelModel.ChillArc360, Brightness = 80, TargetFrameRate = 5 };
        var task = new JlPanelDeviceTask(device);
        SetBlack(task, 1000);
        void Picture(int n)
        {
            if (n == 2) device.Brightness = 50;
            if (n == frames) _ = task.StopAsync();
        }
        var refused = frames == 0;
        return await Run(name, task, device, Picture, () => refused ? Bus.Take().Contains("close") : Bus.Pictures >= frames);
    }

    public static async Task<List<string>> Sessions()
    {
        var lines = new List<string>();
        lines.AddRange(await Ds916("ds916", 2, "VMAXB160462*1920S261301227"));
        lines.AddRange(await Ds916("ds916-again", 1, "", "VMAXB160480*1920S9"));
        lines.AddRange(await Jl("jl", 3, Replies[0].Data));
        lines.AddRange(await Jl("jl-refused", 0, Replies[4].Data));
        return lines;
    }
}
