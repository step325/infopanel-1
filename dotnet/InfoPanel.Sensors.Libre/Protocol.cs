using System.Text.Json;

namespace InfoPanel.Sensors.Libre;

/// <summary>One piece of hardware of a catalog; <c>parent</c> is the index of its owner.</summary>
public sealed record HardwareEntry(int i, string id, string name, string type, int? parent);

/// <summary>One sensor of a catalog; <c>id</c> is the LibreHardwareMonitor identifier.</summary>
public sealed record SensorEntry(int i, int hw, string id, string name, string type, int index);

/// <summary>The numbers of the sensor at position <c>I</c> of the catalog.</summary>
public readonly record struct ValueEntry(int I, float? Value, float? Min, float? Max);

/// <summary>A line received from the program.</summary>
public sealed record Command(string T, int Proto, bool Storage, uint SmartCycles, int IntervalMs, bool On);

/// <summary>
/// Messages of the helper protocol: one JSON object per line
/// (docs/rust-port/analisi/04-sensori.md, 6.4).
/// </summary>
public static class Protocol
{
    public const int Version = 1;

    private const int DefaultIntervalMs = 2000;

    public static string Hello(string lhm, bool elevated) =>
        JsonSerializer.Serialize(new { t = "hello", proto = Version, lhm, elevated });

    public static string Catalog(int gen, IReadOnlyList<HardwareEntry> hw, IReadOnlyList<SensorEntry> s) =>
        JsonSerializer.Serialize(new { t = "catalog", gen, hw, s });

    public static string Values(int gen, IEnumerable<ValueEntry> values)
    {
        var v = values.Select(e => new object?[] { e.I, Finite(e.Value), Finite(e.Min), Finite(e.Max) });
        return JsonSerializer.Serialize(new { t = "values", gen, v });
    }

    public static string Error(string where, string msg) =>
        JsonSerializer.Serialize(new { t = "error", where, msg });

    /// <summary>Reads one command; null for a line that is not one.</summary>
    public static Command? Parse(string line)
    {
        try
        {
            using var document = JsonDocument.Parse(line);
            var root = document.RootElement;
            if (root.ValueKind != JsonValueKind.Object || !root.TryGetProperty("t", out var tag))
                return null;

            return new Command(
                tag.GetString() ?? "",
                Int(root, "proto", 0),
                Flag(root, "storage"),
                (uint)Math.Max(1, Int(root, "smart_cycles", 1)),
                Math.Clamp(Int(root, "interval_ms", DefaultIntervalMs), 100, 60_000),
                Flag(root, "on"));
        }
        catch (Exception e) when (e is JsonException or InvalidOperationException or FormatException)
        {
            return null;
        }
    }

    // JSON has no NaN and no infinity.
    private static float? Finite(float? value) => value is float f && float.IsFinite(f) ? f : null;

    private static int Int(JsonElement root, string name, int fallback) =>
        root.TryGetProperty(name, out var value) && value.TryGetInt32(out var number) ? number : fallback;

    private static bool Flag(JsonElement root, string name) =>
        root.TryGetProperty(name, out var value) && value.ValueKind == JsonValueKind.True;
}
