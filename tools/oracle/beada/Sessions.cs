// The original device task, run against the recording USB.
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.Models;
using InfoPanel.Services;
using LibUsbDotNet;
using LibUsbDotNet.Main;

namespace OracleBeada;

public static class Sessions
{
    private const string Id = @"USB\VID_4E58&PID_1001\ABC123";

    // Name, reply, size the picture is drawn at, brightness and what stops it.
    public static async Task<List<string>> Run()
    {
        var lines = new List<string>();
        var writeThrough = ParserVectors.Reply(2, 1, 2, 100, 200, "ABC123");
        var legacy = ParserVectors.Reply(0, 0, 1, 64, 32, "ABC123");
        lines.AddRange(await Scenario("write-through", writeThrough, 480, 1280, 80));
        lines.AddRange(await Scenario("legacy", legacy, 64, 32, 80));
        lines.AddRange(await Scenario("stopped-in-wait", writeThrough, 480, 1280, null));
        return lines;
    }

    private static async Task<IEnumerable<string>> Scenario(string name, byte[] reply, int width, int height, int? next)
    {
        Bus.Journal.Clear();
        Bus.PanelReply = reply;
        var registry = new UsbRegistry();
        registry.DeviceProperties["DeviceID"] = Id;
        registry.DeviceProperties["LocationInformation"] = "Port_#0001.Hub_#0002";
        Bus.Devices = [registry];
        ConfigModel.Instance.Profile.Width = width;
        ConfigModel.Instance.Profile.Height = height;

        var device = new BeadaPanelDevice { DeviceId = Id, Brightness = 50 };
        var frames = new SemaphoreSlim(0);
        Bus.OnWrite = (_, data) =>
        {
            if (data.Length > 270) frames.Release();
        };
        var task = new BeadaPanelDeviceTask(device);
        await task.StartAsync();
        if (next is int brightness)
        {
            await frames.WaitAsync();
            device.Brightness = brightness;
            await Task.Delay(400);
        }
        else
        {
            await Task.Delay(800);
        }
        await task.StopAsync();

        // Consecutive repeats of a line are one line: the number of frames is a matter of timing.
        var journal = Bus.Journal.Where((line, i) => i == 0 || line != Bus.Journal[i - 1]);
        return journal.Select(line => $"{name} {line}").ToList();
    }
}
