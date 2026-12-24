// Pictures described in one line, so that the Rust tests rebuild the same bytes:
// a gradient that tells every position apart, then plain rectangles of
// premultiplied BGRA.
using System;
using System.Linq;
using System.Runtime.InteropServices;
using SkiaSharp;

namespace OracleTuringSerial;

public record Area(int X, int Y, int W, int H, uint Bgra = 0x0000ffff);

public record Picture(int Width, int Height, params Area[] Areas)
{
    public Picture With(params Area[] more) => new(Width, Height, [.. Areas, .. more]);

    public string Spec() => $"{Width} {Height}" + string.Concat(Areas.Select(a => $" {a.X},{a.Y},{a.W},{a.H},{a.Bgra:x8}"));

    public SKBitmap Draw()
    {
        var pixels = new byte[Width * Height * 4];
        for (var y = 0; y < Height; y++)
            for (var x = 0; x < Width; x++)
            {
                var at = (y * Width + x) * 4;
                pixels[at] = (byte)x;
                pixels[at + 1] = (byte)y;
                pixels[at + 2] = (byte)((x >> 8) | ((y >> 8) << 4));
                pixels[at + 3] = 255;
            }
        foreach (var area in Areas)
            for (var y = area.Y; y < area.Y + area.H; y++)
                for (var x = area.X; x < area.X + area.W; x++)
                    for (var c = 0; c < 4; c++)
                        pixels[(y * Width + x) * 4 + c] = (byte)(area.Bgra >> (24 - 8 * c));
        var bitmap = new SKBitmap(new SKImageInfo(Width, Height, SKColorType.Bgra8888, SKAlphaType.Premul));
        Marshal.Copy(pixels, 0, bitmap.GetPixels(), pixels.Length);
        return bitmap;
    }
}
