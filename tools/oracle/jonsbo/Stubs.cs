// What the linked sources need from the rest of the application and from the
// packages that only log or lock.
using System;
using System.Collections.Generic;
using System.Threading.Tasks;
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
        public Profile? Profile { get; set; }
        public Profile? GetProfile(Guid guid) => Profile;
    }

    public static class PanelDrawTask
    {
        public static int Width;
        public static int Height;
        // Draws the gradient upside down, for a panel turned by 180 degrees.
        public static bool HalfTurned;

        // The gradient the Rust tests build: red x, green y, blue the high bits.
        public static SKBitmap RenderSK(Profile profile, bool preview, SKColorType colorType, SKAlphaType alphaType)
        {
            var bitmap = new SKBitmap(new SKImageInfo(Width, Height, colorType, alphaType));
            var pixels = bitmap.GetPixelSpan();
            unsafe
            {
                fixed (byte* first = pixels)
                    for (var y = 0; y < Height; y++)
                    for (var x = 0; x < Width; x++)
                    {
                        var at = first + y * bitmap.RowBytes + x * 4;
                        var (gx, gy) = HalfTurned ? (Width - 1 - x, Height - 1 - y) : (x, y);
                        at[0] = (byte)gx;
                        at[1] = (byte)gy;
                        at[2] = (byte)((gx >> 8) | ((gy >> 8) << 4));
                        at[3] = 255;
                    }
            }
            return bitmap;
        }
    }
}

namespace InfoPanel.Models
{
    public class RuntimeProperties { public string Name { get; set; } = ""; }

    // The members of InfoPanel/Models/*PanelDevice.cs the tasks read.
    public abstract class PanelDevice
    {
        public string DeviceId { get; set; } = string.Empty;
        public string DeviceLocation { get; set; } = "COM5";
        public Guid ProfileGuid { get; set; }
        public LCD_ROTATION Rotation { get; set; }
        public int Brightness { get; set; } = 100;
        public int TargetFrameRate { get; set; } = 30;
        public int JpegQuality { get; set; } = 80;
        public RuntimeProperties RuntimeProperties { get; } = new();
        public string Error { get; private set; } = "";

        public void UpdateRuntimeProperties(bool? isRunning = null, int? frameRate = null, long? frameTime = null, string? errorMessage = null)
        {
            if (!string.IsNullOrEmpty(errorMessage)) Error = errorMessage;
        }
    }

    public class JonsboPanelDevice : PanelDevice
    {
        public InfoPanel.JonsboPanel.JonsboPanelModel Model { get; set; }
        public InfoPanel.JonsboPanel.JonsboPanelModelInfo? ModelInfo =>
            InfoPanel.JonsboPanel.JonsboPanelModelDatabase.Models.GetValueOrDefault(Model);
    }

    public class JlPanelDevice : PanelDevice
    {
        public InfoPanel.JlPanel.JlPanelModel Model { get; set; }
        public InfoPanel.JlPanel.JlPanelModelInfo? ModelInfo =>
            InfoPanel.JlPanel.JlPanelModelDatabase.Models.GetValueOrDefault(Model);
    }

    public class VmaxPanelDevice : PanelDevice
    {
        public bool ScreenSwitch { get; set; } = true;
        public InfoPanel.VmaxPanel.VmaxPanelModelInfo? ModelInfo =>
            InfoPanel.VmaxPanel.VmaxPanelModelDatabase.Models.GetValueOrDefault(InfoPanel.VmaxPanel.VmaxPanelModel.Vmax46Inch);
    }
}

// Imported by the tasks, used only through InfoPanel.PanelDrawTask below.
namespace InfoPanel.Drawing
{
    internal static class Unused { }
}
