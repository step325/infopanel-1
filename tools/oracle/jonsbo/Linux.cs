// The DS339 of the Linux port (InfoPanel-linux 5356c69): SetMode, PowerOff and
// SendFrame of InfoPanel.Devices.JonsboPanel/JonsboMs9132Device.cs and
// ConvertToUyvy of JonsboPanelDeviceTask.cs, copied as they are. That tree is
// outside this repository, so they cannot be linked.
using System;
using System.Collections.Generic;
using InfoPanel;
using LibUsbDotNet;
using LibUsbDotNet.Main;
using Serilog;
using SkiaSharp;

namespace OracleJonsbo;

public sealed class Linux
{
    private static class Thread
    {
        public static void Sleep(int ms) => Bus.Note($"sleep {ms}");
    }

    private sealed class Device { public int Brightness; }

    private static readonly ILogger Logger = Log.ForContext<Linux>();
    private const int ChunkSize = 65536;
    private const int WriteTimeoutMs = 5000;
    private readonly UsbEndpointWriter _writer = new(4);
    private readonly Device _device = new();
    private int _panelWidth, _panelHeight;

    private void WriteControl(byte[] payload8) => Bus.Note($"set 00{Bus.Hex(payload8, 0, payload8.Length)}");

        public void SetMode(int width, int height, byte vic)
        {
            byte wHi = (byte)(width >> 8), wLo = (byte)(width & 0xFF);
            byte hHi = (byte)(height >> 8), hLo = (byte)(height & 0xFF);

            WriteControl([0xA6, 0x07, 0x01, 0x02, 0, 0, 0, 0]);   // power on
            Thread.Sleep(150);
            WriteControl([0xA6, 0x05, 0x00, 0, 0, 0, 0, 0]);      // video off
            Thread.Sleep(30);
            WriteControl([0xA6, 0x03, 0x03, 0, 0, 0, 0, 0]);
            Thread.Sleep(30);
            WriteControl([0xA6, 0x01, wHi, wLo, hHi, hLo, 0x22, 0x00]); // in: UYVY422 (0x22, per ms912x PIXFMT_UYVY)
            Thread.Sleep(30);
            WriteControl([0xA6, 0x02, vic, 0x00, wHi, wLo, hHi, hLo]);  // out: VIC
            Thread.Sleep(30);
            WriteControl([0xA6, 0x04, 0x01, 0, 0, 0, 0, 0]);
            Thread.Sleep(30);
            WriteControl([0xA6, 0x05, 0x01, 0, 0, 0, 0, 0]);      // video on
            Thread.Sleep(200);

            Logger.Information("JonsboMs9132: Mode set {Width}x{Height} VIC {Vic}", width, height, vic);
        }

        public void PowerOff()
        {
            try { WriteControl([0xA6, 0x07, 0, 0, 0, 0, 0, 0]); }
            catch (Exception ex) { Logger.Debug(ex, "JonsboMs9132: PowerOff failed"); }
        }

        public void SendFrame(byte[] uyvyPixels, int width, int height)
        {
            if (_writer == null) throw new InvalidOperationException("USB not open");

            int payloadLen = width * height * 2;
            if (uyvyPixels.Length < payloadLen)
                throw new ArgumentException($"Pixel buffer too small: {uyvyPixels.Length} < {payloadLen}");

            int total = 8 + payloadLen + 8;
            var buffer = System.Buffers.ArrayPool<byte>.Shared.Rent(total);
            try
            {
                // Header: FF 00, x/16, y BE16, width/16 (rounded down, per OEM capture), height | 0x8000.
                buffer[0] = 0xFF;
                buffer[1] = 0x00;
                buffer[2] = 0x00;                       // x/16
                buffer[3] = 0x00;                       // y hi
                buffer[4] = 0x00;                       // y lo
                buffer[5] = (byte)(width / 16);
                int flaggedHeight = height | 0x8000;
                buffer[6] = (byte)(flaggedHeight >> 8);
                buffer[7] = (byte)(flaggedHeight & 0xFF);

                Buffer.BlockCopy(uyvyPixels, 0, buffer, 8, payloadLen);

                // Trailer: FF C0 00 00 00 00 00 00
                int t = 8 + payloadLen;
                buffer[t] = 0xFF;
                buffer[t + 1] = 0xC0;
                for (int i = 2; i < 8; i++) buffer[t + i] = 0;

                // Write in 64 KB chunks, matching the OEM app's transfer pattern.
                int offset = 0;
                while (offset < total)
                {
                    int len = Math.Min(ChunkSize, total - offset);
                    var ec = _writer.Write(buffer, offset, len, WriteTimeoutMs, out int written);
                    if (ec != ErrorCode.None || written != len)
                        throw new Exception($"USB bulk write failed: {ec} ({written}/{len})");
                    offset += len;
                }
            }
            finally
            {
                System.Buffers.ArrayPool<byte>.Shared.Return(buffer);
            }
        }

        private void ConvertToUyvy(SKBitmap rendered, byte[] uyvyBuffer)
        {
            int scale256 = Math.Clamp(_device.Brightness, 0, 100) * 256 / 100;
                bool dim = scale256 < 256;

                unsafe
                {
                    byte* src = (byte*)rendered.GetPixels().ToPointer();
                    int srcRowBytes = rendered.RowBytes;
                    fixed (byte* dstBase = uyvyBuffer)
                    {
                        byte* dst = dstBase;
                        for (int y = 0; y < _panelHeight; y++)
                        {
                            byte* row = src + y * srcRowBytes;
                            for (int x = 0; x < _panelWidth; x += 2)
                            {
                                int o = x * 4;            // Rgba8888: R,G,B,A
                                int r1 = row[o], g1 = row[o + 1], b1 = row[o + 2];
                                int r2 = row[o + 4], g2 = row[o + 5], b2 = row[o + 6];
                                if (dim)
                                {
                                    r1 = r1 * scale256 >> 8; g1 = g1 * scale256 >> 8; b1 = b1 * scale256 >> 8;
                                    r2 = r2 * scale256 >> 8; g2 = g2 * scale256 >> 8; b2 = b2 * scale256 >> 8;
                                }
                                int y1 = (16 << 16) + 16763 * r1 + 32904 * g1 + 6391 * b1;
                                int y2 = (16 << 16) + 16763 * r2 + 32904 * g2 + 6391 * b2;
                                int u = ((128 << 17) - 9676 * (r1 + r2) - 18996 * (g1 + g2) + 28672 * (b1 + b2)) >> 1;
                                int v = ((128 << 17) + 28672 * (r1 + r2) - 24009 * (g1 + g2) - 4663 * (b1 + b2)) >> 1;
                                *dst++ = (byte)(u >> 16);
                                *dst++ = (byte)(y1 >> 16);
                                *dst++ = (byte)(v >> 16);
                                *dst++ = (byte)(y2 >> 16);
                            }
                        }
                    }
                }
        }

    private void Frame(int width, int height, int brightness)
    {
        (_panelWidth, _panelHeight) = (width, height);
        (PanelDrawTask.Width, PanelDrawTask.Height) = (width, height);
        PanelDrawTask.HalfTurned = false;
        _device.Brightness = brightness;
        using var bitmap = PanelDrawTask.RenderSK(new Profile(), false, SKColorType.Rgba8888, SKAlphaType.Opaque);
        var uyvy = new byte[width * height * 2];
        ConvertToUyvy(bitmap, uyvy);
        Bus.Note($"frame {width}x{height} {brightness}");
        SendFrame(uyvy, width, height);
    }

    public static List<string> Lines()
    {
        Bus.Reset();
        var linux = new Linux();
        Bus.Note("case mode");
        linux.SetMode(376, 960, 171);
        Bus.Note("case off");
        linux.PowerOff();
        Bus.Note("case frames");
        linux.Frame(376, 960, 100);
        linux.Frame(376, 960, 50);
        linux.Frame(320, 960, 100);
        return Bus.Take();
    }
}
