using System;
using SkiaSharp;

namespace OracleFrame;

internal static partial class Original
{
    // InfoPanel/Services/VmaxPanelDeviceTask.cs, ToBgr888
    public static void ToBgr888(SKBitmap bitmap, byte[] output, int brightness)
    {
        var pixels = bitmap.GetPixelSpan();
        var srcStride = bitmap.RowBytes;
        var scale = Math.Clamp(brightness, 0, 99);
        int offset = 0;

        unsafe
        {
            fixed (byte* srcBase = pixels)
            fixed (byte* dstBase = output)
            {
                for (int y = 0; y < bitmap.Height; y++)
                {
                    byte* srcRow = srcBase + y * srcStride;
                    for (int x = 0; x < bitmap.Width; x++)
                    {
                        int si = x * 4;
                        dstBase[offset++] = (byte)(srcRow[si + 2] * scale / 100);
                        dstBase[offset++] = (byte)(srcRow[si + 1] * scale / 100);
                        dstBase[offset++] = (byte)(srcRow[si + 0] * scale / 100);
                    }
                }
            }
        }
    }

    // Linux port, InfoPanel.Devices.VmaxPanel/VmaxPanelDeviceTask.cs, ToUyvy
    // (same arithmetic as JonsboPanelDeviceTask.ConvertToUyvy).
    public static void ToUyvy(SKBitmap bitmap, byte[] output, int brightness)
    {
        var pixels = bitmap.GetPixelSpan();
        var srcStride = bitmap.RowBytes;
        int scale256 = Math.Clamp(brightness, 0, 100) * 256 / 100;
        bool dim = scale256 < 256;
        int offset = 0;

        unsafe
        {
            fixed (byte* srcBase = pixels)
            fixed (byte* dstBase = output)
            {
                for (int y = 0; y < bitmap.Height; y++)
                {
                    byte* srcRow = srcBase + y * srcStride;
                    for (int x = 0; x < bitmap.Width; x += 2)
                    {
                        int si = x * 4;              // Rgba8888: R,G,B,A
                        int r1 = srcRow[si], g1 = srcRow[si + 1], b1 = srcRow[si + 2];
                        int r2 = srcRow[si + 4], g2 = srcRow[si + 5], b2 = srcRow[si + 6];
                        if (dim)
                        {
                            r1 = r1 * scale256 >> 8; g1 = g1 * scale256 >> 8; b1 = b1 * scale256 >> 8;
                            r2 = r2 * scale256 >> 8; g2 = g2 * scale256 >> 8; b2 = b2 * scale256 >> 8;
                        }
                        int y1 = (16 << 16) + 16763 * r1 + 32904 * g1 + 6391 * b1;
                        int y2 = (16 << 16) + 16763 * r2 + 32904 * g2 + 6391 * b2;
                        int u = ((128 << 17) - 9676 * (r1 + r2) - 18996 * (g1 + g2) + 28672 * (b1 + b2)) >> 1;
                        int v = ((128 << 17) + 28672 * (r1 + r2) - 24009 * (g1 + g2) - 4663 * (b1 + b2)) >> 1;
                        dstBase[offset++] = (byte)(u >> 16);
                        dstBase[offset++] = (byte)(y1 >> 16);
                        dstBase[offset++] = (byte)(v >> 16);
                        dstBase[offset++] = (byte)(y2 >> 16);
                    }
                }
            }
        }
    }
}
