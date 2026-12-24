// Writes the expected values of the serial Turing tests of crates/ip-panels, by
// running the original task and the original library against a fake port.
// From this folder: dotnet build -c Release, then
//   dotnet bin/Release/net8.0/oracle-turing-serial.dll
using System.IO;
using OracleTuringSerial;

var data = args.Length > 0 ? args[0] : "../../../../crates/ip-panels/tests/data/turing_serial";
Directory.CreateDirectory(data);
File.WriteAllLines(Path.Combine(data, "sessions.txt"), await Scripts.All());
File.WriteAllLines(Path.Combine(data, "light.txt"), Lights.Lines());
