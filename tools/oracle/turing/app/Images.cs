// The pictures of the original tasks, encoded by the same Skia.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using InfoPanel.LianLiPanel;
using InfoPanel.Services;
using SkiaSharp;

namespace OracleTuring;

public static class Images
{
    private static byte[] Solid(int width, int height, SKColor color, SKEncodedImageFormat format, int quality)
    {
        var method = typeof(LianLiPanelDeviceTask).GetMethod("EncodeSolidFrame", BindingFlags.NonPublic | BindingFlags.Static)!;
        return (byte[])method.Invoke(null, [width, height, color, format, quality])!;
    }

    // colour width height quality length
    public static List<string> JpegLengths() =>
    [
        $"red 480 1920 90 {Solid(480, 1920, SKColors.Red, SKEncodedImageFormat.Jpeg, 90).Length}",
        $"black 480 1920 95 {Solid(480, 1920, SKColors.Black, SKEncodedImageFormat.Jpeg, 95).Length}",
    ];

    // The transparent PNG that clears the overlay layer, one for each Lian Li size.
    public static void WriteClearLayers(string directory)
    {
        foreach (var model in LianLiPanelModelDatabase.Models.Values)
        {
            var png = Solid(model.Width, model.Height, SKColors.Transparent, SKEncodedImageFormat.Png, 100);
            File.WriteAllBytes(Path.Combine(directory, $"clear-{model.Width}x{model.Height}.png"), png);
            Console.WriteLine($"clear {model.Width}x{model.Height}: {png.Length} bytes");
        }
    }
}
