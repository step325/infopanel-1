using System.IO;
using InfoPanel.Extensions;
using InfoPanel.ViewModels;

namespace OracleFrame;

/// <summary>The original EnsureBitmapSize with a target that needs no scaling.</summary>
internal static class RotationVectors
{
    public static void Write(string path)
    {
        using var output = new StreamWriter(path);
        foreach (var (width, height) in new[] { (5, 3), (8, 6), (7, 7), (4, 9) })
        {
            using var source = Common.Pattern(width, height);
            output.Line($"input_{width}x{height}", source.Bytes);
            foreach (var degrees in new[] { 0, 90, 180, 270 })
            {
                var swapped = degrees is 90 or 270;
                var result = SKBitmapExtensions.EnsureBitmapSize(source,
                    swapped ? height : width, swapped ? width : height, (LCD_ROTATION)(degrees / 90));
                output.Line($"rotated_{width}x{height}_{degrees}", result.Bytes);
            }
        }
    }
}
