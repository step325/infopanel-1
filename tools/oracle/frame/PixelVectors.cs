using System.IO;
using SkiaSharp;

namespace OracleFrame;

/// <summary>One 8x8 opaque RGBA picture through every conversion of the drivers.</summary>
internal static class PixelVectors
{
    public static void Write(string path)
    {
        using var output = new StreamWriter(path);
        using var source = Common.Pattern(8, 8);
        output.Line("input_rgba", source.Bytes);
        output.Line("rgb565_be", Original.ConvertRgba8888ToRgb565(source, true));
        output.Line("rgb565_le", Original.ConvertRgba8888ToRgb565(source, false));
        foreach (var brightness in new[] { 100, 99, 75, 50, 33, 1, 0 })
        {
            output.Line($"ds339_bgr_{brightness}", Original.Ds339Bgr(source, brightness));
            var vmax = new byte[8 * 8 * 3];
            Original.ToBgr888(source, vmax, brightness);
            output.Line($"vmax_bgr_{brightness}", vmax);
            var uyvy = new byte[8 * 8 * 2];
            Original.ToUyvy(source, uyvy, brightness);
            output.Line($"uyvy_{brightness}", uyvy);
            using var dimmed = Original.ApplyBrightness(source, brightness);
            output.Line($"matrix_rgba_{brightness}", dimmed.Bytes);
        }
    }
}
