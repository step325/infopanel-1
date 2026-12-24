// Prints what the C# program does, for the tests of crates/ip-ui (USB panels, updates,
// plugins and log pages). Run with `dotnet run -c Release`.
using System.Globalization;
using Oracle;

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;

Console.WriteLine("== versions (latest, current) -> newer");
foreach (var (latest, current) in new[]
{
    ("1.4.0", "1.3.9"), ("v1.4.0", "1.4.0"), ("1.4.0", "1.4.0-preview.1"),
    ("1.4.0-preview.1", "1.4.0"), ("1.4.0-preview.2", "1.4.0-preview.1"),
    ("1.5.0-preview.1", "1.4.0"), ("vv2.0", "1.0"), ("1.0.0", "1.0"), ("1.0", "1.0.0"),
    ("1.10.0", "1.9.0"), ("nightly", "1.0.0"), ("1", "0.9.0"), ("V2.0.0", "1.0.0"),
    ("0.2.0", "0.1.0"), ("0.1.0", "0.1.0"), ("1.2.3.4", "1.2.3.3"),
})
{
    string answer;
    try { answer = Updates.IsNewerVersion(latest, current).ToString(); }
    catch (Exception error) { answer = error.GetType().Name; }
    Console.WriteLine($"{latest} | {current} -> {answer}");
}

static string Quote(string? text) =>
    text == null ? "null" : "\"" + text.Replace("\\", "\\\\").Replace("\r", "\\r").Replace("\n", "\\n") + "\"";

Console.WriteLine("== ParseSummary");
foreach (var text in new[]
{
    "## Summary\nShort.\n---\n## Added\n- one", "no header at all",
    "## Summary\r\nA\r\nB\r\n---\r\nrest", "## Summary\n---\nrest", "## Summary\nonly",
    "intro\n## Summary\n  s  \n---\n  d  ", "## Summary\ns\n----\nd", "## Summary\ns\n---",
})
{
    var (summary, details) = Updates.ParseSummary(text);
    Console.WriteLine($"{Quote(text)} -> {Quote(summary)} | {Quote(details)}");
}

Console.WriteLine("== PopulateChangelogInlines");
foreach (var text in new[]
{
    "# Title\n## Added\n- a **bold** one\n* two\n\nplain\n## Fixed\n-not a bullet",
    "  - **all**  \n**x** and **y**!\n****\n**open", "## Only", "   ", "#NoSpace\n### Third\n- ",
    "a\r\n# skipped\r\nb",
})
{
    var block = new TextBlock();
    Updates.PopulateChangelogInlines(block, text);
    var shown = block.Inlines.Select(inline => inline switch
    {
        Run run => (run.FontWeight != null ? "B" : "R") + (run.FontSize > 0 ? "13" : "") + Quote(run.Text),
        _ => "BR",
    });
    Console.WriteLine($"{Quote(text)} -> {string.Join(" ", shown)}");
}

Console.WriteLine("== FormatMemory");
foreach (var bytes in new long[]
{
    0, 1, 52428, 52429, 1048576, 157286400, 1073741823, 1073741824, 1610612736,
    1127428915, 262144, 1310720, 2883584,
})
{
    Console.WriteLine($"{bytes} -> {Other.FormatMemory(bytes)}");
}

Console.WriteLine("== IsLianLiDeviceId regex");
foreach (var id in new[]
{
    @"USB\VID_1CBE&PID_A088\X", @"usb\vid_1cbe&pid_a088\X", @"USB\VID_1cbe&PID_a092\1",
    @"VID_1CBE&PID_0088", "COM3",
})
{
    var match = Other.VidPid.Match(id);
    var found = match.Success ? $"{match.Groups[1].Value}:{match.Groups[2].Value}" : "no";
    Console.WriteLine($"{id} -> {found}");
}

Console.WriteLine("== IsMatching (saved id, saved location | found id, found location)");
var pairs = new (string Id, string Location, string FoundId, string FoundLocation)[]
{
    ("A", "p1.h1", "A", "p1.h1"), ("A", "p1.h1", "A", "p1.h2"), ("A", "p1.h1", "A", "p2.h1"),
    ("A", "p1.h1", "a", "p1.h1"), ("A", "p1.h1", "B", "p1.h1"), ("A", "", "A", "p9"),
    ("HID\\A", "p1", "HID\\A", "p2"), ("USB\\VID&7", "Port_1", "USB\\VID&7", "Port_2"),
    ("abcSER1", "p1", "OTHER", "p1"), ("", "", "", ""), ("COM", "com3", "com", "COM3"),
};
foreach (var (id, location, foundId, foundLocation) in pairs)
{
    var row = new List<string>();
    var info = new BeadaPanelInfo { SerialNumber = "SER1", Model = BeadaPanelModel.Model5 };
    var beada = new Beada { DeviceId = id, DeviceLocation = location, Model = "Model5" };
    row.Add($"beada={beada.IsMatching(foundId, foundLocation, info)}");
    row.Add($"turing={new Turing { DeviceId = id }.IsMatching(foundId)}");
    row.Add($"lianli={new LianLi { DeviceId = id }.IsMatching(foundId)}");
    foreach (var model in new[] { Model.A, Model.B })
    {
        var tr = new Thermalright { DeviceId = id, DeviceLocation = location };
        var tt = new Thermaltake { DeviceId = id, DeviceLocation = location };
        var jl = new Jl { DeviceId = id, DeviceLocation = location };
        var jonsbo = new Jonsbo { DeviceId = id, DeviceLocation = location };
        var vmax = new Vmax { DeviceId = id, DeviceLocation = location };
        row.Add($"{model}:right={tr.IsMatching(foundId, foundLocation, model)}");
        row.Add($"take={tt.IsMatching(foundId, foundLocation, model)}");
        row.Add($"jl={jl.IsMatching(foundId, foundLocation, model)}");
        row.Add($"jonsbo={jonsbo.IsMatching(foundId, foundLocation, model)}");
        row.Add($"vmax={vmax.IsMatching(foundId, foundLocation, model)}");
    }
    Console.WriteLine($"{id},{location} | {foundId},{foundLocation}: {string.Join(" ", row)}");
}

Console.WriteLine("== log lines since 2024-12-24 10:00:00.500 +01:00");
var since = new DateTimeOffset(2024, 12, 24, 10, 0, 0, 500, TimeSpan.FromHours(1));
var log = string.Join("\n",
    "2024-12-24 09:59:59.000 +01:00 [INF] before",
    "   at trace of before",
    "2024-12-24 10:00:00.499 +01:00 [INF] just before",
    "2024-12-24 10:00:00.500 +01:00 [INF] at start",
    "   at trace of the session",
    "2024-12-24 09:00:01.000 +00:00 [INF] other offset, after",
    "2024-12-24 08:00:00.000 +00:00 [INF] other offset, before",
    "2024-12-24 11:00:00.000 +01:00 [ERR] after");
Console.Write(Other.Session(new StringReader(log), since));
Console.WriteLine("== offsets cut at 29 characters");
foreach (var line in new[] { "2024-12-24 10:00:00.000 +01:00", "2024-12-24 10:00:00.000 +05:30", "2024-12-24 10:00:00.000 -03:45" })
{
    var ok = DateTimeOffset.TryParse(line[..29], out var parsed);
    Console.WriteLine($"{line} -> {ok} {parsed.Offset}");
}
