using System;
using SkiaSharp;

namespace OracleFrame;

/// <summary>
/// Conversion functions copied from the drivers. Only change: the device field
/// _device.Brightness became the parameter "brightness".
/// </summary>
internal static partial class Original
{
    // InfoPanel/Services/ThermalrightPanelDeviceTask.cs, ApplyBrightness
    public static SKBitmap ApplyBrightness(SKBitmap source, int brightness)
    {
        float scale = Math.Clamp(brightness, 0, 100) / 100f;

        var result = new SKBitmap(source.Width, source.Height, source.ColorType, source.AlphaType);
        using var canvas = new SKCanvas(result);
        using var paint = new SKPaint();
        paint.ColorFilter = SKColorFilter.CreateColorMatrix(
        [
            scale, 0,     0,     0, 0,
            0,     scale, 0,     0, 0,
            0,     0,     scale, 0, 0,
            0,     0,     0,     1, 0
        ]);
        canvas.DrawBitmap(source, 0, 0, paint);
        return result;
    }

    // InfoPanel/Services/ThermalrightPanelDeviceTask.cs, ConvertRgba8888ToRgb565
    public static byte[] ConvertRgba8888ToRgb565(SKBitmap bitmap, bool bigEndian)
    {
        int width = bitmap.Width;
        int height = bitmap.Height;
        int srcRowBytes = bitmap.RowBytes;
        byte[] dst = new byte[width * height * 2];

        unsafe
        {
            byte* srcBase = (byte*)bitmap.GetPixels().ToPointer();
            fixed (byte* dstBase = dst)
            {
                for (int y = 0; y < height; y++)
                {
                    byte* srcRow = srcBase + y * srcRowBytes;
                    byte* dstRow = dstBase + y * width * 2;
                    for (int x = 0; x < width; x++)
                    {
                        byte r = srcRow[x * 4];      // Rgba8888: R, G, B, A
                        byte g = srcRow[x * 4 + 1];
                        byte b = srcRow[x * 4 + 2];

                        // Truncate to 5/6/5 — exact match to TRCC FormCZTV.ImageTo565
                        byte hi = (byte)((r & 0xF8) | (g >> 5));        // RRRRR_GGG
                        byte lo = (byte)(((g & 0x1C) << 3) | (b >> 3)); // GGG_BBBBB

                        if (bigEndian)
                        {
                            dstRow[x * 2]     = hi;
                            dstRow[x * 2 + 1] = lo;
                        }
                        else
                        {
                            dstRow[x * 2]     = lo;
                            dstRow[x * 2 + 1] = hi;
                        }
                    }
                }
            }
        }
        return dst;
    }

    // InfoPanel/Services/JonsboPanelDeviceTask.cs, GenerateBgrFrame (conversion loop, DS339)
    public static byte[] Ds339Bgr(SKBitmap rendered, int brightness)
    {
        int _panelWidth = rendered.Width, _panelHeight = rendered.Height;
        var bgrBuffer = new byte[_panelWidth * _panelHeight * 3];
        float scale = Math.Clamp(brightness, 0, 100) / 100f;
        bool dim = scale < 1f;

        unsafe
        {
            byte* src = (byte*)rendered.GetPixels().ToPointer();
            int srcRowBytes = rendered.RowBytes;
            fixed (byte* dstBase = bgrBuffer)
            {
                byte* dst = dstBase;
                for (int y = 0; y < _panelHeight; y++)
                {
                    byte* row = src + y * srcRowBytes;
                    for (int x = 0; x < _panelWidth; x++)
                    {
                        byte r = row[x * 4];      // Rgba8888: R,G,B,A
                        byte g = row[x * 4 + 1];
                        byte b = row[x * 4 + 2];
                        if (dim)
                        {
                            r = (byte)(r * scale);
                            g = (byte)(g * scale);
                            b = (byte)(b * scale);
                        }
                        // Wire format is BGR888 (DRM_FORMAT_RGB888 memory order)
                        *dst++ = b;
                        *dst++ = g;
                        *dst++ = r;
                    }
                }
            }
        }
        return bgrBuffer;
    }
}
