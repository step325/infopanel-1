// Fits the picture of each case of cases.tsv to its panel with the original
// EnsureBitmapSize, and saves what the panel would get as <case>.png.
#nullable enable
using System;
using System.IO;
using System.Linq;
using InfoPanel.Extensions;
using InfoPanel.ViewModels;
using SkiaSharp;

namespace InfoPanel.ViewModels
{
    /// <summary>As in UsbPanelsViewModel.cs, without the descriptions.</summary>
    public enum LCD_ROTATION { RotateNone = 0, Rotate90FlipNone = 1, Rotate180FlipNone = 2, Rotate270FlipNone = 3 }
}

internal static class Program
{
    public static void Main(string[] args)
    {
        var folder = args[0];
        foreach (var row in File.ReadAllLines(Path.Combine(folder, "cases.tsv")).Where(l => !l.StartsWith('#')))
        {
            var cell = row.Split('\t');
            var rotation = (LCD_ROTATION)(int.Parse(cell[5]) / 90);
            var alpha = cell[6] == "opaque" ? SKAlphaType.Opaque : SKAlphaType.Premul;
            using var source = Source(int.Parse(cell[1]), int.Parse(cell[2]), alpha);
            var fitted = SKBitmapExtensions.EnsureBitmapSize(source, int.Parse(cell[3]), int.Parse(cell[4]), rotation);
            using var data = fitted.Encode(SKEncodedImageFormat.Png, 100);
            using var file = File.Create(Path.Combine(folder, cell[0] + ".png"));
            data.SaveTo(file);
            Console.WriteLine($"{cell[0]}: {fitted.Width}x{fitted.Height} {fitted.AlphaType}");
        }
    }

    /// <summary>A bitmap as RenderSK makes one, holding the picture of the tests: a
    /// gradient, half of its squares translucent, with a white rim.</summary>
    private static SKBitmap Source(int width, int height, SKAlphaType alpha)
    {
        var pixels = new byte[width * height * 4];
        for (var y = 0; y < height; y++)
            for (var x = 0; x < width; x++)
            {
                var rim = x == 0 || y == 0 || x == width - 1 || y == height - 1;
                var a = rim || (x / 8 + y / 8) % 2 == 0 ? 255 : 60 + x * 2 % 190;
                var color = rim ? new[] { 255, 255, 255 } : new[] { x * 3 % 256, y * 5 % 256, (x + y) * 7 % 256 };
                var at = (y * width + x) * 4;
                for (var channel = 0; channel < 3; channel++) pixels[at + channel] = (byte)(color[channel] * a / 255);
                pixels[at + 3] = (byte)a;
            }
        using var image = SKImage.FromPixelCopy(new SKImageInfo(width, height, SKColorType.Bgra8888, SKAlphaType.Premul), pixels);
        var bitmap = new SKBitmap(width, height, SKColorType.Bgra8888, alpha);
        using var canvas = new SKCanvas(bitmap);
        canvas.Clear(SKColors.Transparent);
        canvas.DrawImage(image, 0, 0);
        return bitmap;
    }
}
