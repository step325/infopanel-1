// Draws the scenes of scenes.tsv as PanelDraw.Run does for charts and tables, with the
// histories of sensors.tsv and the tables of tables.tsv.
#nullable enable
using System;
using System.Collections.Generic;
using System.Data;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Xml.Linq;
using InfoPanel.Models;
using SkiaSharp;

namespace InfoPanel.Drawing;

internal static class Program
{
    private static readonly Dictionary<string, (double? Now, double[] Samples)> Sensors = new();
    private static readonly Dictionary<string, DataTable> Tables = new();

    private static IEnumerable<string[]> Rows(string path) =>
        File.ReadAllLines(path).Where(line => line.Length > 0 && !line.StartsWith('#')).Select(line => line.Split('\t'));

    private static double Number(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    public static void Main(string[] args)
    {
        var folder = args[0];
        foreach (var row in Rows(Path.Combine(folder, "sensors.tsv")))
        {
            var samples = row[2] == "-" ? [] : row[2].Split(',').Select(Number).ToArray();
            Sensors[row[0]] = (row[1] == "-" ? null : Number(row[1]), samples);
        }
        foreach (var row in Rows(Path.Combine(folder, "tables.tsv"))) AddRow(row[0], row[1].Split('|'));
        Fill();
        foreach (var scene in Rows(Path.Combine(folder, "scenes.tsv"))) Render(folder, scene);
        Control.Render(folder);
    }

    private static void AddRow(string id, string[] cells)
    {
        if (!Tables.TryGetValue(id, out var table))
        {
            table = new DataTable();
            foreach (var name in cells) table.Columns.Add(name, typeof(object));
            Tables[id] = table;
            return;
        }
        table.Rows.Add(cells.Select(cell => (object)new Text(cell)).ToArray());
    }

    /// <summary>Puts the samples into the private queues of GraphDraw.</summary>
    private static void Fill()
    {
        var queue = typeof(GraphDraw).GetMethod("GetGraphPluginDataQueue", BindingFlags.NonPublic | BindingFlags.Static)!;
        foreach (var (id, sensor) in Sensors)
        {
            var samples = (Queue<double>)queue.Invoke(null, [id])!;
            foreach (var sample in sensor.Samples) samples.Enqueue(sample);
        }
    }

    private static void Render(string folder, string[] scene)
    {
        var (name, width, height) = (scene[0], int.Parse(scene[1]), int.Parse(scene[2]));
        var fontScale = float.Parse(scene[4], CultureInfo.InvariantCulture);
        var scale = float.Parse(scene[5], CultureInfo.InvariantCulture);

        using var bitmap = new SKBitmap(new SKImageInfo(width, height, SKColorType.Bgra8888, SKAlphaType.Premul));
        using var canvas = new SKCanvas(bitmap);
        var graphics = new SkiaGraphics(canvas, fontScale);
        if (SKColor.TryParse(scene[3], out var background)) canvas.Clear(background);

        var root = XDocument.Load(Path.Combine(folder, name + ".xml")).Root!;
        foreach (var element in root.Elements("DisplayItem")) Draw(graphics, element, scale);

        using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
        using var file = File.Create(Path.Combine(folder, name + ".png"));
        data.SaveTo(file);
        Console.WriteLine($"scene {name}: {width}x{height}");
    }

    private static void Draw(SkiaGraphics g, XElement element, float scale)
    {
        var type = element.Attribute(XName.Get("type", "http://www.w3.org/2001/XMLSchema-instance"))?.Value;
        if (type == "TableSensorDisplayItem")
        {
            var table = Read(new TableSensorDisplayItem(), element);
            var x = (int)Math.Floor(table.X * scale);
            var y = (int)Math.Floor(table.Y * scale);
            var color = table.Color.StartsWith('#') ? table.Color : "#" + table.Color;
            var id = element.Element("PluginSensorId")!.Value;
            PanelDraw.Table(g, table, x, y, scale, color, Tables[id]);
            return;
        }
        ChartDisplayItem chart = type switch
        {
            "GraphDisplayItem" => new GraphDisplayItem(),
            "BarDisplayItem" => new BarDisplayItem(),
            "DonutDisplayItem" => new DonutDisplayItem(),
            _ => throw new NotSupportedException(type),
        };
        Read(chart, element);
        chart.SensorType = Enums.SensorType.Plugin;
        chart.Now = Sensors.TryGetValue(chart.PluginSensorId, out var sensor) ? sensor.Now : null;
        // Preview: values are shown at once, without animation.
        PanelDraw.Chart(g, chart, scale, preview: true);
    }

    /// <summary>Sets the fields named as the elements of the file.</summary>
    private static T Read<T>(T item, XElement element) where T : class
    {
        foreach (var field in item.GetType().GetFields(BindingFlags.Public | BindingFlags.Instance))
        {
            if (element.Element(field.Name) is not { } value) continue;
            var type = Nullable.GetUnderlyingType(field.FieldType) ?? field.FieldType;
            if (type == typeof(Guid) || field.Name == "SensorType") continue;
            field.SetValue(item, type.IsEnum ? Enum.Parse(type, value.Value)
                : Convert.ChangeType(value.Value, type, CultureInfo.InvariantCulture));
        }
        return item;
    }
}

internal static partial class PanelDraw
{
    public static void Table(SkiaGraphics g, TableSensorDisplayItem item, int x, int y, float scale, string color, DataTable table) =>
        DrawTableSensorDisplay(g, item, x, y, scale, color, table);
}
