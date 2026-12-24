// Draws the scenes of scenes.tsv as PanelDraw.Run does for images and gauges, and records
// how the original code composes and times the animations.
#nullable enable
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Xml.Linq;
using InfoPanel.Models;
using SkiaSharp;

namespace InfoPanel.Drawing;

internal static class Program
{
    private const string Profile = "00000000-0000-0000-0000-000000000000";
    private static float Number(string text) => float.Parse(text, CultureInfo.InvariantCulture);

    public static void Main(string[] args)
    {
        var folder = args[0];
        ImageDisplayItem.Assets = Path.Combine(folder, "assets", Profile);
        InfoPanel.Cache.Camera = new ProxyPluginImage(20, 10, Camera());
        Animations(folder);
        SvgSizes(folder);
        foreach (var row in File.ReadAllLines(Path.Combine(folder, "scenes.tsv")).Where(l => !l.StartsWith('#')))
        {
            try { Render(folder, row.Split('\t')); }
            catch (ArgumentNullException) { Console.WriteLine($"{row.Split('\t')[0]}: the original throws, no frame"); }
        }
    }

    /// <summary>The frame of the plugin scenes: premultiplied RGBA.</summary>
    private static byte[] Camera()
    {
        var pixels = new byte[20 * 10 * 4];
        for (var y = 0; y < 10; y++)
            for (var x = 0; x < 20; x++)
            {
                var a = 55 + x * 10;
                var at = (y * 20 + x) * 4;
                pixels[at] = (byte)(x * 12 * a / 255);
                pixels[at + 1] = (byte)(y * 25 * a / 255);
                pixels[at + 2] = (byte)(128 * a / 255);
                pixels[at + 3] = (byte)a;
            }
        return pixels;
    }

    private static void Render(string folder, string[] scene)
    {
        var (name, layout) = (scene[0], scene[1]);
        var (width, height, scale) = (int.Parse(scene[2]), int.Parse(scene[3]), Number(scene[5]));
        InfoPanel.Cache.Images.Clear();
        Clock.Millis = 0;
        var items = XDocument.Load(Path.Combine(folder, layout + ".xml")).Root!.Elements("DisplayItem").Select(Item).ToList();
        foreach (var item in items) Load(item);
        Clock.Millis = long.Parse(scene[6]);

        using var bitmap = new SKBitmap(new SKImageInfo(width, height, SKColorType.Bgra8888, SKAlphaType.Premul));
        using var canvas = new SKCanvas(bitmap);
        canvas.Clear(SKColor.Parse(scene[4]));
        foreach (var item in items) PanelDraw.Draw(new SkiaGraphics(canvas), item, scale);
        Save(bitmap, Path.Combine(folder, name + ".png"));
    }

    private static void Load(DisplayItem item)
    {
        if (item is ImageDisplayItem image) InfoPanel.Cache.GetLocalImage(image);
        if (item is GaugeDisplayItem gauge) gauge.Images.ForEach(i => InfoPanel.Cache.GetLocalImage(i));
    }

    private static DisplayItem Item(XElement element)
    {
        var type = element.Attribute(XName.Get("type", "http://www.w3.org/2001/XMLSchema-instance"))!.Value;
        DisplayItem item = type switch
        {
            "ImageDisplayItem" => new ImageDisplayItem(),
            "HttpImageDisplayItem" => new HttpImageDisplayItem(),
            "GaugeDisplayItem" => new GaugeDisplayItem(),
            _ => throw new NotSupportedException(type),
        };
        Read(item, element);
        if (item is GaugeDisplayItem gauge)
        {
            gauge.Images = element.Element("Images")!.Elements().Select(e => Read(new ImageDisplayItem(), e)).ToList();
            if (gauge.AnimationSpeed > 0) gauge.Stop(1.75);
        }
        return item;
    }

    /// <summary>Sets the fields named as the elements of the file.</summary>
    private static T Read<T>(T item, XElement element) where T : class
    {
        foreach (var field in item.GetType().GetFields(BindingFlags.Public | BindingFlags.Instance))
        {
            if (field.Name == "Images" || element.Element(field.Name) is not { } value) continue;
            field.SetValue(item, Convert.ChangeType(value.Value, field.FieldType, CultureInfo.InvariantCulture));
        }
        return item;
    }

    private static void Save(SKBitmap bitmap, string path)
    {
        using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
        using var file = File.Create(path);
        data.SaveTo(file);
    }

    /// <summary>The CullRect of every SVG, which LockedImage takes for its size.</summary>
    private static void SvgSizes(string folder)
    {
        var sizes = new StringBuilder("# file\tleft\ttop\twidth\theight\n");
        foreach (var path in Directory.GetFiles(ImageDisplayItem.Assets, "*.svg").Order(StringComparer.Ordinal))
        {
            using var svg = new Svg.Skia.SKSvg();
            using var stream = File.OpenRead(path);
            svg.Load(stream);
            var box = svg.Picture?.CullRect ?? SKRect.Empty;
            var values = new[] { box.Left, box.Top, box.Width, box.Height }.Select(v => v.ToString("0.###", CultureInfo.InvariantCulture));
            sizes.Append($"{Path.GetFileName(path)}\t{string.Join('\t', values)}\n");
        }
        File.WriteAllText(Path.Combine(folder, "svg-sizes.tsv"), sizes.ToString());
    }

    /// <summary>The frames side by side, composed in order, and the frame at each time.</summary>
    private static void Animations(string folder)
    {
        var timing = new StringBuilder("# file\tframes\ttotal\tmillis:frame\n");
        foreach (var file in new[] { "keep.gif", "sprite.gif", "dispose.gif", "anim.webp" })
        {
            Clock.Millis = 0;
            var image = new LockedImage(Path.Combine(ImageDisplayItem.Assets, file));
            using var strip = new SKBitmap(new SKImageInfo(image.Width * (int)image.Frames, image.Height, SKColorType.Bgra8888, SKAlphaType.Premul));
            using var canvas = new SKCanvas(strip);
            canvas.Clear(SKColors.Transparent);
            for (var i = 0; i < image.Frames; i++)
            {
                using var frame = image.Composed(i);
                if (frame == null) { Console.WriteLine($"{file}: frame {i} fails in order"); continue; }
                canvas.DrawBitmap(frame, i * image.Width, 0);
            }
            Save(strip, Path.Combine(folder, "composed-" + Path.GetFileNameWithoutExtension(file) + ".png"));
            var times = new[] { 0L, 1, 99, 100, 101, 120, 121, 199, 200, 201, 220, 299, 300, 301, 349, 350, 450, 451, 500, 501, 650, 86_399_999, 86_400_000, 86_400_101 };
            var at = times.Select(t => { Clock.Millis = t; return $"{t}:{new LockedImageClock(image).Frame(t)}"; });
            timing.Append($"{file}\t{image.Frames}\t{image.TotalFrameTime}\t{string.Join(' ', at)}\n");
        }
        File.WriteAllText(Path.Combine(folder, "timing.tsv"), timing.ToString());
    }

    /// <summary>A stopwatch started at 0 for every question: the daily restart is then seen.</summary>
    private readonly struct LockedImageClock(LockedImage image)
    {
        public int Frame(long millis)
        {
            Clock.Millis = millis;
            return image.Current();
        }
    }
}
