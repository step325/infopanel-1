// Draws the scenes of scenes.tsv with the original PanelDraw.Run: profiles with every kind
// of item, with the selection marks of the editor where the scene says so and the FPS band
// where the last column gives its figures. bounds.tsv gets what EvaluateBounds says of every
// item of each scene, once it has been drawn.
#nullable enable
using System;
using System.Collections;
using System.Collections.Generic;
using System.Data;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Xml.Linq;
using SkiaSharp;

namespace InfoPanel.Drawing;

internal static class Program
{
    private static readonly Dictionary<string, (double? Now, double[] Samples, string? Text)> Sensors = new();
    private static readonly Dictionary<string, DataTable> Tables = new();
    private static readonly Dictionary<string, string> Texts = new();

    private static IEnumerable<string[]> Rows(string path) =>
        File.ReadAllLines(path).Where(line => line.Length > 0 && !line.StartsWith('#')).Select(line => line.Split('\t'));

    private static double Number(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    public static void Main(string[] args)
    {
        var folder = Path.GetFullPath(args[0]);
        var assets = Path.Combine(folder, "..", "images", "assets", "00000000-0000-0000-0000-000000000000");
        ImageDisplayItem.Assets = assets;
        foreach (var row in Rows(Path.Combine(folder, "web.tsv"))) Cache.Web[row[0]] = Path.Combine(assets, row[2]);
        foreach (var row in Rows(Path.Combine(folder, "sensors.tsv")))
        {
            var samples = row[2] == "-" ? [] : row[2].Split(',').Select(Number).ToArray();
            Sensors[row[0]] = (row[1] == "-" ? null : Number(row[1]), samples, null);
        }
        foreach (var row in Rows(Path.Combine(folder, "tables.tsv"))) AddRow(row[0], row[1].Split('|'));
        foreach (var row in Rows(Path.Combine(folder, "texts.tsv"))) Texts[row[0]] = row[1];
        Fill();
        var bounds = new List<string> { "# scene, item, left, top, right, bottom, rotation: EvaluateBounds, written by tools/oracle/profile" };
        foreach (var scene in Rows(Path.Combine(folder, "scenes.tsv"))) Render(folder, scene, bounds);
        File.WriteAllText(Path.Combine(folder, "bounds.tsv"), string.Join("\n", bounds) + "\n");
    }

    private static string Bounds(string scene, DisplayItem item)
    {
        var rect = item.EvaluateBounds();
        var sides = new[] { rect.Left, rect.Top, rect.Right, rect.Bottom }.Select(side => side.ToString(CultureInfo.InvariantCulture));
        return $"{scene}\t{item.Name}\t{string.Join("\t", sides)}\t{item.Rotation}";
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

    // name, items, width, height, background, font scale, millis, selected, hover, grid, scale, fps
    private static void Render(string folder, string[] scene, List<string> bounds)
    {
        Clock.Millis = 0;
        Cache.Images.Clear();
        var profile = new Profile
        {
            Width = int.Parse(scene[2]),
            Height = int.Parse(scene[3]),
            BackgroundColor = scene[4],
            FontScale = float.Parse(scene[5], CultureInfo.InvariantCulture),
        };
        var root = XDocument.Load(Path.Combine(folder, scene[1] + ".xml")).Root!;
        var items = root.Elements("DisplayItem").Select(e => Item(e, profile)).ToList();
        var all = All(items).ToList();
        foreach (var image in all.OfType<ImageDisplayItem>()) Cache.GetLocalImage(image);
        foreach (var gauge in all.OfType<GaugeDisplayItem>()) gauge.Images.ForEach(i => Cache.GetLocalImage(i));

        var selected = scene[7] == "-" ? [] : scene[7].Split(',');
        foreach (var item in all) item.Selected = selected.Contains(item.Name);
        SharedModel.Instance.Items = items;
        SharedModel.Instance.SelectedProfile = profile;
        SharedModel.Instance.DragHoverGroup = all.FirstOrDefault(i => i.Name == scene[8] && i is GroupDisplayItem);
        ConfigModel.Instance.Settings.ShowGridLines = scene[9] != "-";
        if (scene[9] != "-") ConfigModel.Instance.Settings.GridLinesSpacing = (float)Number(scene[9]);
        Clock.Millis = long.Parse(scene[6]);
        Clock.UtcMilliseconds = Clock.Millis;
        var scale = (float)Number(scene[10]);
        FpsCounter? counter = null;
        if (scene.Length > 11)
        {
            var figures = scene[11].Split(',');
            counter = new FpsCounter { FramesPerSecond = int.Parse(figures[0]), FrameTime = long.Parse(figures[1]) };
            profile.ShowFps = true;
        }

        using var bitmap = new SKBitmap(new SKImageInfo(profile.Width, profile.Height, SKColorType.Bgra8888, SKAlphaType.Premul));
        using (var graphics = SkiaGraphics.FromCanvas(new SKCanvas(bitmap), profile.FontScale))
            PanelDraw.Run(profile, graphics, scale: scale, fpsCounter: counter);
        bounds.AddRange(all.Select(item => Bounds(scene[0], item)));
        using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
        using var file = File.Create(Path.Combine(folder, scene[0] + ".png"));
        data.SaveTo(file);
        Console.WriteLine($"scene {scene[0]}: {profile.Width}x{profile.Height}, {all.Count} items");
    }

    private static IEnumerable<DisplayItem> All(IEnumerable<DisplayItem> items) =>
        items.SelectMany(item => item is GroupDisplayItem group ? All(group.DisplayItems).Prepend(item) : [item]);

    private static DisplayItem Item(XElement element, Profile profile)
    {
        var type = element.Attribute(XName.Get("type", "http://www.w3.org/2001/XMLSchema-instance"))?.Value
            ?? element.Name.LocalName;
        var found = typeof(DisplayItem).Assembly.GetType("InfoPanel." + type) ?? throw new NotSupportedException(type);
        var item = (DisplayItem)Activator.CreateInstance(found)!;
        Read(item, element);
        item.Profile = profile;
        if (item is GroupDisplayItem group)
            group.DisplayItems = element.Element("DisplayItems")!.Elements("DisplayItem").Select(e => Item(e, profile)).ToList();
        if (item is GaugeDisplayItem gauge)
        {
            gauge.Images = element.Element("Images")!.Elements().Select(e => (ImageDisplayItem)Item(e, profile)).ToList();
            gauge.Now = Sensor(gauge.PluginSensorId);
        }
        if (item is ChartDisplayItem chart)
        {
            chart.SensorType = Enums.SensorType.Plugin;
            chart.Now = Sensor(chart.PluginSensorId);
        }
        if (item is TableSensorDisplayItem table) table.Table = Tables.GetValueOrDefault(table.PluginSensorId);
        if (item is TextDisplayItem text) text.Text = Texts.GetValueOrDefault(text.Name);
        return item;
    }

    private static double? Sensor(string id) => Sensors.TryGetValue(id, out var sensor) ? sensor.Now : null;

    /// <summary>Sets the fields named as the elements of the file.</summary>
    private static void Read(object item, XElement element)
    {
        foreach (var field in item.GetType().GetFields(BindingFlags.Public | BindingFlags.Instance))
        {
            if (element.Element(field.Name) is not { } value) continue;
            var type = Nullable.GetUnderlyingType(field.FieldType) ?? field.FieldType;
            if (type == typeof(Guid) || field.Name == "SensorType" || typeof(IList).IsAssignableFrom(type)) continue;
            field.SetValue(item, type.IsEnum ? Enum.Parse(type, value.Value)
                : Convert.ChangeType(value.Value, type, CultureInfo.InvariantCulture));
        }
    }
}
