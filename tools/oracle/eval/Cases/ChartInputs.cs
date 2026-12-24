using System;
using System.Collections.Generic;
using System.Linq;

namespace Oracle;

internal record Chart(string Kind, int Width, int Height, int Thickness, int Step, int Min, int Max, bool Auto,
    double? T1, double? T2, int FrameRate, double[] Values);

internal static class ChartInputs
{
    private static readonly double[] Wave = [0, 10, 55.5, 99, 120, -20, 33.3, 33.3, 70, 71, 72, 5, 5, 100, 0.5, 49.5];

    public static IEnumerable<Chart> All()
    {
        foreach (var kind in new[] { "line", "histogram" })
        {
            yield return new(kind, 40, 50, 2, 4, 0, 100, false, null, null, 15, Wave);
            yield return new(kind, 43, 51, 3, 5, 0, 100, false, 50, 90, 15, Wave);
            yield return new(kind, 40, 50, 2, 1, -50, 50, false, null, 60, 15, Wave);
            yield return new(kind, 40, 50, 1, 7, 50, 100, false, null, null, 15, Wave);
            yield return new(kind, 40, 50, 2, 4, 0, 0, false, null, null, 15, Wave);
            yield return new(kind, 40, 50, 2, 4, 0, 100, true, null, null, 15, Wave);
            yield return new(kind, 30, 2, 5, 2, 0, 100, false, 10, null, 15, Wave);
            yield return new(kind, 5, 50, 2, 4, 0, 100, false, null, null, 15, Wave);
            yield return new(kind, 40, 50, 2, 4, 10, 20, true, 30, null, 15, [5, 5, 5, 5, 8, 2, 2, 2, 2, 2]);
        }
        foreach (var auto in new[] { false, true })
        {
            yield return new("bar", 200, 20, 0, 0, 0, 100, auto, 50, 90, 0, Wave);
            yield return new("bar", 20, 200, 0, 0, 0, 100, auto, null, null, 15, Wave);
            yield return new("donut", 100, 100, 10, 0, 0, 100, auto, 1, null, 0, Wave);
            yield return new("donut", 100, 100, 10, 0, 0, 100, auto, null, null, 15, Wave);
        }
        yield return new("bar", 101, 101, 0, 0, -50, 50, false, null, null, 30, Wave);
        yield return new("donut", 100, 100, 10, 0, 5, 5, false, null, null, 15, Wave);
        var random = new Random(7);
        foreach (var kind in new[] { "line", "histogram", "bar", "donut" })
            for (var i = 0; i < 6; i++)
                yield return new(kind, random.Next(10, 120), random.Next(4, 90), random.Next(1, 6), random.Next(1, 8),
                    random.Next(-20, 20), random.Next(21, 200), i % 2 == 0, i % 3 == 0 ? random.Next(0, 80) : null,
                    i % 4 == 0 ? random.Next(50, 150) : null, random.Next(1, 61),
                    Enumerable.Range(0, 24).Select(_ => Math.Round(random.NextDouble() * 220 - 30, 2)).ToArray());
    }
}
