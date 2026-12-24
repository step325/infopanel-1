using System.Globalization;

var at = new DateTime(2026, 12, 24, 15, 5, 0, DateTimeKind.Local);
foreach (var name in new[] { "es-ES", "nl-NL", "de-AT", "de-CH", "it-CH", "fr-CH", "fr-CA", "pt-BR" })
{
    var culture = CultureInfo.GetCultureInfo(name);
    var n = culture.NumberFormat;
    var d = culture.DateTimeFormat;
    var number = string.Format(culture, "{0:0.0}", 27.4);
    var date = at.ToString("dddd dd/MM/yyyy hh:mm tt", culture);
    Console.WriteLine($"{name}: {number} | {date}");
    Console.WriteLine($"  decimal={n.NumberDecimalSeparator} group={n.NumberGroupSeparator} digits={n.NumberDecimalDigits}");
    Console.WriteLine($"  date={d.DateSeparator} time={d.TimeSeparator} am={d.AMDesignator} pm={d.PMDesignator}");
    Console.WriteLine($"  short={d.ShortDatePattern} long={d.LongDatePattern} full={d.FullDateTimePattern}");
}
