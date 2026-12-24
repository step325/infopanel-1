// The made up sensors go to `sensors.tsv`, the trees the program builds of them to
// `trees.tsv`: depth, name, icon file, and for a leaf what identifies the sensor.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using InfoPanel;
using InfoPanel.Monitors;
using InfoPanel.ViewModels.Components;
using InfoPanel.Views.Components;
using LibreHardwareMonitor.Hardware;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: editor-trees <output directory>");
    return 1;
}

var output = Directory.CreateDirectory(args[0]).FullName;
void Save(string name, IEnumerable<string> lines) =>
    File.WriteAllText(Path.Combine(output, name), string.Concat(lines.Select(line => line + "\n")));

var sensors = new List<string>();
var trees = new List<string>();

foreach (var remote in new[] { -1, 1 })
{
    Sources.HwInfo(remote, sensors);
    var view = new HwInfoSensors();
    view.Load(remote);
    Dumps.Add(trees, $"hwinfo{remote}", view.ViewModel.Sensors);
}

Sources.Libre(sensors);
var libre = new LibreSensors();
libre.Load();
Dumps.Add(trees, "libre", libre.ViewModel.Sensors);

Sources.Plugins(sensors);
var plugins = new PluginSensors();
plugins.Load();
Dumps.Add(trees, "plugin", plugins.ViewModel.Sensors);

Save("sensors.tsv", sensors);
Save("trees.tsv", trees);
Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
