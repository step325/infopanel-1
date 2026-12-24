using LibreHardwareMonitor.Hardware;

namespace LibreOracle;

// Copied as it is from InfoPanel/Monitors/LibreMonitor.cs.
public static class ISensorExtensions
{
    private static readonly Dictionary<SensorType, string> Units = new()
    {
        { SensorType.Voltage, "V" },
        { SensorType.Current, "A" },
        { SensorType.Clock, "MHz" },
        { SensorType.Temperature, "°C" },
        { SensorType.Load, "%" },
        { SensorType.Fan, "RPM" },
        { SensorType.Flow, "L/h" },
        { SensorType.Control, "%" },
        { SensorType.Level, "%" },
        { SensorType.Factor, "1" },
        { SensorType.Power, "W" },
        { SensorType.Data, "GB" },
        { SensorType.Frequency, "Hz" },
        { SensorType.Energy, "mWh" },
        { SensorType.Noise, "dBA" },
        { SensorType.Conductivity, "µS/cm" },
        { SensorType.Humidity, "%" },
        { SensorType.Throughput, "KB/s" },
    };

    // The body of GetUnit(this ISensor sensor), taking the type directly.
    public static string GetUnit(SensorType type)
    {
        return Units.GetValueOrDefault(type, "");
    }
}

// The version logic of InfoPanel/Utils/PawnIoHelper.cs, with the registry value as input.
public static class PawnIoCopy
{
    private static readonly Version MinimumVersion = new(2, 0, 0, 0);

    public static (bool Installed, bool RequiresUpdate, string Message) Check(string versionString)
    {
        Version? Version = null;
        if (System.Version.TryParse(versionString, out var version))
        {
            Version = version;
        }
        bool IsInstalled = Version is not null;
        bool RequiresUpdate = IsInstalled && Version < MinimumVersion;
        string message;
        if (!IsInstalled)
            message = "Not installed";
        else if (RequiresUpdate)
            message = $"Outdated (v{Version}, requires v{MinimumVersion} or higher)";
        else
            message = $"Installed (v{Version})";
        return (IsInstalled, RequiresUpdate, message);
    }
}
