// Writes the expected values used by the MS9132 and serial JPEG tests of
// crates/ip-panels. From this folder: dotnet build -c Release, then
// dotnet bin/Release/net8.0/oracle-jonsbo.dll
using System.IO;
using OracleJonsbo;

var root = args.Length > 0 ? args[0] : "../../../crates/ip-panels/tests/data";
var ms9132 = Path.Combine(root, "ms9132");
var serial = Path.Combine(root, "jpeg_serial");
Directory.CreateDirectory(ms9132);
Directory.CreateDirectory(serial);

File.WriteAllLines(Path.Combine(ms9132, "edid.txt"), Ms9132Cases.Edid());
File.WriteAllLines(Path.Combine(ms9132, "ds339.txt"), await Ms9132Cases.Ds339());
File.WriteAllLines(Path.Combine(ms9132, "vmax.txt"), await Ms9132Cases.Vmax());
File.WriteAllLines(Path.Combine(ms9132, "linux.txt"), Linux.Lines());
File.WriteAllLines(Path.Combine(serial, "protocol.txt"), SerialCases.Protocol());
File.WriteAllLines(Path.Combine(serial, "sessions.txt"), await SerialCases.Sessions());
