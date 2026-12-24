using System.Globalization;

foreach (var name in new[] { "", "it-IT" })
{
    CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo(name);
    Console.WriteLine($"culture '{name}'");
    foreach (var value in new[] { 41.5, 42.0, 41.25, 41.256, 41.001, 0.004, -0.004, -12.5, 1234567.0, double.NaN })
    {
        Console.WriteLine($"  {value.ToString("R", CultureInfo.InvariantCulture)} -> {value.ToFormattedString()}");
    }
}

// The preview of DateTimeProperties.UpdatePreview, for the time the tests use.
CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
var now = new DateTime(2024, 12, 25, 15, 45, 30);
foreach (var format in new[] { "hh:mm:ss tt", "HH:mm", "HH:mmss", "dd/MM/yyyy", "yyyy-MM-dd", "%" })
{
    try
    {
        Console.WriteLine($"{format} -> {now.ToString(format)}");
    }
    catch (FormatException)
    {
        Console.WriteLine($"{format} -> Invalid format");
    }
}

// InfoPanel/Extensions/DoubleExtensions.cs, as it is.
public static class DoubleExtensions
{
    public static string ToFormattedString(this double value, string format = "F2")
    {
        // Check if the value is a whole number
        if (value == Math.Truncate(value))
        {
            // If it's a whole number, format without decimals
            return value.ToString("F0");
        }
        else
        {
            // Otherwise, format with up to two decimal places
            return value.ToString(format).TrimEnd('0').TrimEnd('.');
        }
    }
}
