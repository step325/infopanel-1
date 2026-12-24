using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.Hardware.Storage;

namespace InfoPanel.Sensors.Libre;

/// <summary>The computer being read, with what only some implementations of it can do.</summary>
internal sealed record Source(IComputer Computer, Action<bool> SwitchStorage, Action Close)
{
    /// <summary>The real one, with the settings of InfoPanel/Monitors/LibreMonitor.cs.</summary>
    public static Source Library(Command start)
    {
        StorageDevice.SmartUpdateCycleCount = start.SmartCycles;
        Computer computer = new()
        {
            IsCpuEnabled = true,
            IsGpuEnabled = true,
            IsMemoryEnabled = true,
            IsMotherboardEnabled = true,
            IsControllerEnabled = true,
            IsNetworkEnabled = true,
            IsStorageEnabled = start.Storage,
        };
        computer.Open();
        return new Source(computer, on => computer.IsStorageEnabled = on, computer.Close);
    }

    /// <summary>The fixed computer of <c>--simulate</c>.</summary>
    public static Source Simulated(Command start)
    {
        var computer = new SimulatedComputer { IsStorageEnabled = start.Storage };
        return new Source(computer, on => computer.IsStorageEnabled = on, () => { });
    }
}
