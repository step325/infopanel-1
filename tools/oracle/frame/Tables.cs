using System;
using System.IO;
using SkiaSharp;

namespace OracleFrame;

/// <summary>Exhaustive tables: every input value, so no formula is left to a guess.</summary>
internal static class Tables
{
    public static void Write(string dir)
    {
        File.WriteAllBytes(Path.Combine(dir, "unpremultiply.bin"), Unpremultiply());
        File.WriteAllBytes(Path.Combine(dir, "color_matrix.bin"), ColorMatrix());
        File.WriteAllBytes(Path.Combine(dir, "skia_565.bin"), To565());
    }

    /// <summary>SKBitmap.GetPixel for each alpha a and premultiplied value c &lt;= a.</summary>
    private static byte[] Unpremultiply()
    {
        var table = new MemoryStream();
        for (int a = 0; a < 256; a++)
        {
            var bytes = new byte[(a + 1) * 4];
            for (int c = 0; c <= a; c++)
            {
                bytes[c * 4] = bytes[c * 4 + 1] = bytes[c * 4 + 2] = (byte)c;
                bytes[c * 4 + 3] = (byte)a;
            }
            using var row = Common.FromBytes(a + 1, 1, SKColorType.Bgra8888, SKAlphaType.Premul, bytes);
            for (int c = 0; c <= a; c++) table.WriteByte(row.GetPixel(c, 0).Red);
        }
        return table.ToArray();
    }

    /// <summary>ApplyBrightness output for brightness 0..99 and every channel value.</summary>
    private static byte[] ColorMatrix()
    {
        var bytes = new byte[256 * 4];
        for (int v = 0; v < 256; v++)
        {
            bytes[v * 4] = (byte)v;
            bytes[v * 4 + 1] = (byte)(255 - v);
            bytes[v * 4 + 2] = (byte)(v * 7);
            bytes[v * 4 + 3] = 255;
        }
        using var source = Common.FromBytes(256, 1, SKColorType.Rgba8888, SKAlphaType.Opaque, bytes);
        var table = new byte[100 * 256];
        for (int brightness = 0; brightness < 100; brightness++)
        {
            using var result = Original.ApplyBrightness(source, brightness);
            var dimmed = result.Bytes;
            for (int v = 0; v < 256; v++) table[brightness * 256 + v] = dimmed[v * 4];
            for (int v = 0; v < 256; v++)
            {
                bool same = dimmed[v * 4 + 1] == table[brightness * 256 + 255 - v]
                    && dimmed[v * 4 + 2] == table[brightness * 256 + (byte)(v * 7)]
                    && dimmed[v * 4 + 3] == 255;
                if (!same) throw new InvalidOperationException($"channels differ at {brightness}/{v}");
            }
        }
        return table;
    }

    /// <summary>
    /// How Skia itself writes an RGBA picture on an RGB565 surface (BeadaPanel renders
    /// straight into 565): red, green and blue ramps, 768 little endian words.
    /// </summary>
    private static byte[] To565()
    {
        var bytes = new byte[256 * 3 * 4];
        for (int channel = 0; channel < 3; channel++)
            for (int v = 0; v < 256; v++)
            {
                bytes[(channel * 256 + v) * 4 + channel] = (byte)v;
                bytes[(channel * 256 + v) * 4 + 3] = 255;
            }
        using var source = Common.FromBytes(256, 3, SKColorType.Rgba8888, SKAlphaType.Opaque, bytes);
        using var target = new SKBitmap(256, 3, SKColorType.Rgb565, SKAlphaType.Opaque);
        using (var canvas = new SKCanvas(target)) canvas.DrawBitmap(source, 0, 0);
        return target.Bytes;
    }
}
