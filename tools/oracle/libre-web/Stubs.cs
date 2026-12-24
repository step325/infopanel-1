// Stand-ins for the types the copied code reads. Hand written: only the members it uses.
using LibreHardwareMonitor.Hardware;

namespace LibreHardwareMonitor.Hardware
{
    // The two enums are copied in the order of the library: the order is what sorts.
    public enum HardwareType
    {
        Motherboard, SuperIO, Cpu, Memory, GpuNvidia, GpuAmd, GpuIntel, Storage, Network,
        Cooler, EmbeddedController, Psu, Battery, PowerMonitor,
    }

    public enum SensorType
    {
        Voltage, Current, Power, Clock, Temperature, Load, Frequency, Fan, Flow, Control, Level,
        Factor, Data, SmallData, Throughput, TimeSpan, Timing, Energy, Noise, Conductivity, Humidity,
    }

    public sealed record FakeHardware(HardwareType HardwareType, Identifier Identifier, string Name);

    public sealed class ISensor(FakeHardware hardware, SensorType type, int index, string name, float? value,
        float step = 1)
    {
        public SensorType SensorType => type;
        public string Name => name;
        public float? Value => value;
        public float? Min => value - step;
        public float? Max => value + step;

        // As Sensor.Identifier of the library (Sensor.cs:82).
        public Identifier Identifier => new(hardware.Identifier, SensorType.ToString().ToLowerInvariant(),
            index.ToString(System.Globalization.CultureInfo.InvariantCulture));
    }
}

namespace LibreWebOracle
{
    internal enum TemperatureUnit { Celsius, Fahrenheit }

    internal sealed partial class UnitManager
    {
        public TemperatureUnit TemperatureUnit { get; set; }

        // Whether this stands for a build after 677a3a56, which counts Data in bytes.
        public bool ByteData { get; set; }
    }

    internal class Node(string text)
    {
        public virtual string Text => text;
        public List<Node> Nodes { get; } = [];
    }

    internal sealed class HardwareNode(FakeHardware hardware) : Node(hardware.Name)
    {
        public FakeHardware Hardware => hardware;
    }

    internal sealed class TypeNode(SensorType type) : Node(type.ToString())
    {
        public SensorType SensorType => type;
    }

    internal sealed partial class SensorNode : Node
    {
        private readonly UnitManager _unitManager;

        public SensorNode(ISensor sensor, UnitManager units) : base(sensor.Name)
        {
            Sensor = sensor;
            _unitManager = units;
            SetFormat(sensor);
        }

        public ISensor Sensor { get; }
        public string Format { get; private set; } = "";
        public string Value => Shown(Sensor.Value);
        public string Min => Shown(Sensor.Min);
        public string Max => Shown(Sensor.Max);

        // The case 677a3a56 adds to ValueToString, before the copied ones.
        private string Shown(float? value) => _unitManager.ByteData && Sensor.SensorType == SensorType.Data
            ? UnitManager.BytesToString(value)
            : ValueToString(value);
    }
}
