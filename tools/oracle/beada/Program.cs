// Writes the expected values used by the Beada tests of crates/ip-panels. From
// this folder: dotnet build -c Release, then dotnet bin/Release/net8.0/oracle-beada.dll
using System;
using System.IO;
using System.Reflection;
using LibUsbDotNet.Main;
using OracleBeada;

var dir = args.Length > 0 ? args[0] : "../../../crates/ip-panels/tests/data";
Directory.CreateDirectory(dir);

// The stand-in enums must carry the numbers of the real library.
var packages = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".nuget/packages");
var real = Assembly.LoadFrom(Path.Combine(packages, "libusbdotnet/2.2.75/lib/netstandard2.0/LibUsbDotNet.LibUsbDotNet.dll"));
foreach (var (type, name, expected) in new (string, string, byte)[]
{
    ("WriteEndpointID", "Ep01", (byte)WriteEndpointID.Ep01), ("WriteEndpointID", "Ep02", (byte)WriteEndpointID.Ep02),
    ("ReadEndpointID", "Ep01", (byte)ReadEndpointID.Ep01), ("ReadEndpointID", "Ep02", (byte)ReadEndpointID.Ep02),
})
{
    var value = Convert.ToByte(Enum.Parse(real.GetType($"LibUsbDotNet.Main.{type}", true)!, name));
    Console.WriteLine($"{type}.{name} = 0x{value:x2}");
    if (value != expected) throw new InvalidOperationException($"{type}.{name}: stand-in has 0x{expected:x2}");
}

File.WriteAllLines(Path.Combine(dir, "messages.txt"), Vectors.Messages());
File.WriteAllLines(Path.Combine(dir, "formats.txt"), Vectors.Formats());
File.WriteAllLines(Path.Combine(dir, "models.txt"), Vectors.Models());
File.WriteAllLines(Path.Combine(dir, "brightness.txt"), Vectors.Brightness());
File.WriteAllLines(Path.Combine(dir, "pacing.txt"), Vectors.Pacing());
File.WriteAllLines(Path.Combine(dir, "frame_times.txt"), Vectors.FrameTimes());
File.WriteAllLines(Path.Combine(dir, "matching.txt"), Vectors.Matching());
File.WriteAllLines(Path.Combine(dir, "parser.txt"), ParserVectors.Lines());
File.WriteAllLines(Path.Combine(dir, "sessions.txt"), await Sessions.Run());
