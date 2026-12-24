using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using SkiaSharp;

namespace OracleFrame;

/// <summary>
/// The original GetChangedSectors on two pictures that differ inside given rectangles.
/// Line: name width height sectorW sectorH maxW maxH | x,y,w,h ... | l,t,r,b ...
/// </summary>
internal static class SectorVectors
{
    public static void Write(string path)
    {
        using var output = new StreamWriter(path);
        // Sizes and limits of TuringPanelSerialTask.cs, lines 45-69.
        Case(output, "rev_a_scattered", 480, 320, 20, 20, 40, 40, Blobs(1, 480, 320, 25, 30));
        Case(output, "rev_a_dense", 480, 320, 20, 20, 40, 40, Blobs(2, 480, 320, 12, 90));
        Case(output, "rev_c", 800, 480, 20, 20, 120, 80, Blobs(3, 800, 480, 30, 70));
        Case(output, "rev_e", 480, 1920, 32, 32, 128, 96, Blobs(4, 480, 1920, 40, 100));
        Case(output, "ragged_edge", 50, 30, 20, 20, 40, 40, [(49, 29, 1, 1), (0, 0, 1, 1), (25, 5, 1, 1)]);
        Case(output, "sector_is_max", 50, 30, 20, 20, 20, 20, [(0, 0, 50, 30)]);
        Case(output, "everything", 100, 100, 32, 32, 128, 96, [(0, 0, 100, 100)]);
        Case(output, "nothing", 100, 100, 32, 32, 128, 96, []);
        Case(output, "diagonal", 100, 100, 20, 20, 40, 40, [(1, 1, 1, 1), (21, 21, 1, 1), (41, 41, 1, 1), (61, 21, 1, 1)]);
    }

    private static (int, int, int, int)[] Blobs(int seed, int width, int height, int count, int size)
    {
        var random = new Random(seed);
        return Enumerable.Range(0, count).Select(_ =>
        {
            int x = random.Next(width), y = random.Next(height);
            return (x, y, Math.Min(width - x, 1 + random.Next(size)), Math.Min(height - y, 1 + random.Next(size)));
        }).ToArray();
    }

    private static void Case(TextWriter output, string name, int width, int height, int sectorWidth,
        int sectorHeight, int maxWidth, int maxHeight, (int X, int Y, int W, int H)[] dirty)
    {
        using var first = new SKBitmap(width, height, SKColorType.Bgra8888, SKAlphaType.Premul);
        first.Erase(SKColors.Black);
        using var second = first.Copy();
        foreach (var (x, y, w, h) in dirty)
            for (int row = y; row < y + h; row++)
                for (int column = x; column < x + w; column++)
                    second.SetPixel(column, row, SKColors.White);
        List<SKRectI> rects = SKBitmapComparison.GetChangedSectors(first, second, sectorWidth, sectorHeight, maxWidth, maxHeight);
        // When a sector is already as large as the limit the list comes from a ConcurrentBag.
        if (sectorWidth >= maxWidth && sectorHeight >= maxHeight)
            rects = rects.OrderBy(r => r.Top).ThenBy(r => r.Left).ToList();
        var changes = string.Join(' ', dirty.Select(d => $"{d.X},{d.Y},{d.W},{d.H}"));
        var found = string.Join(' ', rects.Select(r => $"{r.Left},{r.Top},{r.Right},{r.Bottom}"));
        output.WriteLine($"{name} {width} {height} {sectorWidth} {sectorHeight} {maxWidth} {maxHeight}|{changes}|{found}");
    }
}
