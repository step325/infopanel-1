using Oracle;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: Casing <output directory>");
    return 1;
}

var output = Directory.CreateDirectory(args[0]).FullName;
Tsv.Write(output, "casing_map.tsv", Casing.Map());
Tsv.Write(output, "casing_text.tsv", Casing.Texts());
Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
