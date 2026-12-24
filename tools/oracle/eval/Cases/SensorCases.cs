using System;
using System.Collections.Generic;
using InfoPanel.Enums;
using InfoPanel.Models;

namespace Oracle;

/// Text and color of `SensorDisplayItem.EvaluateTextAndColor`, each case under three cultures.
internal static class SensorCases
{
    private const string Header = "id\tculture\tsource\tkind\tunit\tmin\tmax\tavg\tnow\ttext\tvalue_type\tdivision\t"
        + "mult\tadd\tabsolute\tauto\tover_precision\tprecision\tthousands\tshow_unit\tspace\tshow_name\t"
        + "over_unit\tunit_text\tthreshold1\tthreshold2\tout_text\tout_color";

    public static void Write(string path)
    {
        var tsv = new Tsv(Header);
        var id = 0;
        foreach (var (input, options) in SensorInputs.All())
        {
            foreach (var culture in new[] { "invariant", "en-US", "it-IT" })
            {
                Tsv.Culture(culture);
                var reading = input;
                reading.Publish();
                var item = options.Item(reading.Source);
                var (text, color) = item.EvaluateTextAndColor();
                tsv.Row(id, culture, reading.Source, reading.Kind, reading.Unit, reading.Min, reading.Max, reading.Avg,
                    reading.Now, reading.Text, (int)options.ValueType, options.Division, options.Mult, options.Add,
                    options.Absolute, options.Auto, options.OverPrecision, options.Precision, options.Thousands,
                    options.ShowUnit, options.Space, options.ShowName, options.OverUnit, options.UnitText,
                    options.T1, options.T2, text, color[^1..]);
            }
            id++;
        }
        tsv.Save(path);
    }
}

internal record struct Options()
{
    public SensorValueType ValueType = SensorValueType.NOW;
    public bool Division, Auto, OverPrecision, Thousands, Space, ShowName, OverUnit;
    public bool Absolute = true, ShowUnit = true;
    public double Mult = 1, Add, T1, T2;
    public int Precision;
    public string UnitText = "";

    public SensorDisplayItem Item(string source) => new()
    {
        Name = "CPU",
        SensorType = source switch { "libre" => SensorType.Libre, "plugin" => SensorType.Plugin, _ => SensorType.HwInfo },
        HwInfoRemoteIndex = -1, Id = 1, Instance = 2, EntryId = 3, LibreSensorId = "s", PluginSensorId = "s",
        ValueType = ValueType, DivisionToggle = Division, MultiplicationModifier = Mult, AdditionModifier = Add,
        AbsoluteAddition = Absolute, AutoScale = Auto, OverridePrecision = OverPrecision, Precision = Precision,
        ShowThousandsSeparator = Thousands, ShowUnit = ShowUnit, SeparateUnitWithSpace = Space, ShowName = ShowName,
        OverrideUnit = OverUnit, Unit = UnitText, Threshold1 = T1, Threshold2 = T2,
        Color = "#000000", Threshold1Color = "#000001", Threshold2Color = "#000002",
    };
}
