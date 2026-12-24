// Writes into the folder given what the original does with the files of the plugins.
// Run on Linux: the line ends of File.WriteAllLines are the one thing that differs from
// Windows, so the writer is given the Windows one here.
using System.IO.Compression;
using System.Text;
using System.Text.Json;

var outFolder = args[0];
var work = Directory.CreateTempSubdirectory("plugin-files-").FullName;
var json = new JsonSerializerOptions { WriteIndented = true };
var result = new Dictionary<string, object?>
{
    ["ini"] = Cases.Ini(work),
    ["lines"] = Cases.ReadLines(work),
    ["written"] = Cases.WriteLines(work),
    ["versions"] = Cases.Versions(),
    ["zips"] = Cases.Zips(work),
};
File.WriteAllText(Path.Combine(outFolder, "plugin-files.json"),
    JsonSerializer.Serialize(result, json) + "\n");
Cases.Fixtures(work, outFolder);
Directory.Delete(work, true);
