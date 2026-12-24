using System;
using System.Collections.Generic;
using InfoPanel.Models;

namespace Oracle;

/// The sensor cases: chosen ones first, then random ones from a fixed seed.
internal static class SensorInputs
{
    private static readonly string[] Units = ["", "°C", "%", "MHz", "GHz", "Hz", "GB", "MB", "B", "TB", "PB", "gb",
        "kB/s", "KB/s", "MB/s", "mb/s", "b/s", "mbar", "Mbar/min", "V", "v", "mV", "W", " W ", "A", "Pa", "kPa", "RPM", "mB"];

    private static readonly double[] Values = [0, -0.0, 0.0004, -0.3, 0.125, 0.15, 0.5, 2.5, 9.995, 99.96, 999.5,
        999.999, 1000, 1500, 12.34, -42.5, 1234.5, 1234567.891, 1e9, 1e20, 1e-9, double.NaN,
        double.PositiveInfinity, double.NegativeInfinity, 45, 100];

    private static readonly string[] Texts = ["hello", "", " ", "12.5", "12,5", "1,234", "1,234.50", "1234567",
        "-0", "NaN", "(12)", "  42  ", "1e3", "∞", "Infinity", "12-", "¤7", "1 234", "0,125", "00.10"];

    private static Input Num(double now, string unit, string source = "hwinfo") =>
        new(source, "num", unit, now - 1, now + 1, now / 2, now, "");

    private static Input Text(string text) => new("plugin", "text", "", 0, 0, 0, 0, text);

    private static Input Cells(string cells) => new("plugin", "cells", "", 0, 0, 0, 0, cells);

    public static IEnumerable<(Input, Options)> All()
    {
        var plain = new Options();
        yield return (Input.None, plain);
        yield return (Input.None, new Options { ShowName = true, T1 = 1 });
        foreach (var unit in Units) yield return (Num(12.3456, unit), plain);
        foreach (var unit in Units) yield return (Num(1500, unit), new Options { Auto = true });
        foreach (var unit in Units) yield return (Num(0.0042, unit), new Options { Auto = true, Space = true });
        foreach (var value in Values)
        {
            yield return (Num(value, ""), plain);
            yield return (Num(value, "W"), new Options { Auto = true });
            yield return (Num(value, "V"), new Options { Thousands = true, Absolute = false });
        }
        foreach (var precision in new[] { -1, 0, 1, 2, 3, 4 })
            yield return (Num(1234.5678, "MHz"), new Options { OverPrecision = true, Precision = precision, Thousands = true });
        foreach (var text in Texts)
        {
            yield return (Text(text), new Options { Thousands = true, ShowName = true });
            yield return (Text(text), new Options { T1 = 5, Space = true });
        }
        yield return (Num(10, "°C"), new Options { Division = true, Mult = 0, Add = 3, T1 = 13 });
        yield return (Num(10, "°C"), new Options { Division = true, Mult = 4, Add = -5, Absolute = false });
        yield return (Num(10, "%"), new Options { Mult = -3, T2 = 30, T1 = 20 });
        yield return (Num(1500, "MB"), new Options { Auto = true, T1 = 1000, OverUnit = true, UnitText = "kB/s" });
        yield return (Num(5, "%"), new Options { OverUnit = true, UnitText = "", Space = true });
        yield return (Num(5, "%"), new Options { ShowUnit = false, ShowName = true, T1 = -1, T2 = 5 });
        yield return (Cells("t:Disk|n:12.345:%|n:100:%|n:0.04:%|n:-1.25:°C"), plain);
        yield return (Cells("n:1234.56:MB"), new Options { Thousands = true, ShowUnit = false });
        yield return (Cells("n:2.5:"), new Options { T1 = 1 });
        yield return (Cells("t:"), plain);
        yield return (Cells(""), plain);
        for (var i = 0; i < 4; i++)
            yield return (Num(50, "%", "libre"), new Options { ValueType = (SensorValueType)i, T1 = 50 });
        for (var i = 0; i < 4; i++)
            yield return (Num(50, "%", "plugin"), new Options { ValueType = (SensorValueType)i, T1 = 50 });
        foreach (var random in Random(350)) yield return random;
    }

    private static IEnumerable<(Input, Options)> Random(int count)
    {
        var r = new Random(20261224);
        double Value() => r.Next(3) == 0 ? Tsv.Pick(r, Values)
            : Math.Round((r.NextDouble() - 0.2) * Math.Pow(10, r.Next(-4, 10)), r.Next(0, 6));
        for (var i = 0; i < count; i++)
        {
            var source = Tsv.Pick(r, new[] { "hwinfo", "hwinfo", "libre", "plugin" });
            var input = new Input(source, "num", Tsv.Pick(r, Units), Value(), Value(), Value(), Value(), "");
            var options = new Options
            {
                ValueType = (SensorValueType)r.Next(4), Division = r.Next(4) == 0,
                Mult = Tsv.Pick(r, new double[] { 1, 1, 1, 0, 2, 1000, 0.001, -1 }),
                Add = Tsv.Pick(r, new double[] { 0, 0, 0, 1.5, -10 }), Absolute = r.Next(3) > 0,
                Auto = r.Next(2) == 0, OverPrecision = r.Next(3) == 0, Precision = r.Next(0, 5),
                Thousands = r.Next(3) == 0, ShowUnit = r.Next(4) > 0, Space = r.Next(2) == 0,
                ShowName = r.Next(5) == 0, OverUnit = r.Next(5) == 0, UnitText = Tsv.Pick(r, Units),
                T1 = r.Next(2) == 0 ? 0 : Math.Abs(Value()), T2 = r.Next(2) == 0 ? 0 : Math.Abs(Value()),
            };
            yield return (input, options);
        }
    }
}
