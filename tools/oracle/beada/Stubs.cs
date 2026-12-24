// What the linked sources need from the rest of the application and from the
// packages that only log, lock or cache.
using System;
using System.Linq;
using System.Threading.Tasks;
using InfoPanel.BeadaPanel;
using InfoPanel.ViewModels;
using Serilog;
using SkiaSharp;

namespace Serilog
{
    public interface ILogger
    {
        void Verbose(string message, params object?[] values) { }
        void Debug(string message, params object?[] values) { }
        void Information(string message, params object?[] values) { }
        void Warning(string message, params object?[] values) { }
        void Error(string message, params object?[] values) => Console.Error.WriteLine(message);
        void Error(Exception error, string message, params object?[] values) =>
            Console.Error.WriteLine($"{message}: {error}");
    }

    public class Silent : ILogger { }

    public static class Log
    {
        private static readonly ILogger Logger = new Silent();
        public static ILogger ForContext<T>() => Logger;
        public static ILogger ForContext(Type type) => Logger;
        public static void Information(string message, params object?[] values) { }
        public static void Warning(string message, params object?[] values) { }
        public static void Error(string message, params object?[] values) => Logger.Error(message);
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

namespace Microsoft.Extensions.Caching.Memory
{
    public class MemoryCacheEntryOptions
    {
        public TimeSpan? AbsoluteExpirationRelativeToNow { get; set; }
    }
}

namespace InfoPanel.Utils
{
    // Never remembers: every scenario asks the panel again.
    public class TypedMemoryCache<T>
    {
        public bool TryGetValue(string key, out T? value)
        {
            value = default;
            return false;
        }

        public void Set(string key, T value, Microsoft.Extensions.Caching.Memory.MemoryCacheEntryOptions? options = null) { }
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

    public class Settings
    {
        public int TargetFrameRate = 15;
    }

    public class ConfigModel
    {
        public static ConfigModel Instance { get; } = new();
        public Settings Settings { get; } = new();
        public Profile Profile { get; } = new();
        public Profile? GetProfile(Guid guid) => Profile;
    }

    public static class PanelDrawTask
    {
        // A pure red picture: its RGB565 bytes show the byte order on the wire.
        public static SKBitmap RenderSK(Profile profile, bool preview, SKColorType colorType, SKAlphaType alphaType)
        {
            var bitmap = new SKBitmap(new SKImageInfo(profile.Width, profile.Height, colorType, alphaType));
            bitmap.Erase(SKColors.Red);
            return bitmap;
        }
    }
}

namespace InfoPanel.Models
{
    public class BeadaPanelDevice
    {
        private static readonly ILogger Logger = Log.ForContext<BeadaPanelDevice>();

        public string DeviceId { get; set; } = string.Empty;
        public string DeviceLocation { get; set; } = string.Empty;
        public string Model { get; set; } = string.Empty;
        public string DevicePort => DeviceLocation.Split('.').FirstOrDefault() ?? string.Empty;
        public Guid ProfileGuid { get; set; }
        public LCD_ROTATION Rotation { get; set; }
        public int Brightness { get; set; } = 100;

        public void UpdateRuntimeProperties(bool? isRunning = null, BeadaPanelInfo? panelInfo = null, int? frameRate = null, long? frameTime = null, string? errorMessage = null) { }

        // IsMatching: copied unchanged from InfoPanel/Models/BeadaPanelDevice.cs:59-108.
        public bool IsMatching(string deviceId, string deviceLocation, BeadaPanelInfo panelInfo)
        {
            string matchRule = "None";
            bool matched = false;
            
            // priority 1: match by serial
            if (!string.IsNullOrEmpty(panelInfo.SerialNumber) && DeviceId.EndsWith(panelInfo.SerialNumber)){
                matchRule = "SerialNumber";
                matched = true;
            }
            // priority 2: match by deviceId and location and model;
            else if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation) && Model.Equals(panelInfo.Model))
            {
                matchRule = "DeviceId+Location+Model";
                matched = true;
            }
            // priority 3: match by deviceId and port (location without hub) and model
            else
            {
                string port = deviceLocation.Split('.').FirstOrDefault() ?? string.Empty;
                if (DeviceId.Equals(deviceId) && DevicePort.Equals(port) && Model.Equals(panelInfo.Model))
                {
                    matchRule = "DeviceId+Port+Model";
                    matched = true;
                }
                // priority 4: match by deviceId and port
                else if (DeviceId.Equals(deviceId) && DevicePort.Equals(port))
                {
                    matchRule = "DeviceId+Port";
                    matched = true;
                }
                // priority 5: match by deviceId and location
                else if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation))
                {
                    matchRule = "DeviceId+Location";
                    matched = true;
                }
                // fallback: match by deviceId only
                else if (DeviceId.Equals(deviceId))
                {
                    matchRule = "DeviceId";
                    matched = true;
                }
            }
            
            Logger.Debug("BeadaPanel {PanelName} match result: {Matched}, Rule: {MatchRule}, DeviceId: {DeviceId}, Location: {Location}", 
                panelInfo.ModelInfo.Name, matched, matchRule, DeviceId, deviceLocation);
            
            return matched;
        }
    }
}
