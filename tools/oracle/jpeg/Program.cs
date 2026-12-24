// Encodes one picture as the panel tasks of the program do.
#nullable enable
using System;
using System.IO;
using System.Runtime.InteropServices;
using SkiaSharp;

const int Width = 75, Height = 45;
var folder = args[0];

// Premultiplied, opaque above and half transparent below.
var pixels = new byte[Width * Height * 4];
for (var y = 0; y < Height; y++)
    for (var x = 0; x < Width; x++)
    {
        var alpha = y < Height / 2 ? 255 : 128;
        var block = x > 20 && x < 40 && y > 10 && y < 30;
        var red = block ? 255 : x * 3;
        var green = block ? 0 : y * 5;
        var blue = block ? 255 : x * y % 256;
        var at = (y * Width + x) * 4;
        pixels[at] = (byte)(red * alpha / 255);
        pixels[at + 1] = (byte)(green * alpha / 255);
        pixels[at + 2] = (byte)(blue * alpha / 255);
        pixels[at + 3] = (byte)alpha;
    }

foreach (var (type, name) in new[] { (SKColorType.Rgba8888, "rgba"), (SKColorType.Bgra8888, "bgra") })
{
    var info = new SKImageInfo(Width, Height, type, SKAlphaType.Premul);
    using var bitmap = new SKBitmap(info);
    var ordered = (byte[])pixels.Clone();
    if (type == SKColorType.Bgra8888)
        for (var at = 0; at < ordered.Length; at += 4) (ordered[at], ordered[at + 2]) = (ordered[at + 2], ordered[at]);
    Marshal.Copy(ordered, 0, bitmap.GetPixels(), ordered.Length);
    foreach (var quality in new[] { 30, 80, 95 })
    {
        using var image = SKImage.FromBitmap(bitmap);
        using var encoded = image.Encode(SKEncodedImageFormat.Jpeg, quality);
        File.WriteAllBytes(Path.Combine(folder, $"{name}-{quality}.jpg"), encoded.ToArray());
        using var pixmap = bitmap.PeekPixels();
        using var other = pixmap.Encode(SKEncodedImageFormat.Jpeg, quality);
        var same = other.ToArray().AsSpan().SequenceEqual(encoded.ToArray());
        Console.WriteLine($"{name} {quality}: {encoded.Size} bytes, pixmap and image {(same ? "agree" : "DIFFER")}");
    }
}
