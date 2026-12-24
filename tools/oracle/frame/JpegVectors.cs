using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using SkiaSharp;

namespace OracleFrame;

/// <summary>
/// The two quality loops of the drivers around a fake encoder whose output fits
/// only at quality &lt;= fitsAt, and two facts about the Skia JPEG encoder.
/// </summary>
internal static class JpegVectors
{
    private const int MaxBytes = 10;

    public static void Write(string path)
    {
        using var output = new StreamWriter(path);
        foreach (var start in new[] { 100, 95, 92, 80, 70, 55, 50, 45, 31, 30, 20 })
            foreach (var fitsAt in new[] { 100, 75, 60, 52, 49, 30, 29, 5 })
            {
                var tried = new List<int>();
                Jonsbo(start, fitsAt, tried);
                output.WriteLine($"jonsbo {start} {fitsAt} {string.Join(',', tried)}");
                tried.Clear();
                Thermalright(start, fitsAt, tried);
                output.WriteLine($"thermalright {start} {fitsAt} {string.Join(',', tried)}");
            }
        SkiaFacts(output);
    }

    private static byte[] Encode(int quality, int fitsAt, List<int> tried)
    {
        tried.Add(quality);
        return new byte[quality <= fitsAt ? MaxBytes : MaxBytes + 1];
    }

    // InfoPanel/Services/JonsboPanelDeviceTask.cs, GenerateJpegBuffer (same in JlPanelDeviceTask.cs)
    private static byte[] Jonsbo(int quality, int fitsAt, List<int> tried)
    {
        for (int attempt = 0; attempt < 5; attempt++)
        {
            var data = Encode(quality, fitsAt, tried);
            if (data.Length <= MaxBytes || quality <= 30)
                return data;
            quality = Math.Max(30, quality - 15);
        }
        return Encode(30, fitsAt, tried);
    }

    // InfoPanel/Services/ThermalrightPanelDeviceTask.cs, GenerateJpegBuffer
    private static byte[] Thermalright(int quality, int fitsAt, List<int> tried)
    {
        var result = Encode(quality, fitsAt, tried);
        if (MaxBytes > 0 && result.Length > MaxBytes)
        {
            for (quality -= 5; quality >= 50 && result.Length > MaxBytes; quality -= 5)
                result = Encode(quality, fitsAt, tried);
        }
        return result;
    }

    private static void SkiaFacts(TextWriter output)
    {
        using var pattern = Common.Pattern(32, 32);
        foreach (var quality in new[] { 50, 90, 100 })
        {
            using var data = pattern.Encode(SKEncodedImageFormat.Jpeg, quality);
            output.WriteLine($"skia_sampling {quality} {Sampling(data.ToArray())}");
        }
        // Premultiplied straight (200,100,50) at alpha 128, as Turing USB and Lian Li encode it.
        var bytes = new byte[16 * 16 * 4];
        for (int i = 0; i < 256; i++) new byte[] { 25, 50, 100, 128 }.CopyTo(bytes, i * 4);
        using var premul = Common.FromBytes(16, 16, SKColorType.Bgra8888, SKAlphaType.Premul, bytes);
        using var pixmap = premul.PeekPixels();
        using var encoded = pixmap.Encode(SKEncodedImageFormat.Jpeg, 100);
        using var decoded = SKBitmap.Decode(encoded!.ToArray())!;
        var color = decoded.GetPixel(8, 8);
        output.WriteLine($"skia_premul_bgr_25_50_100_a128 {color.Red} {color.Green} {color.Blue}");
        ColorDetail(output);
        GradientSize(output);
    }

    /// <summary>
    /// Size of the Skia JPEG of a panel sized picture: two gradients under a
    /// checkerboard of 32 pixel squares.
    /// </summary>
    private static void GradientSize(TextWriter output)
    {
        const int width = 1920, height = 462;
        var bytes = new byte[width * height * 4];
        for (int y = 0; y < height; y++)
            for (int x = 0; x < width; x++)
                new byte[]
                {
                    (byte)(x * 255 / (width - 1)), (byte)(y * 255 / (height - 1)),
                    (byte)((x / 32 + y / 32) % 2 * 255), 255,
                }.CopyTo(bytes, (y * width + x) * 4);
        using var picture = Common.FromBytes(width, height, SKColorType.Rgba8888, SKAlphaType.Opaque, bytes);
        using var data = picture.Encode(SKEncodedImageFormat.Jpeg, 95);
        output.WriteLine($"skia_gradient_1920x462_q95_bytes {data.Size}");
    }

    /// <summary>
    /// A Skia JPEG of color detail one pixel wide (black and red columns), which
    /// only survives 4:2:0 if the four pixels of a block are averaged.
    /// </summary>
    private static void ColorDetail(TextWriter output)
    {
        var bytes = new byte[64 * 64 * 4];
        for (int i = 0; i < 64 * 64; i++)
        {
            bytes[i * 4] = (byte)(i % 2 == 1 ? 255 : 0);
            bytes[i * 4 + 3] = 255;
        }
        using var columns = Common.FromBytes(64, 64, SKColorType.Rgba8888, SKAlphaType.Opaque, bytes);
        using var data = columns.Encode(SKEncodedImageFormat.Jpeg, 90);
        output.Line("skia_columns_q90", data.ToArray());
    }

    /// <summary>Horizontal and vertical factor of each component in the frame header.</summary>
    private static string Sampling(byte[] jpeg)
    {
        for (int i = 2; i + 9 < jpeg.Length;)
        {
            int length = jpeg[i + 2] << 8 | jpeg[i + 3];
            if (jpeg[i + 1] == 0xC0)
            {
                var factors = new StringBuilder();
                for (int c = 0; c < jpeg[i + 9]; c++) factors.Append($"{jpeg[i + 11 + c * 3]:X2} ");
                return factors.ToString().Trim();
            }
            i += 2 + length;
        }
        throw new InvalidOperationException("no SOF0 marker");
    }
}
