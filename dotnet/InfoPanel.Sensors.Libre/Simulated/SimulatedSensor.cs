using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>A sensor with a fixed value, identified as the library identifies its own.</summary>
internal sealed class SimulatedSensor(IHardware hardware, SensorType type, int index, string name, float? value)
    : ISensor
{
    public IControl Control => null!;
    public IHardware Hardware => hardware;
    public Identifier Identifier => new(hardware.Identifier, type.ToString().ToLowerInvariant(),
        index.ToString(System.Globalization.CultureInfo.InvariantCulture));
    public int Index => index;
    public bool IsDefaultHidden => false;
    public float? Max => value;
    public float? Min => value;
    public string Name { get; set; } = name;
    public IReadOnlyList<IParameter> Parameters => [];
    public SensorType SensorType => type;
    public float? Value => value;
    public IEnumerable<SensorValue> Values => [];
    public TimeSpan ValuesTimeWindow { get; set; }

    public void ResetMin() { }
    public void ResetMax() { }
    public void ClearValues() { }
    public void Accept(IVisitor visitor) => visitor.VisitSensor(this);
    public void Traverse(IVisitor visitor) { }
}
