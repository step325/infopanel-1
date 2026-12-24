using System;
using System.Collections.Generic;
using System.Linq;
using InfoPanel.Models;
using InfoPanel.Enums;

namespace Oracle;

/// `GaugeDisplayItem.EvaluateImageFrame` step after step, and `SensorImageDisplayItem.ShouldShow`.
internal static class GaugeCases
{
    private record Gauge(int Images, double Min, double Max, double Speed, (int Millis, double? Value)[] Steps);

    private static IEnumerable<Gauge> Inputs()
    {
        (int, double?)[] sweep = [(0, 0), (100, 100), (100, 100), (100, 100), (500, 30), (0, 80), (50, 50), (20, null),
            (100, 12.5), (100, 37.5), (100, 62.5), (100, -10), (100, 1000), (100, double.NaN), (100, double.PositiveInfinity)];
        foreach (var images in new[] { 0, 1, 2, 5, 11 })
            foreach (var speed in new[] { 0.0, 4.0, 25.0, -1.0 })
                yield return new(images, 0, 100, speed, sweep);
        yield return new(5, 50, 50, 0, sweep);
        yield return new(5, 100, 0, 10, sweep);
        yield return new(101, -40, 90, 33.3, sweep);
    }

    public static void Write(string path)
    {
        var tsv = new Tsv("images\tmin\tmax\tspeed\tsteps\tframes");
        foreach (var gauge in Inputs())
        {
            var item = new GaugeDisplayItem { MinValue = gauge.Min, MaxValue = gauge.Max, AnimationSpeed = gauge.Speed };
            (item.HwInfoRemoteIndex, item.Id, item.Instance, item.EntryId) = (-1, 1, 2, 3);
            for (var i = 0; i < gauge.Images; i++) item.Images.Add(new ImageDisplayItem { Name = $"{i}" });
            var time = new System.DateTime(2026, 12, 24, 10, 0, 0);
            var frames = new List<string>();
            foreach (var (millis, value) in gauge.Steps)
            {
                InfoPanel.Models.DateTime.Current = time = time.AddMilliseconds(millis);
                var input = value is double v ? new Input("hwinfo", "num", "", 0, 0, 0, v, "") : Input.None;
                input.Publish();
                item.EvaluateImageFrame(out var a, out var b, out var blend);
                frames.Add(a is null ? "-" : b is null ? a.Name : $"{a.Name},{b.Name},{Tsv.Number(blend)}");
            }
            var steps = gauge.Steps.Select(s => $"{s.Millis}:{(s.Value is double v ? Tsv.Number(v) : "")}");
            tsv.Row(gauge.Images, gauge.Min, gauge.Max, gauge.Speed, string.Join(" ", steps), string.Join(";", frames));
        }
        tsv.Save(path);
    }

    public static void WriteShown(string path)
    {
        var tsv = new Tsv("value_type\tthreshold1\tthreshold2\tkind\tmin\tmax\tavg\tnow\tshown");
        var inputs = new[] { new Input("hwinfo", "num", "", 1, 9, 5, 7, ""), new Input("hwinfo", "num", "", 0, 100, 50, double.NaN, ""),
            Input.None, new Input("plugin", "text", "", 0, 0, 0, 0, "50") };
        foreach (var input in inputs)
            foreach (var (low, high) in new (double, double)[] { (0, 100), (7, 7), (8, 2), (1, 5), (-5, 0) })
                for (var type = 0; type < 4; type++)
                {
                    var reading = input;
                    reading.Publish();
                    var item = new SensorImageDisplayItem { Threshold1 = low, Threshold2 = high, ValueType = (SensorValueType)type };
                    item.SensorType = reading.Source == "plugin" ? SensorType.Plugin : SensorType.HwInfo;
                    (item.HwInfoRemoteIndex, item.Id, item.Instance, item.EntryId, item.PluginSensorId) = (-1, 1, 2, 3, "s");
                    tsv.Row(type, low, high, reading.Kind, reading.Min, reading.Max, reading.Avg, reading.Now, item.ShouldShow());
                }
        tsv.Save(path);
    }
}
