using System.Text;
using InfoPanel.Sensors.Libre;

// Hosts LibreHardwareMonitorLib for the Rust program: commands on standard input, one JSON
// message per line on standard output, logs on standard error. With "--simulate" it serves a
// fixed made up computer instead, to try the program where the library cannot open one.
var encoding = new UTF8Encoding(encoderShouldEmitUTF8Identifier: false);
var output = new StreamWriter(Console.OpenStandardOutput(), encoding) { AutoFlush = true, NewLine = "\n" };
// The protocol owns standard output: whatever else prints goes to the error stream.
Console.SetOut(Console.Error);

var commands = new CommandQueue(new StreamReader(Console.OpenStandardInput(), encoding));
return new Host(output, commands, args.Contains("--simulate")).Run();
