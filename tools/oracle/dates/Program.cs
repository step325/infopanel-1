using System.Globalization;
using Oracle;

if (args.Length < 1)
{
    Console.Error.WriteLine("usage: Dates <output directory> [random format count] [all]");
    return 1;
}

var count = args.Length > 1 ? int.Parse(args[1], CultureInfo.InvariantCulture) : 600;
var output = Directory.CreateDirectory(args[0]).FullName;
if (args.Length > 2 && args[2] == "all")
{
    Cultures.UseEveryCulture();
}

Tsv.Write(output, "date_cultures.tsv", Cultures.Rows());
Tsv.Write(output, "date_format.tsv", Tables.Rows(Moments.Edges, Formats.Explicit()));
Tsv.Write(output, "date_calendar.tsv", Tables.Rows(Moments.Months, Formats.Calendar));
Tsv.Write(output, "date_random.tsv", Tables.Rows(Moments.Random, Formats.Fuzz(count)));
Tsv.Write(output, "date_other_calendars.tsv", Calendars.Rows());
Tsv.Write(output, "persian_new_year.tsv", Calendars.PersianNewYears());
Tsv.Write(output, "casing_map.tsv", Casing.Map());
Tsv.Write(output, "casing_text.tsv", Casing.Texts());
Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
