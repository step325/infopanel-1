// The LY, LY1 and ALi sessions of the original device task, on the recording
// bulk endpoints. The LY protocol encodes with GDI+ only when it has a profile:
// without one it sends the cached frame, set to known bytes.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.Models;
using InfoPanel.Services;
using InfoPanel.ThermalrightPanel;
using LibUsbDotNet.Main;
using Model = InfoPanel.ThermalrightPanel.ThermalrightPanelModel;

namespace OracleThermalright;

public record BulkCase(string Name, Model Saved, byte[][] Replies)
{
    public int Data { get; init; } = 1000;
    public int Fps { get; init; } = 1;
}

public static partial class Sessions
{
    private static byte[] LyReply(byte b20, int width, int height, int length = 512)
    {
        var data = new byte[512];
        (data[0], data[1], data[8]) = (0x03, 0xff, 0x01);
        new byte[] { 0x12, 0x34, 0xab, 0xcd }.CopyTo(data, 16);
        (data[20], data[22]) = (b20, 7);
        BitConverter.GetBytes(width).CopyTo(data, 24);
        BitConverter.GetBytes(height).CopyTo(data, 28);
        return data.Take(length).ToArray();
    }

    private static byte[] AliReply(byte type, int length = 1024)
    {
        var data = new byte[1024];
        (data[0], data[1]) = (type, 2);
        new byte[] { 0xde, 0xad, 0xbe, 0xef }.CopyTo(data, 10);
        return data.Take(length).ToArray();
    }

    private static readonly byte[] Ack = [0xaa];

    private static (int Pid, byte[][] Endpoints) Usb(Model saved) => saved switch
    {
        Model.TrofeoVision916LY1 => (0x5409, [[0x81, 0x02]]),
        Model.AliVision320x240 or Model.AliVision320x320 => (0x5406, [[0x81, 0x02]]),
        _ => (0x5408, [[0x81, 0x09]]),
    };

    private static async Task<IEnumerable<string>> RunBulk(BulkCase scenario)
    {
        Bus.Reset();
        foreach (var reply in scenario.Replies) Bus.Replies.Enqueue(reply);
        var (pid, endpoints) = Usb(scenario.Saved);
        var id = $@"USB\VID_0416&PID_{pid:X4}\1";
        var registry = Registry(0x0416, pid, endpoints);
        registry.DeviceProperties["DeviceID"] = id;
        Bus.Devices = [registry];

        var device = new ThermalrightPanelDevice
        {
            DeviceId = id,
            Model = scenario.Saved,
            TargetFrameRate = scenario.Fps,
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

        var lines = new List<string>
        {
            $"case {scenario.Name}",
            $"saved {scenario.Saved}",
            $"data {scenario.Data}",
        };
        lines.AddRange(scenario.Replies.Select(reply => $"reply {Hex(reply)}"));
        lock (Bus.Journal) lines.AddRange(ReadFirst(Bus.Journal));
        var seen = device.RuntimeProperties;
        lines.Add($"result {device.Model};{seen.Name};{seen.SerialNumber};{seen.DeviceInfo};{device.Error.Split('\n')[0]}");
        return lines;
    }

    // The init write and its read run on two threads: the read is put first, as
    // the port posts it.
    private static List<string> ReadFirst(List<string> journal)
    {
        var lines = journal.ToList();
        var at = lines.FindIndex(line => line.StartsWith("W "));
        if (at >= 0 && at + 1 < lines.Count && lines[at + 1].StartsWith("R "))
            (lines[at], lines[at + 1]) = (lines[at + 1], lines[at]);
        return lines;
    }

    private static async Task<List<string>> AllBulk(IEnumerable<BulkCase> cases)
    {
        var lines = new List<string>();
        foreach (var scenario in cases)
        {
            lines.AddRange(await RunBulk(scenario));
            Console.WriteLine(scenario.Name);
        }
        return lines;
    }

    public static Task<List<string>> Ly()
    {
        const Model v1 = Model.TrofeoVision916, v2 = Model.TrofeoVision916V2;
        const Model v113 = Model.TrofeoVision113, ly1 = Model.TrofeoVision916LY1;
        BulkCase One(string name, Model saved, byte[] reply, int data = 1000) =>
            new(name, saved, [reply, Ack]) { Data = data };
        var wrong = LyReply(1, 1920, 480);
        (wrong[0], wrong[8]) = (7, 9);
        var cases = new List<BulkCase>
        {
            One("v1", v1, LyReply(1, 1920, 480)),
            One("v2-599", v1, LyReply(2, 1920, 599)),
            One("b20-0-600", v1, LyReply(0, 1920, 600)),
            One("b20-3-480", v1, LyReply(3, 1920, 480)),
            One("v113", v1, LyReply(5, 1920, 480)),
            One("saved-113", v113, LyReply(1, 1920, 480)),
            One("saved-v2", v2, LyReply(1, 1920, 599)),
            One("saved-v2-113", v2, LyReply(5, 1920, 599)),
            new("silent", v1, []),
            new("silent-v2", v2, []),
            One("wrong-header", v1, wrong),
            One("short19", v1, LyReply(5, 1280, 599, 19)),
            One("short20", v1, LyReply(5, 1280, 599, 20)),
            One("short21", v1, LyReply(5, 1280, 599, 21)),
            One("short31", v1, LyReply(1, 1280, 599, 31)),
            One("short32", v1, LyReply(1, 1280, 599, 32)),
            One("other-width", v1, LyReply(1, 1280, 480)),
            One("too-wide", v1, LyReply(1, 5000, 480)),
            new("no-ack", v1, [LyReply(1, 1920, 480)]) { Fps = 30 },
            One("ly1", ly1, LyReply(1, 1920, 480, 511)),
            One("ly1-599", ly1, LyReply(5, 1920, 599, 511)),
            new("ly1-silent", ly1, []),
            new("ly1-no-ack", ly1, [LyReply(1, 1920, 480, 511)]) { Fps = 30 },
        };
        foreach (var n in new[] { 1, 495, 496, 497, 992, 1984, 10000 })
        {
            cases.Add(One($"data-{n}", v1, LyReply(1, 1920, 480), n));
            cases.Add(One($"ly1-data-{n}", ly1, LyReply(1, 1920, 480, 511), n));
        }
        return AllBulk(cases);
    }

    public static Task<List<string>> Ali()
    {
        const Model square = Model.AliVision320x320, wide = Model.AliVision320x240;
        BulkCase One(string name, Model saved, byte[] reply, int data) =>
            new(name, saved, [reply, Ack]) { Data = data };
        return AllBulk(
        [
            One("type54", square, AliReply(54), 153600),
            One("type101", wide, AliReply(101), 204800),
            One("type102", square, AliReply(102), 204800),
            One("type0", square, AliReply(0), 204800),
            One("short1", square, AliReply(54, 1), 153600),
            One("short13", wide, AliReply(101, 13), 204800),
            One("short14", wide, AliReply(101, 14), 204800),
            new("silent", square, []) { Data = 204800 },
            new("silent-240", wide, []) { Data = 153600 },
            new("no-ack", square, [AliReply(101)]) { Data = 204800, Fps = 30 },
        ]);
    }
}
