using System.IO;
using System.Linq;
using System.Text;
using SkiaSharp;

namespace InfoPanel.Drawing;

/// <summary>Colors, font names and font styles of values.tsv: what SkiaSharp and the C# say.</summary>
internal static class Values
{
    public static void Dump(string folder)
    {
        var output = new StringBuilder();
        foreach (var row in Table.Read(Path.Combine(folder, "values.tsv")))
        {
            var input = row[1].Replace("\\t", "\t");
            var result = row[0] switch
            {
                "color" => SKColor.TryParse(input, out var color) ? ((uint)color).ToString("X8") : "invalid",
                "base" => SkiaGraphics.ExtractBaseFamilyName(input),
                "styles" => Styles(input),
                _ => throw new System.NotSupportedException(row[0]),
            };
            output.Append($"{row[0]}\t{row[1]}\t{result}\n");
        }
        File.WriteAllText(Path.Combine(folder, "values.out.tsv"), output.ToString());
    }

    private static string Styles(string family)
    {
        using var set = SKFontManager.Default.GetFontStyles(family);
        return string.Join("|", Enumerable.Range(0, set.Count).Select(set.GetStyleName));
    }
}
