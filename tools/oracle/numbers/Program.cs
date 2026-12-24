using System.Globalization;
using Oracle;

if (args.Length < 1)
{
    Console.Error.WriteLine("usage: Numbers <output directory> [random count]");
    return 1;
}

var count = args.Length > 1 ? int.Parse(args[1], CultureInfo.InvariantCulture) : 300;
var output = Directory.CreateDirectory(args[0]).FullName;

Tsv.Write(output, "cultures.tsv", FormatCases.Cultures());
Tsv.Write(output, "format.tsv", FormatCases.Format(count));
Tsv.Write(output, "xml_write.tsv", XmlCases.Writes(count));
Tsv.Write(output, "xml_read.tsv", XmlCases.Reads());
Tsv.Write(output, "math.tsv", MathCases.Rows(count));
Tsv.Write(output, "format_long.tsv", LongFormats.Rows());
Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
