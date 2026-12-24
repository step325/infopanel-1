using System.Globalization;
using InfoPanel.Sensors.Libre;
using LibreHardwareMonitor.Hardware;
using LibreOracle;

var output = args.Length > 0 ? args[0] : ".";

// Unit of every quantity the library knows.
Write("libre_units.tsv", Enum.GetValues<SensorType>()
    .Select(type => $"{type}\t{ISensorExtensions.GetUnit(type)}"));

// Lines exactly as the helper writes them. The identifiers are made up.
HardwareEntry[] hardware =
[
    new(0, "/motherboard", "Demo Board", "Motherboard", null),
    new(1, "/lpc/it8688e/0", "ITE IT8688E", "SuperIO", 0),
    new(2, "/amdcpu/0", "Demo CPU", "Cpu", null),
];
SensorEntry[] sensors =
[
    new(0, 1, "/lpc/it8688e/0/fan/0", "Fan #1", "Fan", 0),
    new(1, 2, "/amdcpu/0/temperature/2", "Core (Tctl/Tdie)", "Temperature", 2),
    new(2, 2, "/amdcpu/0/load/0", "CPU Total", "Load", 0),
];
Write("libre_protocol.jsonl",
[
    Protocol.Hello("0.9.7-pre742", true),
    Protocol.Catalog(1, hardware, sensors),
    Protocol.Values(1, [new(0, 1150f, 0f, 1400.5f), new(1, 61.625f, 40.1f, 83.25f), new(2, null, float.NaN, float.PositiveInfinity)]),
    Protocol.Catalog(2, hardware, sensors[1..].Select((s, i) => s with { i = i }).ToArray()),
    Protocol.Values(2, [new(0, 62f, 40.1f, 83.25f), new(1, 0.1f, -0.1f, 100f)]),
    Protocol.Error("update", "Demo \"quoted\"\nfailure °C"),
]);

// Floats as the helper writes them, with the bits C# holds.
float[] floats =
[
    0f, -0f, 0.1f, 0.15f, 1f / 3f, 61.625f, 100f, 1234567.9f, 16777216f, 1e20f, 1e-7f, 3.4028235e38f,
    float.Epsilon, -273.15f, 4294967295f, 0.30000001f, 7.0385307e-26f, 33554432f,
];
Write("libre_floats.tsv", floats.Select((f, i) =>
{
    var line = Protocol.Values(1, [new(i, f, f, f)]);
    return $"{BitConverter.SingleToUInt32Bits(f):x8}\t{((double)f).ToString("R", CultureInfo.InvariantCulture)}\t{line}";
}));

// The commands the Rust side writes, as the helper reads them.
string[] commands =
[
    """{"t":"start","proto":1,"storage":true,"smart_cycles":15,"interval_ms":2000}""",
    """{"t":"storage","on":false}""",
    """{"t":"stop"}""",
];
Write("libre_commands.tsv", commands.Select(line =>
{
    var c = Protocol.Parse(line)!;
    return $"{line}\t{c.T}\t{c.Proto}\t{c.Storage}\t{c.SmartCycles}\t{c.IntervalMs}\t{c.On}";
}));

// The C# version check of PawnIO.
string[] versions =
[
    "2.0.0.0", "2.0.0", "2.0", "2.1", "2.0.0.1", "1.9.9.9", "1.2.0", "3.0.0", "10.0", "2", "",
    "2.0.0.0.0", "v2.0", "2.-1", "+2.1", " 2.1 ", "02.01", "2..0", "2.0.0-beta", "2147483648.0",
    "2.2147483647", "2.-0", "\t2.0.0.0",
];
Write("pawnio_versions.tsv", versions.Select(v =>
{
    var (installed, requiresUpdate, message) = PawnIoCopy.Check(v);
    return $"{v}\t{installed}\t{requiresUpdate}\t{message}";
}));

void Write(string name, IEnumerable<string> lines)
{
    var text = string.Concat(lines.Select(line => line + "\n"));
    File.WriteAllText(Path.Combine(output, name), text);
}
