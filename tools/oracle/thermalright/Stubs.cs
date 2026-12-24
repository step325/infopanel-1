// What the linked sources need from the rest of the application and from the
// packages that only log, lock, or are never reached here (GDI+).
using System;
using System.Threading.Tasks;
using InfoPanel.ThermalrightPanel;
using InfoPanel.ViewModels;
using SkiaSharp;

namespace Serilog
{
    public interface ILogger
    {
        void Verbose(string message, params object?[] values) { }
        void Debug(string message, params object?[] values) { }
        void Debug(Exception error, string message, params object?[] values) { }
        void Information(string message, params object?[] values) { }
        void Information(Exception error, string message, params object?[] values) { }
        void Warning(string message, params object?[] values) { }
        void Warning(Exception error, string message, params object?[] values) { }
        void Error(string message, params object?[] values) { }
        void Error(Exception error, string message, params object?[] values) =>
            Console.Error.WriteLine($"{message}: {error}");
    }

    public class Silent : ILogger { }

    public static class Log
    {
        private static readonly ILogger Logger = new Silent();
        public static ILogger ForContext<T>() => Logger;
        public static ILogger ForContext(Type type) => Logger;
    }
}

namespace AsyncKeyedLock
{
    public class AsyncNonKeyedLocker(int count)
    {
        private readonly System.Threading.SemaphoreSlim _semaphore = new(count, count);

        public async ValueTask<IDisposable> LockAsync()
        {
            await _semaphore.WaitAsync();
            return new Release(_semaphore);
        }

        private sealed class Release(System.Threading.SemaphoreSlim semaphore) : IDisposable
        {
            public void Dispose() => semaphore.Release();
        }
    }
}

namespace InfoPanel.ViewModels
{
    // Values copied from InfoPanel/ViewModels/UsbPanelsViewModel.cs
    public enum LCD_ROTATION
    {
        RotateNone = 0,
        Rotate90FlipNone = 1,
        Rotate180FlipNone = 2,
        Rotate270FlipNone = 3
    }
}

namespace InfoPanel
{
    public class Profile { }

    public class ConfigModel
    {
        public static ConfigModel Instance { get; } = new();
        // None: the task sends its cached "black" frame.
        public Profile? Profile { get; set; }
        public Profile? GetProfile(Guid guid) => Profile;
    }

    public static class PanelDrawTask
    {
        public static SKColor Color = new(18, 52, 86);
        public static int Width;
        public static int Height;

        public static SKBitmap RenderSK(Profile profile, bool preview, SKColorType colorType, SKAlphaType alphaType)
        {
            var bitmap = new SKBitmap(new SKImageInfo(Width, Height, colorType, alphaType));
            bitmap.Erase(Color);
            return bitmap;
        }
    }
}

namespace InfoPanel.Models
{
    public class ThermalrightPanelDeviceRuntimeProperties
    {
        public string Name { get; set; } = "";
        public string SerialNumber { get; set; } = "";
        public byte DeviceFlags { get; set; }
        public string DeviceInfo { get; set; } = "";
    }

    // The members of InfoPanel/Models/ThermalrightPanelDevice.cs the task reads.
    public class ThermalrightPanelDevice
    {
        public string DeviceId { get; set; } = string.Empty;
        public string DeviceLocation { get; set; } = string.Empty;
        public ThermalrightPanelModel Model { get; set; }
        public Guid ProfileGuid { get; set; }
        public LCD_ROTATION Rotation { get; set; }
        public int Brightness { get; set; } = 100;
        public int TargetFrameRate { get; set; } = 1;
        public int JpegQuality { get; set; } = 95;
        public ThermalrightDisplayMask DisplayMask { get; set; }
        public bool FlickerFix { get; set; }
        public ThermalrightPanelDeviceRuntimeProperties RuntimeProperties { get; } = new();
        public string Error { get; private set; } = "";

        public ThermalrightPanelModelInfo? ModelInfo =>
            ThermalrightPanelModelDatabase.Models.TryGetValue(Model, out var info) ? info : null;

        public void UpdateRuntimeProperties(bool? isRunning = null, int? frameRate = null, long? frameTime = null, string? errorMessage = null)
        {
            if (!string.IsNullOrEmpty(errorMessage)) Error = errorMessage;
        }
    }
}

// GDI+ is only used by the LY protocol, which no scenario here runs.
namespace System.Drawing
{
    public class Bitmap : IDisposable
    {
        public Bitmap(int width, int height, Imaging.PixelFormat format) { }
        public Imaging.PixelFormat PixelFormat => default;
        public Imaging.BitmapData LockBits(Rectangle r, Imaging.ImageLockMode mode, Imaging.PixelFormat f) => throw new NotSupportedException();
        public void UnlockBits(Imaging.BitmapData data) { }
        public void Save(IO.Stream stream, Imaging.ImageCodecInfo codec, Imaging.EncoderParameters? p) { }
        public void Dispose() { }
    }
}

namespace System.Drawing.Imaging
{
    public enum PixelFormat { Format32bppArgb }
    public enum ImageLockMode { WriteOnly }
    public class BitmapData { public IntPtr Scan0 => default; public int Stride => 0; }
    public class ImageCodecInfo
    {
        public string MimeType => "";
        public static ImageCodecInfo[] GetImageEncoders() => [];
    }
    public class Encoder { public static readonly Encoder Quality = new(); }
    public class EncoderParameter
    {
        public EncoderParameter(Encoder encoder, long value) { }
        public int NumberOfValues => 1;
    }
    public class EncoderParameters : IDisposable
    {
        public EncoderParameters(int count = 1) { }
        public EncoderParameter[] Param { get; } = new EncoderParameter[1];
        public void Dispose() { }
    }
}
