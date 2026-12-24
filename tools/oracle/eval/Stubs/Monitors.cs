// Stand-ins for HWiNFO, LibreHardwareMonitor, the plugin monitor and the memory cache.
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;

namespace InfoPanel
{
    public static class HWHash
    {
        public struct HWINFO_HASH
        {
            public double ValueNow, ValueMin, ValueMax, ValueAvg;
            public string Unit;
        }

        public static readonly ConcurrentDictionary<(int, uint, uint, uint), HWINFO_HASH> SENSORHASH = [];
    }
}

namespace InfoPanel.Monitors
{
    public static class LibreMonitor
    {
        public static readonly ConcurrentDictionary<string, LibreHardwareMonitor.Hardware.ISensor> SENSORHASH = [];
    }

    public static class PluginMonitor
    {
        public struct PluginReading { public object Data; }
        public static readonly ConcurrentDictionary<string, PluginReading> SENSORHASH = [];
    }
}

namespace LibreHardwareMonitor.Hardware
{
    public interface ISensor
    {
        float? Min { get; }
        float? Max { get; }
        float? Value { get; }
        string Unit { get; }
    }

    public record Sensor(float? Min, float? Max, float? Value, string Unit) : ISensor;
}

namespace InfoPanel.Extensions
{
    public static class SensorExtensions
    {
        public static string GetUnit(this LibreHardwareMonitor.Hardware.ISensor sensor) => sensor.Unit;
    }
}

namespace Microsoft.Extensions.Caching.Memory
{
    public class MemoryCacheOptions { public TimeSpan ExpirationScanFrequency { get; set; } }

    public interface IMemoryCache
    {
        bool TryGetValue(object key, out object? value);
        void Put(object key, object? value);
    }

    public class MemoryCache(MemoryCacheOptions options) : IMemoryCache
    {
        private readonly Dictionary<object, object?> _values = [];
        public MemoryCacheOptions Options => options;
        public bool TryGetValue(object key, out object? value) => _values.TryGetValue(key, out value);
        public void Put(object key, object? value) => _values[key] = value;
    }

    public static class CacheExtensions
    {
        public static bool TryGetValue<T>(this IMemoryCache cache, object key, out T? value)
        {
            var found = cache.TryGetValue(key, out object? boxed);
            value = found && boxed is T typed ? typed : default;
            return found;
        }

        public static void Set<T>(this IMemoryCache cache, object key, T value, TimeSpan ttl) => cache.Put(key, value);
    }
}

// Named by a `using` of SensorReader.cs.
namespace System.Windows.Documents
{
    internal static class Unused { }
}
