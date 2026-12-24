using System;
using System.IO;
using System.Runtime.InteropServices;
using SkiaSharp;

namespace OracleFrame;

/// <summary>Deterministic input pixels and output helpers.</summary>
internal static class Common
{
    private static readonly byte[][] Primaries =
    [
        [0, 0, 0], [255, 255, 255], [255, 0, 0], [0, 255, 0],
        [0, 0, 255], [18, 52, 86], [255, 128, 0], [128, 128, 128],
    ];

    /// <summary>Primaries first, then a fixed linear congruential sequence. Always opaque.</summary>
    public static SKBitmap Pattern(int width, int height, SKColorType type = SKColorType.Rgba8888)
    {
        var bytes = new byte[width * height * 4];
        uint state = 12345;
        for (int i = 0; i < width * height; i++)
        {
            for (int c = 0; c < 3; c++)
            {
                state = unchecked(state * 1103515245 + 12345);
                bytes[i * 4 + c] = i < Primaries.Length ? Primaries[i][c] : (byte)(state >> 16);
            }
            bytes[i * 4 + 3] = 255;
        }
        return FromBytes(width, height, type, SKAlphaType.Opaque, bytes);
    }

    public static SKBitmap FromBytes(int width, int height, SKColorType type, SKAlphaType alpha, byte[] bytes)
    {
        var bitmap = new SKBitmap(width, height, type, alpha);
        Marshal.Copy(bytes, 0, bitmap.GetPixels(), bytes.Length);
        return bitmap;
    }

    public static void Line(this TextWriter writer, string name, byte[] bytes) =>
        writer.WriteLine($"{name} {Convert.ToHexString(bytes)}");
}
