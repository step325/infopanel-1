using System.Globalization;
using System.Text;
using System.Text.Json;
using LibreWebOracle;

var version = new Version(0, 9, 7);
byte[] Current() => Copied.DataJson(Tree.Build(new UnitManager()), version);

if (args is ["--serve", var port, var user, var password])
{
    Serve.Run(port, user, password, Current);
    return;
}

var output = args.Length > 0 ? args[0] : ".";
CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("it-IT");
Write("libre_web_097.json", Current());

// v0.9.6 (HttpServer.cs:807-809): the same tree, with Raw* formatted in the culture of the PC.
foreach (var culture in new[] { "it-IT", "sv-SE", "ru-RU" })
{
    CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo(culture);
    var root = Tree.Build(new UnitManager { TemperatureUnit = TemperatureUnit.Fahrenheit });
    using var document = JsonDocument.Parse(Copied.DataJson(root, new Version(0, 9, 6)));
    var head = document.RootElement.EnumerateObject().ToDictionary(p => p.Name, p => (object)p.Value.Clone());
    var index = 1;
    head["Children"] = new List<object> { Older(root, ref index) };
    Write($"libre_web_096_{culture}.json", JsonSerializer.SerializeToUtf8Bytes(head));
}

// The Basic header HttpListener of Windows reads back: it decodes the bytes as Latin-1
// (dotnet/runtime v8.0.0, HttpListener.Windows.cs, WebHeaderEncoding).
File.WriteAllLines(Path.Combine(output, "libre_web_basic.tsv"),
    new[] { ("admin", "s3cret"), ("Aladdin", "open sesame"), ("utente", "pässwörd:ß"), ("u", "") }
        .Select(c => $"{c.Item1}\t{c.Item2}\tBasic {Convert.ToBase64String(Encoding.Latin1.GetBytes($"{c.Item1}:{c.Item2}"))}"));

Dictionary<string, object> Older(Node node, ref int index)
{
    var json = node switch
    {
        SensorNode => Copied.GenerateJsonForNode(node, ref index),
        _ => Copied.GenerateJsonForNode(Shallow(node), ref index),
    };
    if (node is SensorNode sensorNode)
    {
        json["RawMin"] = string.Format(sensorNode.Format, sensorNode.Sensor.Min);
        json["RawValue"] = string.Format(sensorNode.Format, sensorNode.Sensor.Value);
        json["RawMax"] = string.Format(sensorNode.Format, sensorNode.Sensor.Max);
        return json;
    }

    var children = new List<object>();
    foreach (var child in node.Nodes)
        children.Add(Older(child, ref index));
    json["Children"] = children;
    return json;
}

// The same node without children, so that the copied method writes only its own fields.
static Node Shallow(Node node) => node switch
{
    HardwareNode hardware => new HardwareNode(hardware.Hardware),
    TypeNode type => new TypeNode(type.SensorType),
    _ => new Node(node.Text),
};

void Write(string name, byte[] json)
{
    File.WriteAllBytes(Path.Combine(output, name), json);
    Console.WriteLine($"{name}: {json.Length} bytes");
}
