// How Skia stores a premultiplied BGRA bitmap in the PNG the web server sends.
using System;
using System.IO;
using SkiaSharp;

namespace OracleWeb;

internal static class Pixels
{
    public static void Write(string directory)
    {
        // Row = alpha, column = one channel value not above it; the other two channels
        // derive from it, so that a swap of red and blue shows.
        using var table = new SKBitmap(256, 256, SKColorType.Bgra8888, SKAlphaType.Premul);
        var bytes = new byte[256 * 256 * 4];
        for (var alpha = 0; alpha < 256; alpha++)
            for (var x = 0; x < 256; x++)
            {
                var at = (alpha * 256 + x) * 4;
                var value = Math.Min(x, alpha);
                bytes[at] = (byte)value;
                bytes[at + 1] = (byte)(value / 2);
                bytes[at + 2] = (byte)(alpha - value);
                bytes[at + 3] = (byte)alpha;
            }
        System.Runtime.InteropServices.Marshal.Copy(bytes, 0, table.GetPixels(), bytes.Length);
        Save(table, Path.Combine(directory, "skia-premultiplied.png"));

        using var opaque = new SKBitmap(4, 2, SKColorType.Bgra8888, SKAlphaType.Opaque);
        opaque.Erase(new SKColor(10, 20, 30));
        Save(opaque, Path.Combine(directory, "skia-opaque.png"));
    }

    private static void Save(SKBitmap bitmap, string path)
    {
        using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
        File.WriteAllBytes(path, data.ToArray());
        var png = data.ToArray();
        // Byte 25 of a PNG is the color type of IHDR: 2 = RGB, 6 = RGBA.
        Console.WriteLine($"{Path.GetFileName(path)}: color type {png[25]}, {png.Length} bytes");
    }
}
