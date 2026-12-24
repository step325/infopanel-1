using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>A component with fixed sensors, whose update can be made to fail.</summary>
internal sealed class SimulatedHardware(HardwareType type, string name, params string[] identifier) : IHardware
{
    private readonly List<ISensor> _sensors = [];
    private readonly List<IHardware> _parts = [];

    /// <summary>Whether <see cref="Update"/> throws, as a lost device does.</summary>
    public bool Fails { get; set; }

    public HardwareType HardwareType => type;
    public Identifier Identifier { get; } = new(identifier);
    public string Name { get; set; } = name;
    public IHardware Parent { get; private set; } = null!;
    public ISensor[] Sensors => [.. _sensors];
    public IHardware[] SubHardware => [.. _parts];
    public IDictionary<string, string> Properties { get; } = new Dictionary<string, string>();

    public event SensorEventHandler SensorAdded { add { } remove { } }
    public event SensorEventHandler SensorRemoved { add { } remove { } }

    public SimulatedHardware With(SensorType sensorType, int index, string sensorName, float? value)
    {
        _sensors.Add(new SimulatedSensor(this, sensorType, index, sensorName, value));
        return this;
    }

    public SimulatedHardware With(SimulatedHardware part)
    {
        part.Parent = this;
        _parts.Add(part);
        return this;
    }

    public void Update()
    {
        if (Fails)
            throw new InvalidOperationException("device lost");
    }

    public string GetReport() => "";
    public void Accept(IVisitor visitor) => visitor.VisitHardware(this);
    public void Traverse(IVisitor visitor)
    {
        foreach (var part in _parts) part.Accept(visitor);
    }
}
