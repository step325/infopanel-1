using System.Globalization;
using System.Text;

namespace Oracle;

/// Tab separated output with a minimal escaping the Rust tests undo.
internal static class Tsv
{
    public static void Write(string directory, string name, IEnumerable<string[]> rows)
    {
        var text = new StringBuilder();
        foreach (var row in rows)
        {
            text.Append(string.Join('\t', row.Select(Escape))).Append('\n');
        }

        File.WriteAllText(Path.Combine(directory, name), text.ToString(), new UTF8Encoding(false));
    }

    public static string Bits(double value) =>
        BitConverter.DoubleToUInt64Bits(value).ToString("x16", CultureInfo.InvariantCulture);

    public static string Bits(float value) =>
        BitConverter.SingleToUInt32Bits(value).ToString("x8", CultureInfo.InvariantCulture);

    private static string Escape(string field) => field
        .Replace("\\", "\\\\")
        .Replace("\t", "\\t")
        .Replace("\n", "\\n")
        .Replace("\r", "\\r");
}
