// Copied from LibreHardwareMonitor (MPL 2.0, Copyright (C) LibreHardwareMonitor and
// Contributors) at commit 677a3a56abde9adff5abdb42db3a7638c9137572 ("Report raw sensor
// value for Data and SmallData in Bytes"): LibreHardwareMonitor.Windows.Forms/UI/
// UnitManager.cs, unchanged. That commit also makes SensorNode.ValueToString use it for
// every Data sensor (see Stubs.cs) and turns SmallData into Data; HttpServer is the same.
#nullable disable
namespace LibreWebOracle;

internal sealed partial class UnitManager
{
    private const float BytesPerKiloByte = 1024f;
    private const float BytesPerMegaByte = 1024f * 1024f;
    private const float BytesPerGigaByte = 1024f * 1024f * 1024f;
    private const float BytesPerTeraByte = 1024f * 1024f * 1024f * 1024f;

    /// <summary>
    /// Scales and formats data, starting at KB.
    /// </summary>
    public static string BytesToString(float? valueInBytes)
    {
        return FormatScaledBytes(valueInBytes, "B");
    }

    /// <summary>
    /// Scales and formats data rate, starting at KB/s.
    /// </summary>
    public static string BytesPerSecondToString(float? valueInBytesPerSecond)
    {
        return FormatScaledBytes(valueInBytesPerSecond, "B/s");
    }

    private static string FormatScaledBytes(float? value, string unit)
    {
        if (!value.HasValue)
            return "-";

        if (value < BytesPerMegaByte)
            return $"{value / BytesPerKiloByte:F1} K{unit}";

        if (value < BytesPerGigaByte)
            return $"{value / BytesPerMegaByte:F1} M{unit}";

        if (value < BytesPerTeraByte)
            return $"{value / BytesPerGigaByte:F1} G{unit}";

        return $"{value / BytesPerTeraByte:F1} T{unit}";
    }
}
