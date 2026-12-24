// What the linked sources need from the rest of the application and from the
// packages that only log or lock.
using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using InfoPanel.TuringPanel;
using InfoPanel.ViewModels;
using SkiaSharp;

namespace Serilog
{
    public interface ILogger
    {
        void Verbose(string message, params object?[] values) { }
        void Debug(string message, params object?[] values) { }
        void Information(string message, params object?[] values) { }
        void Warning(string message, params object?[] values) { }
        void Warning(Exception error, string message) =>
            System.IO.Ports.Wire.Note('E', $"{message}: {error.GetType().Name}");
        void Error(Exception error, string message, params object?[] values) =>
            System.IO.Ports.Wire.Note('E', $"{message}: {error}");
    }

    public class Silent : ILogger { }

    public static class Log
    {
        private static readonly ILogger Logger = new Silent();
        public static ILogger ForContext<T>() => Logger;
        public static void Error(Exception error, string message) => Logger.Error(error, message);
        public static void Warning(Exception error, string message) => Logger.Warning(error, message);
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
    public class Profile { }

    public class Settings
    {
        public int TargetFrameRate = 500;
    }

    public class ConfigModel
    {
        public static ConfigModel Instance { get; } = new();
        public Settings Settings { get; } = new();
        // Called once per turn of the loop: the script decides what it renders.
        public Func<Profile?> Turn = () => null;
        public Profile? GetProfile(Guid guid) => Turn();
    }

    public static class PanelDrawTask
    {
        public static Func<SKBitmap> Picture = () => throw new InvalidOperationException("no picture");
        public static SKBitmap RenderSK(Profile profile, bool preview) => Picture();
    }
}

namespace InfoPanel.Models
{
    public class TuringPanelDevice
    {
        public string DeviceLocation { get; set; } = "COM3";
        public Guid ProfileGuid { get; set; }
        public LCD_ROTATION Rotation { get; set; }
        public int Brightness { get; set; } = 100;
        public TuringPanelModelInfo? ModelInfo { get; set; }
        public void UpdateRuntimeProperties(bool? isRunning = null, int? frameRate = null, long? frameTime = null) { }
    }
}

// TuringPanelModelDatabase.cs has an unused `using Flurl.Util;`.
namespace Flurl.Util
{
    internal static class Unused { }
}
