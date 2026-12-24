// The writer and reader settings of SharedModel.SaveDisplayItems and LoadDisplayItems.
using System.Collections.Generic;
using System.IO;
using System.Text;
using System.Xml;
using System.Xml.Serialization;
using InfoPanel.Models;

internal static class Files
{
    private static readonly XmlSerializer Serializer = new(typeof(List<DisplayItem>), new[] {
        typeof(GroupDisplayItem), typeof(BarDisplayItem), typeof(GraphDisplayItem),
        typeof(DonutDisplayItem), typeof(TableSensorDisplayItem), typeof(SensorDisplayItem),
        typeof(ClockDisplayItem), typeof(CalendarDisplayItem), typeof(TextDisplayItem),
        typeof(SensorImageDisplayItem), typeof(ImageDisplayItem), typeof(HttpImageDisplayItem),
        typeof(GaugeDisplayItem), typeof(ShapeDisplayItem), typeof(GuideDisplayItem) });

    // NewLineChars is Environment.NewLine by default: "\r\n" is what Windows writes.
    public static XmlWriterSettings Settings(string newline) =>
        new() { Encoding = Encoding.UTF8, Indent = true, NewLineChars = newline };

    public static void Write(string path, List<DisplayItem> items, string newline = "\r\n")
    {
        using var writer = XmlWriter.Create(path, Settings(newline));
        Serializer.Serialize(writer, items);
    }

    public static List<DisplayItem> Read(string path)
    {
        using var reader = XmlReader.Create(path);
        return (List<DisplayItem>)Serializer.Deserialize(reader);
    }
}
