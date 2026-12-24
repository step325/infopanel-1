// Prints what the original C# does with sensor readings, so that crates/ip-eval can be
// compared with it. Argument: the repository root.
using System;
using System.IO;
using Oracle;

var root = args.Length > 0 ? args[0] : "../../..";
var eval = Path.Combine(root, "crates/ip-eval/tests/data");
Directory.CreateDirectory(eval);
SensorCases.Write(Path.Combine(eval, "sensor_text.tsv"));
TableCases.Write(Path.Combine(eval, "table.tsv"));
ChartCases.Write(Path.Combine(eval, "chart.tsv"));
GaugeCases.Write(Path.Combine(eval, "gauge.tsv"));
GaugeCases.WriteShown(Path.Combine(eval, "sensor_image.tsv"));
DateCases.Write(Path.Combine(eval, "dates.tsv"));
ParseCases.Write(Path.Combine(root, "crates/ip-dotnet/tests/data/parse_any.tsv"));
Console.WriteLine("written");
