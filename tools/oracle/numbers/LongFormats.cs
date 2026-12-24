using System.Globalization;

namespace Oracle;

/// Precisions beyond the last non zero decimal a double can have (1074).
internal static class LongFormats
{
    private static readonly (string Format, double Value)[] Cases =
    [
        ("F1101", double.Epsilon), ("F1101", -1.5), ("N1101", 1234.5), ("F70000", 1.5),
        ("F70000", 0.1), ("N70000", -1234567.25), ("F65536", 0.0), ("F1000000000", 1.5),
        ("N1000000000", 1.5),
    ];

    /// Rows of (format, value, length of the result, result without its final zeros), with
    /// "!" for both when .NET throws FormatException.
    public static IEnumerable<string[]> Rows() => Cases.Select(c =>
    {
        try
        {
            var text = c.Value.ToString(c.Format, CultureInfo.InvariantCulture);
            var length = text.Length.ToString(CultureInfo.InvariantCulture);
            return new[] { c.Format, Tsv.Bits(c.Value), length, text.TrimEnd('0') };
        }
        catch (FormatException)
        {
            return new[] { c.Format, Tsv.Bits(c.Value), "!", "!" };
        }
    });
}
