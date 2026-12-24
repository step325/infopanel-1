using System.Text;
using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// What one update found: the sensors InfoPanel/Monitors/LibreMonitor.cs collects (those of
/// each hardware and of its direct sub hardware), in the order of its GetOrderedList.
/// </summary>
internal sealed class Round
{
    private readonly List<HardwareEntry> _hardware = [];
    // By identifier, as the C# dictionary: a repeated one keeps its place and the last sensor.
    private readonly List<(ISensor Sensor, int Owner)> _found = [];
    private readonly Dictionary<string, int> _places = [];
    private List<(ISensor Sensor, int Owner)> _ordered = [];

    public IReadOnlyList<HardwareEntry> Hardware => _hardware;

    public IReadOnlyList<SensorEntry> Sensors => _ordered
        .Select((s, i) => new SensorEntry(i, s.Owner, s.Sensor.Identifier.ToString(), s.Sensor.Name,
            s.Sensor.SensorType.ToString(), s.Sensor.Index))
        .ToList();

    public IEnumerable<ValueEntry> Values =>
        _ordered.Select((s, i) => new ValueEntry(i, s.Sensor.Value, s.Sensor.Min, s.Sensor.Max));

    public static Round Collect(IComputer computer)
    {
        var round = new Round();
        foreach (IHardware hardware in computer.Hardware)
        {
            int owner = round.Add(hardware, null);
            foreach (IHardware subHardware in hardware.SubHardware)
                round.Add(subHardware.Sensors, round.Add(subHardware, owner));
            round.Add(hardware.Sensors, owner);
        }

        // OrderBy is stable, so equal ones stay in the order they were found.
        round._ordered = [.. round._found
            .OrderBy(s => s.Sensor.Hardware.HardwareType)
            .ThenBy(s => s.Sensor.Index)];
        return round;
    }

    /// <summary>Changes when the list of hardware or of sensors does.</summary>
    public string Signature()
    {
        var text = new StringBuilder();
        foreach (var h in _hardware)
            text.Append(h.id).Append('\t').Append(h.name).Append('\n');
        foreach (var (sensor, _) in _ordered)
            text.Append(sensor.Identifier).Append('\t').Append(sensor.Name).Append('\t')
                .Append(sensor.SensorType).Append('\n');
        return text.ToString();
    }

    private int Add(IHardware hardware, int? parent)
    {
        int at = _hardware.Count;
        _hardware.Add(new HardwareEntry(at, hardware.Identifier.ToString(), hardware.Name,
            hardware.HardwareType.ToString(), parent));
        return at;
    }

    private void Add(IEnumerable<ISensor> sensors, int owner)
    {
        foreach (ISensor sensor in sensors)
        {
            string id = sensor.Identifier.ToString();
            if (_places.TryGetValue(id, out int at))
            {
                _found[at] = (sensor, owner);
                continue;
            }

            _places[id] = _found.Count;
            _found.Add((sensor, owner));
        }
    }
}
