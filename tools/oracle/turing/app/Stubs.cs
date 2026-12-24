// What the linked sources need from the rest of the application and from the
// packages that only log or lock.
using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using InfoPanel.LianLiPanel;
using InfoPanel.TuringPanel;
using InfoPanel.ViewModels;
using SkiaSharp;

namespace Serilog
{
    public interface ILogger
    {
        void Verbose(string message, params object?[] values) { }
        void Debug(string message, params object?[] values) { }
        void Debug(Exception error, string message) { }
        void Information(string message, params object?[] values) { }
        void Warning(string message, params object?[] values) { }
        void Warning(Exception error, string message) => Console.Error.WriteLine($"{message}: {error.Message}");
        void Warning(Exception error, string message, params object?[] values) =>
            Console.Error.WriteLine($"{message}: {error.Message}");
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
        private readonly SemaphoreSlim _semaphore = new(count, count);

        public async ValueTask<IDisposable> LockAsync()
        {
            await _semaphore.WaitAsync();
            return new Release(_semaphore);
        }

        private sealed class Release(SemaphoreSlim semaphore) : IDisposable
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
    public class Profile
    {
        public int Width;
        public int Height;
    }

    public class ConfigModel
    {
        public static ConfigModel Instance { get; } = new();
        public Profile Profile { get; } = new();
        // One permit, one rendered frame: the sessions stay deterministic.
        public SemaphoreSlim Frames { get; } = new(0);
        public Profile? GetProfile(Guid guid) => Frames.Wait(0) ? Profile : null;
    }

    public static class PanelDrawTask
    {
        // A pure red picture, as the default of RenderSK: Bgra8888 premultiplied.
        public static SKBitmap RenderSK(Profile profile, bool preview)
        {
            var bitmap = new SKBitmap(new SKImageInfo(profile.Width, profile.Height, SKColorType.Bgra8888, SKAlphaType.Premul));
            bitmap.Erase(SKColors.Red);
            return bitmap;
        }
    }
}

namespace InfoPanel.Models
{
    public abstract class UsbPanel
    {
        public static List<string> Errors { get; } = new();
        public string DeviceId { get; set; } = string.Empty;
        public string Id { get; } = "id";
        public Guid ProfileGuid { get; set; }
        public LCD_ROTATION Rotation { get; set; }
        public int Brightness { get; set; } = 100;
        public int TargetFrameRate { get; set; } = 30;
        public int JpegQuality { get; set; } = 90;

        // Copied from LianLiPanelDevice.IsMatching, the same as that of TuringPanelDevice.
        public bool IsMatching(string deviceId) =>
            !string.IsNullOrEmpty(deviceId) && DeviceId.Equals(deviceId, StringComparison.OrdinalIgnoreCase);

        public void UpdateRuntimeProperties(bool? isRunning = null, int? frameRate = null, long? frameTime = null, string? errorMessage = null)
        {
            if (!string.IsNullOrEmpty(errorMessage)) Errors.Add(errorMessage);
        }
    }

    public class TuringPanelDevice : UsbPanel
    {
        public TuringPanelModelInfo? ModelInfo { get; set; }
    }

    public class LianLiPanelDevice : UsbPanel
    {
        public LianLiPanelModelInfo? ModelInfo { get; set; }
    }
}

// TuringPanelModelDatabase.cs has an unused `using Flurl.Util;`.
namespace Flurl.Util
{
    internal static class Unused { }
}
