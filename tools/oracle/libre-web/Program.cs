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

// The releases, which declare no Version. 0.9.6 (and 0.9.5) format Raw* in the culture of
// the PC; 0.9.4 has no Raw* at all.
foreach (var culture in new[] { "it-IT", "sv-SE", "ru-RU" })
{
    CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo(culture);
    var older = Tree.Build(new UnitManager { TemperatureUnit = TemperatureUnit.Fahrenheit });
    Write($"libre_web_096_{culture}.json", Copied.V096.DataJson(older));
}

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("it-IT");
Write("libre_web_094.json", Copied.V094.DataJson(Tree.Build(new UnitManager())));

// The counters before and after 677a3a56: both declare 0.9.7.
Write("libre_web_097_counters.json", Copied.DataJson(Tree.Counters(new UnitManager()), version));
Write("libre_web_bytes_counters.json",
    Copied.DataJson(Tree.Counters(new UnitManager { ByteData = true }), version));

// Every category of hardware switched off: the tree stops at the computer.
Write("libre_web_097_no_sensors.json", Copied.DataJson(new Node("ORACLE-PC"), version));
Write("libre_web_096_no_sensors.json", Copied.V096.DataJson(new Node("ORACLE-PC")));

// The Basic header HttpListener of Windows reads back: it decodes the bytes as Latin-1
// (dotnet/runtime v8.0.0, HttpListener.Windows.cs, WebHeaderEncoding).
File.WriteAllLines(Path.Combine(output, "libre_web_basic.tsv"),
    new[] { ("admin", "s3cret"), ("Aladdin", "open sesame"), ("utente", "pässwörd:ß"), ("u", "") }
        .Select(c => $"{c.Item1}\t{c.Item2}\tBasic {Convert.ToBase64String(Encoding.Latin1.GetBytes($"{c.Item1}:{c.Item2}"))}"));

void Write(string name, byte[] json)
{
    File.WriteAllBytes(Path.Combine(output, name), json);
    Console.WriteLine($"{name}: {json.Length} bytes");
}
