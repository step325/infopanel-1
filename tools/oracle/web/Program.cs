// Runs the original WebServerTask and records what it answers.
// Usage: dotnet run -c Release -- <output directory>
using System;
using System.IO;
using System.Net.Sockets;
using System.Text;
using System.Threading;
using InfoPanel;
using OracleWeb;

const int Port = 18765;
var output = Path.GetFullPath(args[0]);
Directory.CreateDirectory(output);
// The original reads index.html from the current directory.
Directory.SetCurrentDirectory(AppContext.BaseDirectory);

var config = ConfigModel.Instance;
config.Settings.WebServerListenPort = Port;

await WebServerTask.Instance.StartAsync();
WaitFor(Port);
File.WriteAllBytes(Path.Combine(output, "index-empty.html"), Http.Send(Port, "GET", "/").Body);

config.Profiles.Add(new Profile { Name = "Main <panel> & 'co' \"x\"", Width = 1920, Height = 480 });
config.Profiles.Add(new Profile { Name = "Caf\u00e9 100\u00b0 \u00a0\u00ff \u0100 \u2014 \U0001F600", Width = 8, Height = 4 });
File.WriteAllBytes(Path.Combine(output, "index-profiles.html"), Http.Send(Port, "GET", "/").Body);

var table = new StringBuilder("# method path status body-bytes (ASP.NET Core 8, two profiles)\n");
string[] paths =
[
    "/", "/0", "/0/", "/1", "/2", "/-1", "/abc", "/favicon.ico", "/0/image", "/0/image/",
    "/0/IMAGE", "/1/image", "/2/image", "/99/image", "/-1/image", "/abc/image", "/+1/image",
    "/01/image", "/%30/image", "//", "//0", "/0//image", "/0/other", "/0/image/x",
    "/99999999999999999999/image", "/0/image?format=xyz",
];
foreach (var path in paths) Record("GET", path);
foreach (var path in new[] { "/", "/0", "/0/image", "/99/image" }) Record("HEAD", path);
foreach (var path in new[] { "/", "/0", "/0/image", "/nothing/here" }) Record("POST", path);
// The absolute form a client behind an HTTP proxy sends, then paths ASP.NET Core rewrites.
string[] others =
[
    "http://127.0.0.1", "http://127.0.0.1/", "HTTP://127.0.0.1/0", "http://127.0.0.1/0/image",
    "http://127.0.0.1/0/image?format=xyz", "https://127.0.0.1/0", "http://other/0",
    "/0/%69mage", "/0/../1/image",
];
foreach (var path in others) Record("GET", path);
foreach (var path in new[] { "/abc", "/-1/image", "http://127.0.0.1/0" }) Record("POST", path);
File.WriteAllText(Path.Combine(output, "aspnet-routes.txt"), table.ToString());
Console.Write(table);

Console.WriteLine("--- headers of GET /0/image and GET /99/image");
Console.WriteLine(Http.Send(Port, "GET", "/0/image").Headers);
Console.WriteLine();
Console.WriteLine(Http.Send(Port, "GET", "/99/image").Headers);
config.Settings.WebServerRefreshRate = 200;
var viewer = Encoding.UTF8.GetString(Http.Send(Port, "GET", "/0").Body);
Console.WriteLine($"--- rate read at each request: {viewer.Contains("setTimeout(loadImage, 200)")}");

Heads.Probe(Port);
Pixels.Write(output);
await WebServerTask.Instance.StopAsync();

void Record(string method, string path)
{
    var answer = Http.Send(Port, method, path);
    table.Append($"{method} {path} {answer.Status} {answer.Body.Length}\n");
}

static void WaitFor(int port)
{
    for (var attempt = 0; attempt < 200; attempt++)
    {
        try { using var probe = new TcpClient("127.0.0.1", port); return; }
        catch (SocketException) { Thread.Sleep(50); }
    }
    throw new InvalidOperationException("the server did not start");
}
