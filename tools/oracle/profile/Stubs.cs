// What the copied code takes from the rest of the program, with the defaults of the models.
// The models are in the parent namespace, where the text code of the render oracle and the
// original drawing code both find them.
#nullable enable
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Data;
using System.IO;
using InfoPanel.Models;
using InfoPanel.Utils;
using SkiaSharp;
using Svg.Skia;
using Topten.RichTextKit;

/// <summary>Global namespace, as in the program. Nothing is published.</summary>
public class HWHash
{
    public struct HWINFO_HASH { public double ValueNow; }
    public static ConcurrentDictionary<(int, uint, uint, uint), HWINFO_HASH> SENSORHASH = new();
}

public static class Log
{
    public static void Error(string message, params object?[] args) => Console.WriteLine($"error: {message} [{string.Join(", ", args)}]");
    public static void Error(Exception e, string message, params object?[] args) => Console.WriteLine($"error: {message} {e.Message}");
    public static void Debug(string message, params object?[] args) { }
}

namespace InfoPanel.Enums { public enum SensorType { HwInfo, Libre, Plugin } }

namespace InfoPanel.Plugins
{
    public interface IPluginData { }
    public interface IPluginSensor : IPluginData { float Value { get; } }
}

namespace LibreHardwareMonitor.Hardware { public interface ISensor { float? Value { get; } } }

namespace InfoPanel.Monitors
{
    public static class LibreMonitor
    {
        public static readonly ConcurrentDictionary<string, LibreHardwareMonitor.Hardware.ISensor> SENSORHASH = new();
    }

    public static class PluginMonitor
    {
        public struct PluginReading { public object Data; }
        public static readonly ConcurrentDictionary<string, PluginReading> SENSORHASH = new();
    }
}

namespace InfoPanel
{
    /// <summary>The time everything follows, set by each scene.</summary>
    public static class Clock
    {
        public static long Millis;
        /// <summary>What the scrolling text reads.</summary>
        public static long UtcMilliseconds;
    }

    public sealed class Stopwatch
    {
        private long started;
        public static Stopwatch StartNew() => new() { started = Clock.Millis };
        public void Start() => started = Clock.Millis;
        public void Restart() => Start();
        public long ElapsedMilliseconds => Clock.Millis - started;
        public TimeSpan Elapsed => TimeSpan.FromMilliseconds(ElapsedMilliseconds);
    }

    public sealed class Settings
    {
        // Never due: the history of a scene is the one the oracle puts in the queues.
        public int TargetGraphUpdateRate = int.MaxValue;
        public int TargetFrameRate = 15;
        public bool ShowGridLines;
        public float GridLinesSpacing = 20;
        public string GridLinesColor = "#1A808080";
        public string SelectedItemColor = "#FF00FF00";
    }

    public sealed class ConfigModel
    {
        public static readonly ConfigModel Instance = new();
        public readonly Settings Settings = new();
    }

    public sealed class Profile
    {
        public Guid Guid = Guid.NewGuid();
        public string Name = "Profile";
        public int Width, Height;
        public string BackgroundColor = "#FFFFFFFF";
        public float FontScale = 1.33f;
        public bool ShowFps;
    }

    /// <summary>The figures are those of the scene, not measured.</summary>
    public sealed class FpsCounter
    {
        public int FramesPerSecond;
        public long FrameTime;
        public void Update(long milliseconds) { }
    }

    public partial class SharedModel
    {
        public static readonly SharedModel Instance = new();
        public List<DisplayItem> Items = new();
        public Profile? SelectedProfile;
        public object? DragHoverGroup;
        public List<DisplayItem> GetProfileDisplayItemsCopy(Profile profile) => Items;
    }

    /// <summary>Loads at once: a scene is drawn when everything it needs is there.</summary>
    public static class Cache
    {
        public static readonly Dictionary<string, LockedImage> Images = new();
        /// <summary>The file behind each web address of the scenes.</summary>
        public static readonly Dictionary<string, string> Web = new();

        public static LockedImage? GetLocalImage(ImageDisplayItem item, bool initialiseIfMissing = true)
        {
            var path = item is HttpImageDisplayItem http ? Web.GetValueOrDefault(http.PluginSensorId) : item.CalculatedPath;
            if (string.IsNullOrEmpty(path)) return null;
            if (!Images.TryGetValue(path, out var image)) Images[path] = image = new LockedImage(path);
            return image;
        }
    }

    public struct SensorReading
    {
        public double ValueNow;
        public DataTable? ValueTable;
    }

    public class DisplayItem
    {
        public Guid Guid = Guid.NewGuid();
        public string Name = "DisplayItem";
        public bool Hidden, Selected;
        public int X = 100, Y = 100, Rotation;
        public Profile Profile = new();
        public virtual SKSize EvaluateSize() => new(0, 0);
        public virtual SKRect EvaluateBounds() => SKRect.Empty;
    }

    public partial class TextDisplayItem : DisplayItem
    {
        public string Font = "Arial";
        public string FontStyle = "";
        public int FontSize = 20;
        public bool Bold, Italic, Underline, Strikeout, RightAlign, CenterAlign, Marquee, GlowEnabled;
        public bool Wrap = true;
        public bool Ellipsis = true;
        public int Width, Height;
        public int MarqueeSpeed = 50;
        public int MarqueeSpacing = 40;
        public int GlowRadius = 8;
        public string GlowColor = "#000000";
        public string GlowBlendMode = "SrcOver";
        public string Color = "#000000";
        /// <summary>What a clock, a calendar or a sensor writes, given by the scene.</summary>
        public string? Text;

        public virtual string EvaluateText() => Text ?? Name;
        public (string, string) EvaluateTextAndColor() => (EvaluateText(), Color.StartsWith('#') ? Color : "#" + Color);
    }

    public class SensorDisplayItem : TextDisplayItem { public string PluginSensorId = ""; }
    public class ClockDisplayItem : TextDisplayItem { }
    public class CalendarDisplayItem : TextDisplayItem { }

    public partial class TableSensorDisplayItem : TextDisplayItem
    {
        public int MaxRows = 10;
        public bool ShowHeader = true;
        public string TableFormat = "0:10|1:10|2:10|3:10|4:10|5:10";
        public string PluginSensorId = "";
        public DataTable? Table;
        public SensorReading? GetValue() => Table == null ? null : new SensorReading { ValueTable = Table };
        public override string EvaluateText() => "Invalid sensor";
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

    public class SensorImageDisplayItem : ImageDisplayItem { public bool ShouldShow() => true; }

    public partial class HttpImageDisplayItem : ImageDisplayItem { public string PluginSensorId = ""; }

    public partial class GaugeDisplayItem : DisplayItem
    {
        public int Width, Height, Scale = 100;
        public bool FlipX;
        public double MinValue, MaxValue = 100, AnimationSpeed;
        public string PluginSensorId = "";
        public double? Now;
        public List<ImageDisplayItem> Images = new();
        private List<ImageDisplayItem> _images => Images;
        private int _scale => Scale;
        private double _minValue => MinValue;
        private double _maxValue => MaxValue;
        private double _animationSpeed => AnimationSpeed;
        private double currentImageIndex;
        private DateTime _lastGaugeUpdate = DateTime.MinValue;
        public SensorReading? GetValue() => Now is double now ? new SensorReading { ValueNow = now } : null;
    }

    public partial class ChartDisplayItem : DisplayItem
    {
        public Enums.SensorType SensorType;
        public string PluginSensorId = "", LibreSensorId = "";
        public int HwInfoRemoteIndex;
        public uint Id, Instance, EntryId;
        public int MinValue = 0, MaxValue = 100, Width = 400, Height = 50;
        public bool AutoValue, FlipX;
        public bool Frame = true, Background = true;
        public string FrameColor = "#000000", BackgroundColor = "#FFFFFF", Color = "#808080";
        public double? Threshold, Threshold2;
        public string ThresholdColor = "#DD8800", Threshold2Color = "#FF0000";
        public double? Now;
        public SensorReading? GetValue() => Now is double now ? new SensorReading { ValueNow = now } : null;
    }

    public class GraphDisplayItem : ChartDisplayItem
    {
        public enum GraphType { LINE, HISTOGRAM }
        public GraphType Type;
        public int Thickness = 2, Step = 4;
        public bool Fill = true;
        public string FillColor = "#3C888DFF";
    }

    public class BarDisplayItem : ChartDisplayItem
    {
        public int CornerRadius;
        public bool Gradient = true;
        public string GradientColor = "#3B3B3B";
    }

    public class DonutDisplayItem : ChartDisplayItem
    {
        public int Thickness = 10, Span = 360;
        public DonutDisplayItem() { Rotation = 90; }
    }

    public partial class ShapeDisplayItem : DisplayItem
    {
        public enum ShapeType { Rectangle, Capsule, Trapezoid, Parallelogram, Ellipse, Triangle, Pentagon, Hexagon, Octagon, Star, Plus, Arrow }
        public ShapeType Type;
        public int Width = 100, Height = 100, CornerRadius = 25, FrameThickness = 5;
        public bool ShowFrame = true, ShowFill = true, ShowGradient = true;
        public string FrameColor = "#FFFF0000", FillColor = "#FFFF0000";
        public string GradientColor = "#FF00FF00", GradientColor2 = "#FF0000FF";
        public Drawing.GradientType GradientType;
        public int GradientAngle;
        public int GradientAnimationSpeed = 300;
        private readonly Stopwatch _animationTimer = Stopwatch.StartNew();
    }

    public partial class GuideDisplayItem : DisplayItem
    {
        public int Length = 200;
        public string Color = "#FF00FFFF";
    }

    public partial class GroupDisplayItem : DisplayItem
    {
        public List<DisplayItem> DisplayItems = new();
        public List<DisplayItem> DisplayItemsCopy => DisplayItems;
    }
}

namespace InfoPanel.Models
{
    public sealed class ProxyPluginImage
    {
        public int Width => 0;
        public int Height => 0;
        public SKImage? GetCurrentFrame() => null;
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

        private SKImageFrameSlot[] GetD2DBitmapFrameCache(string cacheHint) => throw new NotSupportedException();
        private static SKImage ConvertBitmapSourceToSKImage(object source) => throw new NotSupportedException();
    }
}

namespace InfoPanel.Drawing
{
    internal partial class SkiaGraphics(SKCanvas? canvas, float fontScale) : IDisposable
    {
        public readonly SKCanvas Canvas = canvas!;
        public readonly float FontScale = fontScale;
        public TextBlock? LastBlock;
        public float LastX;
        public GRContext? GRContext => null;
        public bool OpenGL => false;
        private static readonly Quiet Logger = new();
        public static SkiaGraphics FromCanvas(SKCanvas canvas, float fontScale) => new(canvas, fontScale);
        public void Dispose() => Canvas?.Dispose();
    }

    internal sealed class Quiet
    {
        public void Debug(string message, params object[] values) { }
        public void Information(string message, params object[] values) { }
        public void Warning(string message, params object[] values) => Console.WriteLine($"warning: {message}");
    }

    internal static partial class PanelDraw
    {
        private static readonly Stopwatch _selectionStopwatch = new();
        private static readonly Quiet Logger = new();

        private static SKBitmap CreateVideoOverlay(int width, double progress, TimeSpan current, TimeSpan duration,
            double frameRate, float volume, Status status) => new(width, 40);
    }

    /// <summary>A text cell of a plugin table.</summary>
    internal sealed class Text(string value) : Plugins.IPluginData
    {
        public override string ToString() => value;
    }
}
