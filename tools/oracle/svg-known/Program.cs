#nullable enable
using System;
using System.IO;
using System.Text;
using InfoPanel.Extensions;
using SkiaSharp;

var folder = args[0];
Directory.CreateDirectory(folder);
var padding = "<!-- " + new string(' ', 512) + "-->";
foreach (var (name, root, body) in Cases.All())
{
    var whole = root.StartsWith("<?xml", StringComparison.Ordinal);
    var head = whole ? root : "";
    var attributes = whole ? "width=\"40\" height=\"30\" viewBox=\"0 0 40 30\"" : root;
    var text = $"{head}<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" {attributes}>{padding}{body}</svg>\n";
    var file = Path.Combine(folder, name + ".svg");
    File.WriteAllText(file, text, new UTF8Encoding(false));

    using var bitmap = new SKBitmap(new SKImageInfo(100, 80, SKColorType.Bgra8888, SKAlphaType.Premul));
    using var canvas = new SKCanvas(bitmap);
    canvas.Clear(new SKColor(0x10, 0x14, 0x18));
    using var svg = new Svg.Skia.SKSvg();
    try
    {
        using var stream = File.OpenRead(file);
        svg.Load(stream);
    }
    catch (Exception error)
    {
        Console.WriteLine($"{name}: not loaded ({error.GetType().Name})");
    }
    // LockedImage takes the whole part of both sides of the CullRect for its size.
    var (width, height) = ((int)(svg.Picture?.CullRect.Width ?? 0), (int)(svg.Picture?.CullRect.Height ?? 0));
    if (svg.Picture is { } picture && width > 0 && height > 0)
        canvas.DrawPicture(picture, 30, 20, width, height, 0);
    else
        Console.WriteLine($"{name}: nothing drawn");
    canvas.Flush();
    using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
    using var png = File.Create(Path.Combine(folder, name + ".png"));
    data.SaveTo(png);
}
