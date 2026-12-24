// Writes the expected values used by the Thermalright tests of crates/ip-panels.
// From this folder: dotnet build -c Release, then
// dotnet bin/Release/net8.0/oracle-thermalright.dll
using System;
using System.IO;
using OracleThermalright;

var dir = args.Length > 0 ? args[0] : "../../../crates/ip-panels/tests/data/thermalright";
Directory.CreateDirectory(dir);

File.WriteAllLines(Path.Combine(dir, "models.txt"), Tables.Models());
File.WriteAllLines(Path.Combine(dir, "lookups.txt"), Tables.Lookups());
File.WriteAllLines(Path.Combine(dir, "chizhu_sessions.txt"), await Sessions.ChiZhu());
File.WriteAllLines(Path.Combine(dir, "trofeo_sessions.txt"), await Sessions.Trofeo());
File.WriteAllLines(Path.Combine(dir, "ly_sessions.txt"), await Sessions.Ly());
File.WriteAllLines(Path.Combine(dir, "ali_sessions.txt"), await Sessions.Ali());
File.WriteAllLines(Path.Combine(dir, "scsi_sessions.txt"), await Sessions.Scsi());
File.WriteAllLines(Path.Combine(dir, "scsi_blocks.txt"), Sessions.Cdbs());
