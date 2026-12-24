// The original serial task, run against the fake port: one scripted step per turn
// of its loop.
using System;
using System.Collections.Generic;
using System.IO.Ports;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using InfoPanel;
using InfoPanel.Models;
using InfoPanel.TuringPanel;

namespace OracleTuringSerial;

public abstract record Step;
public record Show(Picture Picture, params string[] Status) : Step;
public record Light(int Level) : Step;
public record Idle : Step;

public static class Sessions
{
    public static async Task<List<string>> Run(string name, TuringPanelModel model, byte[] hello, int light, params Step[] steps)
    {
        Wire.Reset();
        var panel = new Panel(hello);
        Wire.Answer = panel.Answer;
        var device = new TuringPanelDevice
        {
            Brightness = light,
            ModelInfo = TuringPanelModelDatabase.Models[model],
        };
        var turn = 0;
        var done = new SemaphoreSlim(0);
        ConfigModel.Instance.Turn = () =>
        {
            if (turn >= steps.Length)
            {
                done.Release();
                return null;
            }
            var step = steps[turn];
            Wire.Note('T', $"{turn++} {Describe(step)}");
            switch (step)
            {
                case Show show:
                    foreach (var status in show.Status) panel.Status.Enqueue(status);
                    PanelDrawTask.Picture = show.Picture.Draw;
                    return new Profile();
                case Light change:
                    device.Brightness = change.Level;
                    return null;
                default:
                    return null;
            }
        };
        var task = new TuringPanelSerialTask(device);
        await task.StartAsync();
        if (steps.Length > 0 && !await done.WaitAsync(60_000)) throw new InvalidOperationException($"{name}: stuck");
        await Task.Delay(steps.Length > 0 ? 50 : 800);
        await task.StopAsync();
        var lines = new List<string> { $"{name} model {model} {light} {(hello.Length == 0 ? "-" : Convert.ToHexString(hello).ToLowerInvariant())}" };
        lines.AddRange(Journal.Lines(name));
        return lines;
    }

    private static string Describe(Step step) => step switch
    {
        Show show => $"show {show.Picture.Spec()}",
        Light change => $"light {change.Level}",
        _ => "idle",
    };
}
