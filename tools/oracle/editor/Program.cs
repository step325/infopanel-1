using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using InfoPanel;
using InfoPanel.Models;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: editor <output directory>");
    return 1;
}

var output = Directory.CreateDirectory(args[0]).FullName;
void Save(string name, IEnumerable<string> lines) =>
    File.WriteAllText(Path.Combine(output, name), string.Concat(lines.Select(line => line + "\n")));

Save("operations.tsv", Scenarios.Operations());
Save("drags.tsv", Scenarios.Drags());
Save("search.tsv", Scenarios.Searches());

var profile = new Profile();
var created = Created.Plain(profile)
    .Concat(Created.FromHwInfo(profile, Created.HwInfo))
    .Concat(Created.FromLibre(profile, Created.Libre))
    .Concat(Created.FromPlugin(profile, Created.Plugin))
    .ToList();
Files.Write(Path.Combine(output, "created.xml"), created, "\n");

foreach (var (name, sensor) in new (string, SensorTreeItem)[]
    { ("hwinfo", Created.HwInfo), ("libre", Created.Libre), ("plugin", Created.Plugin) })
{
    var items = Created.Plain(profile)
        .Concat(Created.FromPlugin(profile, new PluginSensorItem { Name = "Old", SensorId = "/plugin/old" }))
        .ToList();
    foreach (var item in items) new ReplaceOracle().Run(sensor, item);
    Files.Write(Path.Combine(output, $"replaced_{name}.xml"), items, "\n");
}

Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
