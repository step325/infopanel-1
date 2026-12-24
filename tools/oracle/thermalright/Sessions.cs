// The original device task, run against the recording USB and HID. The pictures
// are either the task's cached frame, set to known bytes, or a drawn colour.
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

namespace OracleThermalright;

public record Case(string Name, ThermalrightPanelModel Saved, byte[][] Replies)
{
    public int Data { get; init; } = 10;
    public int Brightness { get; init; } = 100;
    public bool Draw { get; init; }
    public byte[][]? Bulk { get; init; }
}

public static partial class Sessions
{
    public static byte[] Pattern(int length) =>
        Enumerable.Range(0, length).Select(i => (byte)(i % 251 + 1)).ToArray();

    private static string Hex(byte[] data) => data.Length == 0 ? "-" : Convert.ToHexString(data).ToLowerInvariant();

    private static async Task<IEnumerable<string>> Run(Case scenario)
    {
        Bus.Reset();
        foreach (var reply in scenario.Replies) Bus.Replies.Enqueue(reply);
        var hid = ThermalrightPanelModelDatabase.Models.TryGetValue(scenario.Saved, out var info)
            && info.TransportType == ThermalrightTransportType.Hid;
        if (!hid)
            Bus.Devices = [Registry(0x87ad, 0x70db, [[0x81, 0x01]])];
        else if (scenario.Bulk != null)
            Bus.Devices = [Registry(0x0416, 0x5302, scenario.Bulk)];

        var device = new ThermalrightPanelDevice { Model = scenario.Saved, Brightness = scenario.Brightness };
        var task = new ThermalrightPanelDeviceTask(device);
        ConfigModel.Instance.Profile = scenario.Draw ? new Profile() : null;
        if (scenario.Draw)
            (PanelDrawTask.Width, PanelDrawTask.Height) = (info!.RenderWidth, info.RenderHeight);
        else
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
            $"data {(scenario.Draw ? "draw" : scenario.Data.ToString())}",
            $"brightness {scenario.Brightness}",
        };
        if (scenario.Bulk != null)
            lines.Add("bulk " + string.Join('/', scenario.Bulk.Select(Hex)));
        lines.AddRange(scenario.Replies.Select(reply => $"reply {Hex(reply)}"));
        lock (Bus.Journal) lines.AddRange(Bus.Journal);
        var seen = device.RuntimeProperties;
        lines.Add($"result {device.Model};{seen.Name};{seen.SerialNumber};{seen.DeviceInfo};{device.Error.Split('\n')[0]}");
        return lines;
    }

    private static UsbRegistry Registry(int vid, int pid, byte[][] interfaces)
    {
        var registry = new UsbRegistry { Vid = vid, Pid = pid, Interfaces = interfaces };
        registry.DeviceProperties["DeviceID"] = "";
        return registry;
    }

    private static async Task<List<string>> All(IEnumerable<Case> cases)
    {
        var lines = new List<string>();
        foreach (var scenario in cases)
        {
            lines.AddRange(await Run(scenario));
            Console.WriteLine(scenario.Name);
        }
        return lines;
    }
}
