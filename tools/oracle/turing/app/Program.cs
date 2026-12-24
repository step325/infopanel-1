// Writes the expected values of the Turing USB and Lian Li tests of crates/ip-panels.
// From this folder, in a time zone away from UTC so that local and UTC time differ:
//   dotnet build -c Release && TZ=Asia/Kolkata dotnet bin/Release/net8.0/oracle-turing.dll
using System;
using System.IO;
using System.Runtime.Loader;
using LibUsbDotNet.Main;
using OracleTuring;

var data = args.Length > 0 ? args[0] : "../../../../crates/ip-panels/tests/data/cipher";
var assets = args.Length > 1 ? args[1] : "../../../../crates/ip-panels/src/lianli/assets";
Directory.CreateDirectory(data);
Directory.CreateDirectory(assets);
if (TimeZoneInfo.Local.GetUtcOffset(DateTime.Now) == TimeSpan.Zero)
    throw new InvalidOperationException("run with a TZ away from UTC");

// The stand-in enums must carry the numbers of the real library.
var packages = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".nuget/packages");
var real = new AssemblyLoadContext("real", true)
    .LoadFromAssemblyPath(Path.Combine(packages, "libusbdotnet/2.2.75/lib/netstandard2.0/LibUsbDotNet.LibUsbDotNet.dll"));
foreach (var (type, name, expected) in new (string, string, int)[]
{
    ("ErrorCode", "None", (int)ErrorCode.None), ("ErrorCode", "IoTimedOut", (int)ErrorCode.IoTimedOut),
    ("ReadEndpointID", "Ep01", (int)ReadEndpointID.Ep01), ("WriteEndpointID", "Ep01", (int)WriteEndpointID.Ep01),
})
{
    var value = Convert.ToInt32(Enum.Parse(real.GetType($"LibUsbDotNet.Main.{type}", true)!, name));
    Console.WriteLine($"{type}.{name} = {value}");
    if (value != expected) throw new InvalidOperationException($"{type}.{name}: stand-in has {expected}");
}

File.WriteAllLines(Path.Combine(data, "turing_packets.txt"), Vectors.Turing());
File.WriteAllLines(Path.Combine(data, "lianli_packets.txt"), Vectors.LianLi());
File.WriteAllLines(Path.Combine(data, "times.txt"), Vectors.Times());
File.WriteAllLines(Path.Combine(data, "models.txt"), Vectors.Models());
File.WriteAllLines(Path.Combine(data, "jpeg_lengths.txt"), Images.JpegLengths());
Images.WriteClearLayers(assets);
File.WriteAllLines(Path.Combine(data, "sessions.txt"), await Sessions.Run());
