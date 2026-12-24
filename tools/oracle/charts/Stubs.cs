// What the copied code takes from the rest of the program, with the defaults of the models.
#nullable enable
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using SkiaSharp;

/// <summary>Global namespace, as in the program. Nothing is published.</summary>
public class HWHash
{
    public struct HWINFO_HASH { public double ValueNow; }
    public static ConcurrentDictionary<(int, uint, uint, uint), HWINFO_HASH> SENSORHASH = new();
}

namespace InfoPanel
{
    public sealed class Settings
    {
        // Never due: the history of a scene is the one the oracle puts in the queues.
        public int TargetGraphUpdateRate = int.MaxValue;
        public int TargetFrameRate = 15;
    }

    public sealed class ConfigModel
    {
        public static readonly ConfigModel Instance = new();
        public readonly Settings Settings = new();
    }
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

namespace Microsoft.Extensions.Caching.Memory
{
    public class MemoryCacheOptions { public TimeSpan ExpirationScanFrequency; }
    public interface IMemoryCache
    {
        bool TryGetValue<T>(object key, out T? value);
        void Set<T>(object key, T value, TimeSpan life);
    }

    /// <summary>A scene is drawn once, so nothing expires.</summary>
    public sealed class MemoryCache(MemoryCacheOptions options) : IMemoryCache
    {
        private readonly Dictionary<object, object> entries = new();
        public bool TryGetValue<T>(object key, out T? value)
        {
            var found = entries.TryGetValue(key, out var stored);
            value = found ? (T)stored! : default;
            return found && options != null;
        }
        public void Set<T>(object key, T value, TimeSpan life) => entries[key] = value!;
    }
}

namespace InfoPanel.Models
{
    public struct SensorReading { public double ValueNow; }

    public class ChartDisplayItem
    {
        public Guid Guid = Guid.NewGuid();
        public int X = 100, Y = 100, Rotation;
        public bool Hidden;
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
}

namespace InfoPanel.Drawing
{
    internal partial class SkiaGraphics : IDisposable
    {
        public void Dispose() => Canvas.Dispose();
    }

    internal class TableSensorDisplayItem : TextDisplayItem
    {
        public int MaxRows = 10;
        public bool ShowHeader = true;
        public string TableFormat = "0:10|1:10|2:10|3:10|4:10|5:10";
    }

    /// <summary>A text cell of a plugin table.</summary>
    internal sealed class Text(string value) : Plugins.IPluginData
    {
        public override string ToString() => value;
    }
}
