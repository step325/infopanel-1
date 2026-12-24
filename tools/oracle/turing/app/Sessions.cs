// The original device tasks, run against the recording USB.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.LianLiPanel;
using InfoPanel.Models;
using InfoPanel.Services;
using InfoPanel.TuringPanel;
using LibUsbDotNet;
using LibUsbDotNet.Main;

namespace OracleTuring;

public static class Sessions
{
    private const string Id = @"USB\VID_1CBE&PID_0088\ABC123";

    public static async Task<List<string>> Run()
    {
        var lines = new List<string>();
        foreach (var lianLi in new[] { false, true })
        {
            lines.AddRange(await Scenario("normal", lianLi, _ => Zeros(), 2));
            lines.AddRange(await Scenario("sync-fails", lianLi, _ => null, 0));
            lines.AddRange(await Scenario("short-reply", lianLi, _ => new byte[511], 0));
            lines.AddRange(await Scenario("no-sync-after-light", lianLi, last => last.Command == 10 && last.Lit ? null : Zeros(), 0));
            lines.AddRange(await Scenario("silent-image", lianLi, last => last.Command == 101 ? null : Zeros(), lianLi ? 2 : 0));
        }
        var levels = new Queue<byte>([5, 5, 2]);
        lines.AddRange(await Scenario("busy", true, last => last.Command switch
        {
            101 => Zeros(5),
            122 => Zeros(levels.Count > 0 ? levels.Dequeue() : (byte)0),
            _ => Zeros(),
        }, 1));
        lines.AddRange(await Scenario("busy-silent-query", true,
            last => last.Command == 122 ? null : Zeros(last.Command == 101 ? (byte)5 : (byte)0), 1));
        lines.AddRange(await Scenario("level-three", true, last => Zeros(last.Command == 101 ? (byte)3 : (byte)0), 1));
        return lines;
    }

    private static byte[] Zeros(byte level = 0)
    {
        var reply = new byte[512];
        reply[8] = level;
        return reply;
    }

    // The last command written and whether a brightness has been sent.
    private record Last(int Command, bool Lit);

    private static Last LastCommand()
    {
        lock (Bus.Journal)
        {
            var commands = Bus.Journal.Where(e => e.Kind == 'W' && Journal.IsPacket(e.Data))
                .Select(e => (int)Journal.Decrypt(e.Data)[0]).ToList();
            return new Last(commands.LastOrDefault(), commands.Contains(14));
        }
    }

    private static BackgroundTask Prepare(bool lianLi, out UsbPanel device)
    {
        var registry = new UsbRegistry { Vid = 0x1cbe, Pid = lianLi ? 0xa088 : 0x0088 };
        registry.DeviceProperties["DeviceID"] = Id;
        Bus.Devices = [registry];
        ConfigModel.Instance.Profile.Width = 480;
        ConfigModel.Instance.Profile.Height = 1920;
        if (lianLi)
        {
            var info = LianLiPanelModelDatabase.Models[LianLiPanelModel.UniversalScreen88Inch];
            var panel = new LianLiPanelDevice { DeviceId = Id, Brightness = 50, ModelInfo = info };
            device = panel;
            return new LianLiPanelDeviceTask(panel);
        }
        var turing = new TuringPanelDevice
        {
            DeviceId = Id, Brightness = 50,
            ModelInfo = TuringPanelModelDatabase.Models[TuringPanelModel.REV_88INCH_USB],
        };
        device = turing;
        return new TuringPanelUsbDeviceTask(turing);
    }

    // With frames: one is rendered, the brightness goes to 80, then maybe another.
    private static async Task<IEnumerable<string>> Scenario(string name, bool lianLi, Func<Last, byte[]?> reply, int frames)
    {
        lock (Bus.Journal) Bus.Journal.Clear();
        UsbPanel.Errors.Clear();
        while (ConfigModel.Instance.Frames.Wait(0)) { }
        var task = Prepare(lianLi, out var device);
        var sent = new SemaphoreSlim(0);
        var jpegs = 0;
        Bus.Reply = () => reply(LastCommand());
        Bus.OnWrite = data =>
        {
            var payload = Journal.IsPacket(data) ? data.Skip(512).ToArray() : data;
            if (payload is not [0xff, 0xd8, ..]) return;
            // Lian Li clears its picture layer with a JPEG before the first frame.
            if (!lianLi || ++jpegs > 1) sent.Release();
        };
        ConfigModel.Instance.Frames.Release();
        await task.StartAsync();
        if (frames > 0)
        {
            if (!await sent.WaitAsync(10_000)) throw new InvalidOperationException($"{name}: no frame");
            await Task.Delay(300);
            if (frames > 1)
            {
                device.Brightness = 80;
                await Task.Delay(700);
                ConfigModel.Instance.Frames.Release();
                if (!await sent.WaitAsync(10_000)) throw new InvalidOperationException($"{name}: no second frame");
                await Task.Delay(300);
            }
        }
        else
        {
            await Task.Delay(2500);
        }
        await task.StopAsync();
        var family = lianLi ? "lianli" : "turing";
        lock (Bus.Journal)
        {
            return Bus.Journal.Select(e => $"{family} {name} {Journal.Line(e, lianLi)}")
                .Concat(UsbPanel.Errors.Select(e => $"{family} {name} E {e}")).ToList();
        }
    }
}
