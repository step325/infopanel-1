// The items of the files: default values and non-default values of every property.
using System.Collections.Generic;
using InfoPanel.Enums;
using InfoPanel.Models;

internal static class Values
{
    private static T Styled<T>(T item) where T : TextDisplayItem
    {
        item.Name = "Named"; item.Hidden = true; item.X = -7; item.Y = 2147483647;
        item.IsLocked = true; item.Rotation = 270;
        item.Font = "Segoe UI"; item.FontSize = 48; item.Bold = true; item.Italic = true;
        item.Underline = true; item.Strikeout = true; item.Color = "#80ff0000";
        item.Uppercase = true; item.GlowRadius = 12; item.FontStyle = "Semibold";
        item.RightAlign = true; item.CenterAlign = true; item.Wrap = false; item.Ellipsis = false;
        item.Width = 320; item.Height = 64; item.Marquee = true; item.MarqueeSpeed = 75;
        item.MarqueeSpacing = 12; item.GlowEnabled = true; item.GlowColor = "#00FF00";
        item.GlowBlendMode = "Screen";
        return item;
    }

    public static List<DisplayItem> Text(bool custom) =>
        new() { custom ? Styled(new TextDisplayItem()) : new TextDisplayItem() };

    public static List<DisplayItem> Clock(bool custom)
    {
        if (!custom) return new() { new ClockDisplayItem() };
        var item = Styled(new ClockDisplayItem());
        item.Format = "HH:mm";
        return new() { item };
    }

    public static List<DisplayItem> Calendar(bool custom)
    {
        if (!custom) return new() { new CalendarDisplayItem() };
        var item = Styled(new CalendarDisplayItem());
        item.Format = "dddd, MMMM d, yyyy";
        return new() { item };
    }

    public static List<DisplayItem> Sensor(bool custom)
    {
        if (!custom) return new() { new SensorDisplayItem() };
        var item = Styled(new SensorDisplayItem());
        item.SensorName = "CPU Package"; item.SensorType = SensorType.Libre;
        item.HwInfoRemoteIndex = 2; item.Id = 4294967295; item.Instance = 1; item.EntryId = 134217728;
        item.LibreSensorId = "/amdcpu/0/temperature/2"; item.PluginSensorId = "/plugin/x";
        item.ValueType = SensorValueType.AVERAGE;
        item.Threshold1 = 60.5; item.Threshold1Color = "#FFFF00"; item.Threshold2 = 1E+20;
        item.Threshold2Color = "#FF0000"; item.ShowName = true; item.Unit = "°C";
        item.OverrideUnit = true; item.ShowUnit = false; item.AutoScale = true;
        item.SeparateUnitWithSpace = true; item.OverridePrecision = true; item.Precision = 3;
        item.ShowThousandsSeparator = true; item.AdditionModifier = -0.1;
        item.AbsoluteAddition = false; item.MultiplicationModifier = 1E-05;
        item.DivisionToggle = true;
        return new() { item };
    }

    public static List<DisplayItem> Table(bool custom)
    {
        if (!custom) return new() { new TableSensorDisplayItem() };
        var item = Styled(new TableSensorDisplayItem());
        item.SensorName = "Processes"; item.SensorType = SensorType.HwInfo;
        item.ValueType = SensorValueType.MAX; item.PluginSensorId = "/system/processes/table";
        item.MaxRows = 5; item.ShowHeader = false; item.TableFormat = "0:120|1:60";
        return new() { item };
    }

    // Characters XmlWriter has to protect or rewrite in a text.
    public static List<DisplayItem> Escaping()
    {
        var texts = new[] {
            "a & b < c > d \" e ' f", "line\nfeed", "crlf\r\nend", "lone\rreturn", "tab\there",
            "  padded  ", "   ", "", "é ° € 中 \U0001F600", "\u007f\u0085\u009f\u2028\uFEFF\uFFFD", "]]>",
        };
        var items = new List<DisplayItem>();
        foreach (var text in texts) items.Add(new TextDisplayItem { Name = text });
        items.Add(new TextDisplayItem { Name = null, FontStyle = null });
        return items;
    }
}
