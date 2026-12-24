using System;
using System.IO;
using System.Linq;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: XmlItems <output directory>");
    return 1;
}

var output = Directory.CreateDirectory(args[0]).FullName;
string At(string name) => Path.Combine(output, name);

foreach (var (suffix, custom) in new[] { ("default", false), ("custom", true) })
{
    Files.Write(At($"text_{suffix}.xml"), Values.Text(custom));
    Files.Write(At($"sensor_{suffix}.xml"), Values.Sensor(custom));
    Files.Write(At($"clock_{suffix}.xml"), Values.Clock(custom));
    Files.Write(At($"calendar_{suffix}.xml"), Values.Calendar(custom));
    Files.Write(At($"table_{suffix}.xml"), Values.Table(custom));
}
Files.Write(At("escaping.xml"), Values.Escaping());
Files.Write(At("escaping_lf.xml"), Values.Escaping(), "\n");
Files.Write(At("empty_list.xml"), new());
Unknown.Write(At("unknown.xml"), "\r\n");
foreach (var (name, items) in ImageValues.All.Concat(ShapeValues.All)) Files.Write(At($"{name}.xml"), items);
Colors.Write(At("layer_colors.tsv"));

var bodies = ReadCases.All.Concat(ImageCases.All).Concat(ChartCases.All)
    .Select(c => (c.Key, ReadCases.Root + c.Value + "</ArrayOfDisplayItem>"));
foreach (var (name, document) in bodies.Concat(NamespaceCases.All.Select(c => (c.Key, c.Value))))
{
    var input = At($"read_{name}.in.xml");
    File.WriteAllText(input, document);
    try
    {
        Files.Write(At($"read_{name}.out.xml"), Files.Read(input), "\n");
    }
    catch (InvalidOperationException error)
    {
        File.WriteAllText(At($"read_{name}.out.xml"), "error");
        Console.WriteLine($"{name}: refused: {error.InnerException?.GetType().Name}");
    }
}
Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
