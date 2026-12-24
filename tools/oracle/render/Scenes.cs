using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Xml.Linq;
using SkiaSharp;

namespace InfoPanel.Drawing;

/// <summary>Draws the scenes of scenes.tsv, as PanelDraw.Run does for text items.</summary>
internal static partial class Scenes
{
    public static void Render(string folder)
    {
        foreach (var scene in Table.Read(Path.Combine(folder, "scenes.tsv")))
        {
            var (name, width, height) = (scene[0], int.Parse(scene[1]), int.Parse(scene[2]));
            var fontScale = float.Parse(scene[4], CultureInfo.InvariantCulture);
            var scale = float.Parse(scene[5], CultureInfo.InvariantCulture);
            Clock.UtcMilliseconds = long.Parse(scene[6]);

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
    }

    private static void Draw(SkiaGraphics g, XElement element, float scale)
    {
        if (element.Element("Hidden")?.Value == "true") return;
        var type = element.Attribute(XName.Get("type", "http://www.w3.org/2001/XMLSchema-instance"))?.Value;
        if (type == "GroupDisplayItem")
        {
            foreach (var child in element.Element("DisplayItems")!.Elements("DisplayItem")) Draw(g, child, scale);
            return;
        }
        if (type != "TextDisplayItem") throw new NotSupportedException(type);

        var item = Item(element);
        var x = (int)Math.Floor(item.X * scale);
        var y = (int)Math.Floor(item.Y * scale);
        var color = item.Color.StartsWith('#') ? item.Color : "#" + item.Color;
        if (item.Marquee && item.Width > 0) PanelDraw.Marquee(g, item, item.Name, color, x, y, scale);
        else PanelDraw.Normal(g, item, item.Name, color, x, y, scale);
    }

    private static TextDisplayItem Item(XElement element)
    {
        var item = new TextDisplayItem();
        foreach (var field in typeof(TextDisplayItem).GetFields(BindingFlags.Public | BindingFlags.Instance))
        {
            if (element.Element(field.Name) is not { } value) continue;
            field.SetValue(item, field.FieldType == typeof(int) ? int.Parse(value.Value)
                : field.FieldType == typeof(bool) ? bool.Parse(value.Value)
                : (object)value.Value);
        }
        return item;
    }
}

internal static partial class PanelDraw
{
    public static void Marquee(SkiaGraphics g, TextDisplayItem item, string text, string color, int x, int y, float scale) =>
        DrawMarqueeText(g, item, text, color, x, y, scale);

    public static void Normal(SkiaGraphics g, TextDisplayItem item, string text, string color, int x, int y, float scale) =>
        DrawNormalText(g, item, text, color, x, y, scale);
}

internal static class Table
{
    /// <summary>Tab-separated rows; lines starting with # are comments.</summary>
    public static IEnumerable<string[]> Read(string path) =>
        File.ReadAllLines(path).Where(line => line.Length > 0 && !line.StartsWith('#')).Select(line => line.Split('\t'));
}
