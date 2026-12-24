using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// The fixed computer of <c>--simulate</c>: it lets the program be tried against this helper
/// where the library cannot open a real one (docs/rust-port/analisi/04-sensori.md, 7.2).
/// </summary>
internal sealed class SimulatedComputer : IComputer
{
    public SimulatedHardware Board { get; } = new SimulatedHardware(HardwareType.Motherboard,
            "Simulated Board", "motherboard")
        .With(new SimulatedHardware(HardwareType.SuperIO, "Simulated SuperIO", "lpc", "simulated", "0")
            .With(SensorType.Fan, 0, "Fan #1", 1150));

    public SimulatedHardware Cpu { get; } = new SimulatedHardware(HardwareType.Cpu, "Simulated CPU", "amdcpu", "0")
        .With(SensorType.Load, 0, "CPU Total", 12.5f)
        .With(SensorType.Temperature, 2, "Core (Tctl/Tdie)", 61.625f);

    public SimulatedHardware Gpu { get; } =
        new SimulatedHardware(HardwareType.GpuNvidia, "Simulated GPU", "gpu-nvidia", "0")
            .With(SensorType.SmallData, 1, "GPU Memory Used", 2048.5f);

    public SimulatedHardware Disk { get; } = new SimulatedHardware(HardwareType.Storage, "Simulated SSD", "nvme", "0")
        .With(SensorType.Temperature, 0, "Temperature", 38);

    public IList<IHardware> Hardware => IsStorageEnabled ? [Board, Cpu, Gpu, Disk] : [Board, Cpu, Gpu];

    public bool IsStorageEnabled { get; set; }
    public bool IsBatteryEnabled => false;
    public bool IsControllerEnabled => true;
    public bool IsCpuEnabled => true;
    public bool IsGpuEnabled => true;
    public bool IsPowerMonitorEnabled => false;
    public bool IsMemoryEnabled => true;
    public bool IsMotherboardEnabled => true;
    public bool IsNetworkEnabled => true;
    public bool IsPsuEnabled => false;

    public event HardwareEventHandler HardwareAdded { add { } remove { } }
    public event HardwareEventHandler HardwareRemoved { add { } remove { } }

    public string GetReport() => "";
    public void Accept(IVisitor visitor) => visitor.VisitComputer(this);
    public void Traverse(IVisitor visitor)
    {
        foreach (var hardware in Hardware) hardware.Accept(visitor);
    }
}
