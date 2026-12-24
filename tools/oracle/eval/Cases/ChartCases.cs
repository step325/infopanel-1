using System;
using System.Collections.Generic;
using System.Linq;
using InfoPanel;
using InfoPanel.Drawing;
using InfoPanel.Models;

namespace Oracle;

/// What `GraphDraw.Run` draws frame after frame; one sample is taken at every frame but
/// the first. HWiNFO numbers; frame and background off.
internal static class ChartCases
{
    private static uint _next;

    public static void Write(string path)
    {
        var tsv = new Tsv("kind\twidth\theight\tthickness\tstep\tmin\tmax\tauto\tthreshold1\tthreshold2\tframe_rate\tvalues\tframes");
        foreach (var chart in ChartInputs.All()) Case(tsv, chart);
        tsv.Save(path);
    }

    private static void Case(Tsv tsv, Chart chart)
    {
        ConfigModel.Instance.Settings.TargetFrameRate = chart.FrameRate;
        var item = Item(chart);
        var entry = ++_next;
        item.Id = entry;
        item.HwInfoRemoteIndex = -1;
        (item.Width, item.Height, item.MinValue, item.MaxValue) = (chart.Width, chart.Height, chart.Min, chart.Max);
        (item.AutoValue, item.Frame, item.Background) = (chart.Auto, false, false);
        (item.Threshold, item.Threshold2) = (chart.T1, chart.T2);
        (item.Color, item.ThresholdColor, item.Threshold2Color) = ("#000000", "#000001", "#000002");
        var frames = new List<string>();
        foreach (var value in chart.Values)
        {
            HWHash.SENSORHASH[(-1, entry, 0, 0)] = new() { ValueNow = value, Unit = "" };
            var graphics = new SkiaGraphics();
            GraphDraw.Run(item, graphics);
            frames.Add(Frame(chart, graphics.Calls));
        }
        HWHash.SENSORHASH.Clear();
        tsv.Row(chart.Kind, chart.Width, chart.Height, chart.Thickness, chart.Step, chart.Min, chart.Max, chart.Auto,
            chart.T1.HasValue ? Tsv.Number(chart.T1.Value) : "", chart.T2.HasValue ? Tsv.Number(chart.T2.Value) : "",
            chart.FrameRate, string.Join(" ", chart.Values.Select(Tsv.Number)), string.Join(";", frames));
    }

    private static ChartDisplayItem Item(Chart chart) => chart.Kind switch
    {
        "bar" => new BarDisplayItem { Gradient = false },
        "donut" => new DonutDisplayItem { Thickness = chart.Thickness },
        _ => new GraphDisplayItem
        {
            Thickness = chart.Thickness, Step = chart.Step, Fill = chart.Kind == "histogram",
            Type = chart.Kind == "histogram" ? GraphDisplayItem.GraphType.HISTOGRAM : GraphDisplayItem.GraphType.LINE,
        },
    };

    private static string Frame(Chart chart, List<Call> calls)
    {
        if (calls.Count == 0) return "-";
        if (chart.Kind == "donut") return calls.Single().Numbers[0].ToString();
        if (chart.Kind == "bar")
        {
            var fill = calls.Single();
            var rect = fill.Round!.Value;
            return $"{fill.Color[^1]}:{Tsv.Number(rect.Width)}:{Tsv.Number(rect.Height)}";
        }
        if (chart.Kind == "histogram")
            return string.Join("|", calls.Where(c => c.Kind == "drawRect")
                .Select(c => $"{c.Color[^1]}:{string.Join(",", c.Numbers)}"));
        var plain = chart.T1 is null && chart.T2 is null;
        return string.Join("|", calls.Where(c => c.Kind == "drawPath").Select(c =>
        {
            // Without thresholds the path starts and ends below the bottom edge.
            var points = plain ? c.Points[1..^1] : c.Points;
            return $"{c.Color[^1]}:{string.Join(" ", points.Select(p => $"{p.X},{p.Y}"))}";
        }));
    }
}
