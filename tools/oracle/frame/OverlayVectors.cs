using System;
using System.IO;
using InfoPanel.ViewModels;
using SkiaSharp;

namespace OracleFrame;

/// <summary>
/// Drawing a premultiplied picture over an opaque one with SKCanvas.DrawBitmap,
/// as the display mask of the Thermalright driver is drawn.
/// </summary>
internal static class OverlayVectors
{
    private const int Side = 16;

    public static void Write(string dir)
    {
        var table = Table();
        File.WriteAllBytes(Path.Combine(dir, "overlay.bin"), table);
        using var output = new StreamWriter(Path.Combine(dir, "overlay.txt"));
        foreach (var top in new[] { SKColorType.Bgra8888, SKColorType.Rgba8888 })
            foreach (var bottom in new[] { SKColorType.Rgba8888, SKColorType.Bgra8888 })
                output.WriteLine($"mismatches {top} over {bottom} {Mismatches(table, top, bottom)}");
        Masks(output);
        Clipped(output);
    }

    /// <summary>Destination value d left by a source of alpha a and color zero, at [a * 256 + d].</summary>
    private static byte[] Table()
    {
        using var top = Square(SKColorType.Bgra8888, SKAlphaType.Premul, (d, a) => (0, 0, 0, a));
        using var bottom = Square(SKColorType.Rgba8888, SKAlphaType.Opaque, (d, a) => (d, d, d, 255));
        Draw(bottom, top);
        var table = new byte[65536];
        for (int i = 0; i < 65536; i++) table[i] = bottom.GetPixel(i % 256, i / 256).Red;
        return table;
    }

    /// <summary>Pixels of all alphas, colors and destinations that are not "source + table".</summary>
    private static int Mismatches(byte[] table, SKColorType topType, SKColorType bottomType)
    {
        int count = 0;
        for (int c = 0; c < 256; c++)
        {
            using var top = Square(topType, SKAlphaType.Premul,
                (d, a) => (Math.Min(c, a), Math.Min(255 - c, a), Math.Min(c / 2, a), a));
            using var bottom = Square(bottomType, SKAlphaType.Opaque, (d, a) => (d, 255 - d, d, 255));
            Draw(bottom, top);
            var pixels = bottom.Pixels;
            for (int i = 0; i < 65536; i++)
            {
                int d = i % 256, a = i / 256;
                var p = pixels[i];
                if (p.Alpha != 255
                    || p.Red != Math.Min(c, a) + table[a * 256 + d]
                    || p.Green != Math.Min(255 - c, a) + table[a * 256 + 255 - d]
                    || p.Blue != Math.Min(c / 2, a) + table[a * 256 + d])
                    count++;
            }
        }
        return count;
    }

    /// <summary>A 256x256 bitmap whose pixel (x, y) is color(x, y) as red, green, blue, alpha.</summary>
    private static SKBitmap Square(SKColorType type, SKAlphaType alpha, Func<int, int, (int R, int G, int B, int A)> color)
    {
        var bytes = new byte[65536 * 4];
        for (int i = 0; i < 65536; i++)
        {
            var (r, g, b, a) = color(i % 256, i / 256);
            if (type == SKColorType.Bgra8888) (r, b) = (b, r);
            bytes[i * 4] = (byte)r;
            bytes[i * 4 + 1] = (byte)g;
            bytes[i * 4 + 2] = (byte)b;
            bytes[i * 4 + 3] = (byte)a;
        }
        return Common.FromBytes(256, 256, type, alpha, bytes);
    }

    private static void Draw(SKBitmap target, SKBitmap overlay)
    {
        using var canvas = new SKCanvas(target);
        canvas.DrawBitmap(overlay, 0, 0);
    }

    /// <summary>A window on the rounded edge of two real masks, drawn on a 1600x720 picture.</summary>
    private static void Masks(TextWriter output)
    {
        foreach (var (mask, name) in new[] { (ThermalrightDisplayMask.RoundedLeft, "left"), (ThermalrightDisplayMask.RoundedAll, "all") })
        {
            using var overlay = Original.LoadMaskBitmap(mask, 0)!;
            var (x, y, partial) = Edge(overlay);
            output.WriteLine($"mask_{name}_info {overlay.ColorType} {overlay.AlphaType} {overlay.Width}x{overlay.Height} partial={partial} window={x},{y}");
            using var picture = Common.Pattern(1600, 720);
            output.Line($"mask_{name}_top", Window(overlay, x, y));
            output.Line($"mask_{name}_before", Window(picture, x, y));
            Original.ApplyDisplayMask(picture, mask, LCD_ROTATION.RotateNone);
            output.Line($"mask_{name}_after", Window(picture, x, y));
        }
    }

    /// <summary>Window around the first partly transparent pixel, and how many there are.</summary>
    private static (int X, int Y, int Partial) Edge(SKBitmap overlay)
    {
        var pixels = overlay.Pixels;
        int first = -1, partial = 0;
        for (int i = 0; i < pixels.Length; i++)
        {
            if (pixels[i].Alpha is 0 or 255) continue;
            if (first < 0) first = i;
            partial++;
        }
        int x = Math.Clamp(first % overlay.Width - Side / 2, 0, overlay.Width - Side);
        int y = Math.Clamp(first / overlay.Width - Side / 2, 0, overlay.Height - Side);
        return (x, y, partial);
    }

    private static byte[] Window(SKBitmap bitmap, int x, int y)
    {
        var all = bitmap.Bytes;
        var window = new byte[Side * Side * 4];
        for (int row = 0; row < Side; row++)
            Array.Copy(all, (y + row) * bitmap.RowBytes + x * 4, window, row * Side * 4, Side * 4);
        return window;
    }

    /// <summary>An overlay wider and shorter than the picture, drawn at the origin.</summary>
    private static void Clipped(TextWriter output)
    {
        var bytes = new byte[6 * 2 * 4];
        for (int i = 0; i < 12; i++)
        {
            int alpha = i * 23;
            byte[] pixel = [(byte)(alpha / 4), (byte)(alpha / 2), (byte)alpha, (byte)alpha];
            pixel.CopyTo(bytes, i * 4);
        }
        using var top = Common.FromBytes(6, 2, SKColorType.Bgra8888, SKAlphaType.Premul, bytes);
        using var bottom = Common.Pattern(4, 4);
        output.Line("clip_top_bgra", top.Bytes);
        output.Line("clip_before_rgba", bottom.Bytes);
        Draw(bottom, top);
        output.Line("clip_after_rgba", bottom.Bytes);
    }
}
