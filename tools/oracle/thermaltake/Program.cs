// Writes the expected values used by the Thermaltake tests of crates/ip-panels.
// From this folder: dotnet build -c Release, then
// dotnet bin/Release/net8.0/oracle-thermaltake.dll
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using InfoPanel.ThermaltakePanel;

var dir = args.Length > 0 ? args[0] : "../../../crates/ip-panels/tests/data/thermaltake";
Directory.CreateDirectory(dir);

static byte[] Pattern(int length) =>
    Enumerable.Range(0, length).Select(i => (byte)(i % 251 + 1)).ToArray();

static byte[] Reply(string text, int length = 0)
{
    var data = Encoding.Latin1.GetBytes(text);
    return length == 0 ? data : data.Concat(new byte[Math.Max(0, length - data.Length)]).ToArray();
}

static List<string> Session(string name, byte[][] replies, int[] pictures)
{
    Bus.Reset();
    foreach (var reply in replies) Bus.Replies.Enqueue(reply);
    var lines = new List<string> { $"case {name}" };
    lines.AddRange(replies.Select(reply => $"reply {Bus.Hex(reply, reply.Length)}"));
    var device = ThermaltakeHidDevice.Open(0x264A, 0x2347)!;
    var greeted = device.Handshake();
    if (greeted)
        foreach (var length in pictures)
        {
            Bus.Journal.Add($"picture {length}");
            device.SendJpegFrame(Pattern(length));
        }
    Bus.Journal.Add("closing");
    device.Dispose();
    lines.AddRange(Bus.Journal);
    lines.Add($"result {greeted}");
    Console.WriteLine(name);
    return lines;
}

var ok = Reply("HTTP 200 OK\r\n", 1024);
var sessions = new List<string>();
sessions.AddRange(Session("pictures", [ok, ok, ok], [1, 999, 1000, 1001, 2500]));
sessions.AddRange(Session("silent", [], []));
sessions.AddRange(Session("refused", [Reply("HTTP 404 Not Found", 1024)], []));
sessions.AddRange(Session("second-refused", [ok, Reply("500", 1024)], []));
sessions.AddRange(Session("short-three", [Reply("200"), Reply("200"), ok], []));
sessions.AddRange(Session("short-four", [Reply("200 "), Reply(" 200"), ok], [10]));
sessions.AddRange(Session("broken-up", [Reply("2\u00000\u00010\u0080", 1024), Reply("x2\u007f0\u001f0", 1024), ok], [10]));
sessions.AddRange(Session("split-by-line", [Reply("2\r00 2\n00", 1024)], []));
sessions.AddRange(Session("unprintable", [Reply("\u0001\u0002\u0003\u0004\u0005", 1024)], []));
File.WriteAllLines(Path.Combine(dir, "sessions.txt"), sessions);

var helper = typeof(ThermaltakePanelHelper);
const BindingFlags hidden = BindingFlags.Static | BindingFlags.NonPublic;
var paths = new[]
{
    @"\\?\hid#vid_264a&pid_2347#7&1a2b3c4d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}",
    @"\\?\hid#vid_26ce&pid_0a10#SERIAL123#{guid}",
    @"\\?\hid#vid_264a&pid_2347#only",
    "a#b",
    "plain",
    "##",
};
File.WriteAllLines(Path.Combine(dir, "paths.txt"), paths.Select(path => string.Join('|',
    path,
    (string)helper.GetMethod("ExtractDeviceId", hidden)!.Invoke(null, [path])!,
    (string)helper.GetMethod("ExtractDeviceLocation", hidden)!.Invoke(null, [path])!)));

File.WriteAllLines(Path.Combine(dir, "models.txt"), ThermaltakePanelModelDatabase.Models.Values
    .Select(m => $"{m.Model};{m.Name};{m.Width};{m.Height};{m.VendorId:x4};{m.ProductId:x4}"));
