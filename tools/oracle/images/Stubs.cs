// What the copied code takes from the rest of the program, with the defaults of the models.
#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using InfoPanel.Utils;
using SkiaSharp;
using Svg.Skia;

/// <summary>The time the animations follow, set by each scene.</summary>
public static class Clock { public static long Millis; }

public static class Log
{
    public static void Error(string message, params object?[] args) => Console.WriteLine($"error: {message} [{string.Join(", ", args)}]");
    public static void Error(Exception e, string message, params object?[] args) => Console.WriteLine($"error: {message} {e.Message}");
    public static void Debug(string message, params object?[] args) { }
}

namespace InfoPanel
{
    /// <summary>Loads at once: a scene is drawn when everything it needs is there.</summary>
    public static class Cache
    {
        public static readonly Dictionary<string, Models.LockedImage> Images = new();
        public static Models.ProxyPluginImage? Camera;

        public static Models.LockedImage? GetLocalImage(Models.ImageDisplayItem item, bool initialiseIfMissing = true)
        {
            if (item is Models.HttpImageDisplayItem http)
                return http.PluginSensorId == "camera" ? Get("plugin-image://camera", () => new(Camera!)) : null;
            var path = item.CalculatedPath;
            return string.IsNullOrEmpty(path) ? null : Get(path, () => new(path));
        }

        private static Models.LockedImage Get(string key, Func<Models.LockedImage> load)
        {
            if (!Images.TryGetValue(key, out var image)) Images[key] = image = load();
            return image;
        }
    }
}

namespace InfoPanel.Models
{
    public sealed class Stopwatch
    {
        private long started;
        public void Start() => started = Clock.Millis;
        public void Restart() => Start();
        public long ElapsedMilliseconds => Clock.Millis - started;
    }

    public sealed class ProxyPluginImage(int width, int height, byte[] pixels)
    {
        public int Width => width;
        public int Height => height;
        public SKImage GetCurrentFrame() =>
            SKImage.FromPixelCopy(new SKImageInfo(width, height, SKColorType.Rgba8888, SKAlphaType.Premul), pixels);
    }

    public sealed class Player
    {
        public object? TakeSnapshotToBitmapSource(uint width, uint height) => null;
    }

    public enum Status { Stopped }

    public sealed class SKImageFrameSlot : IDisposable
    {
        private SKImage? image;
        public SKImage? Image { get => image; set => image = value; }
        public int Width => image?.Width ?? 0;
        public int Height => image?.Height ?? 0;
        public void Invalidate() => image = null;
        public void Dispose() => image = null;
    }

    public partial class LockedImage
    {
        public enum ImageType { SK, SVG, FFMPEG, PLUGIN }

        public readonly string ImagePath;
        public ImageType Type;
        private SKSvg? SKSvg;
        private readonly Player? _backgroundVideoPlayer;
        public long Frames;
        public long TotalFrameTime;
        private SKCodec? _codec;
        private Stream? _stream;
        private SKBitmap? _compositeBitmap;
        private long[]? _cumulativeFrameTimes;
        private int _lastRenderedFrame = -1;
        private readonly ProxyPluginImage? _pluginImage;
        private readonly object Lock = new();
        private const int AccessLockTimeoutMs = 50;
        private bool IsDisposed = false;
        private readonly Stopwatch Stopwatch = new();
        private readonly TypedMemoryCache<SKImageFrameSlot[]> SKImageMemoryCache = new();
        public bool Loaded { get; private set; }
        public int Width { get; private set; }
        public int Height { get; private set; }

        public TimeSpan? CurrentTime => null;
        public TimeSpan? Duration => null;
        public double? FrameRate => null;
        public Status? VideoPlayerStatus => null;
        public float Volume => 0;

        public LockedImage(string imagePath)
        {
            ImagePath = imagePath;
            try
            {
                if (!File.Exists(imagePath)) throw new ArgumentException("no file");
                _stream = new MemoryStream(File.ReadAllBytes(imagePath));
                Decode(imagePath);
                Loaded = true;
            }
            catch (Exception e)
            {
                Log.Error(e, "load " + Path.GetFileName(imagePath));
            }
        }

        public LockedImage(ProxyPluginImage pluginImage)
        {
            ImagePath = "plugin";
            _pluginImage = pluginImage;
            Type = ImageType.PLUGIN;
            Width = pluginImage.Width;
            Height = pluginImage.Height;
            Frames = 1;
            Loaded = true;
        }

        private SKImageFrameSlot[] GetD2DBitmapFrameCache(string cacheHint) => throw new NotSupportedException();
        private static SKImage ConvertBitmapSourceToSKImage(object source) => throw new NotSupportedException();

        /// <summary>Frame `index` as GetSKBitmapFromSK composes it when the frames are asked in order.</summary>
        public SKBitmap? Composed(int index) => GetSKBitmapFromSK(index);
        public int Current() => GetCurrentFrameCount();
    }

    public class DisplayItem
    {
        public int X, Y, Rotation;
        public virtual SKSize EvaluateSize() => new(0, 0);
    }

    public partial class ImageDisplayItem : DisplayItem
    {
        public static string Assets = "";
        public string? FilePath;
        public int Width, Height, Scale = 100;
        public bool Layer, Cache = true, ShowPanel;
        public string LayerColor = "#77FFFFFF";
        public string? CalculatedPath => FilePath == null ? null : Path.Combine(Assets, FilePath);
    }

    public partial class SensorImageDisplayItem : ImageDisplayItem { public bool ShouldShow() => true; }

    public partial class HttpImageDisplayItem : ImageDisplayItem { public string PluginSensorId = ""; }

    public struct SensorReading { public double ValueNow; }

    public partial class GaugeDisplayItem : DisplayItem
    {
        public int Width, Height, Scale = 100;
        public bool FlipX;
        public double AnimationSpeed;
        public List<ImageDisplayItem> Images = new();
        private List<ImageDisplayItem> _images => Images;
        private int _scale => Scale;
        private double _minValue => 0;
        private double _maxValue => 100;
        private double _animationSpeed => AnimationSpeed;
        private double currentImageIndex;
        private DateTime _lastGaugeUpdate = DateTime.MinValue;

        public SensorReading? GetValue() => new SensorReading { ValueNow = 100 };

        /// <summary>Places the needle: at this speed it does not move during a scene.</summary>
        public void Stop(double index)
        {
            currentImageIndex = index;
            AnimationSpeed = 1e-9;
            _lastGaugeUpdate = DateTime.UtcNow;
        }
    }
}

namespace InfoPanel.Drawing
{
    internal partial class SkiaGraphics(SKCanvas canvas)
    {
        public SKCanvas Canvas { get; } = canvas;
        public GRContext? GRContext => null;
    }

    internal static partial class PanelDraw
    {
        private static SKBitmap CreateVideoOverlay(int width, double progress, TimeSpan current, TimeSpan duration,
            double frameRate, float volume, Models.Status status) => new(width, 40);
    }
}
