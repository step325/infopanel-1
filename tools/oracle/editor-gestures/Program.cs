using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: editor-gestures <output directory>");
    return 1;
}

var output = Directory.CreateDirectory(args[0]).FullName;
void Save(string name, IEnumerable<string> lines) =>
    File.WriteAllText(Path.Combine(output, name), string.Concat(lines.Select(line => line + "\n")));

Save("hits.tsv", Cases.Hits());
Save("clicks.tsv", Cases.Clicks());
Save("moves.tsv", Cases.Moves());
Save("keys.tsv", Cases.Keys());
Save("interrupted.tsv", Cases.Interrupted());
Save("foreground.tsv", Programs.Rows());

Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
