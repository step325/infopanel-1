using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;

namespace Oracle;

internal sealed class Tsv(string header)
{
    private readonly StringBuilder _text = new(header + "\n");

    public void Row(params object[] fields) => _text.Append(string.Join('\t', fields.Select(Field))).Append('\n');

    public void Save(string path) => File.WriteAllText(path, _text.ToString());

    public static string Number(double value) => value.ToString("R", CultureInfo.InvariantCulture);

    public static string Escape(string text) => text.Replace("\\", "\\\\").Replace("\t", "\\t")
        .Replace("\n", "\\n").Replace("\r", "\\r").Replace("\v", "\\v").Replace("\f", "\\f").Replace("\0", "\\0");

    private static string Field(object value) => value switch
    {
        double d => Number(d),
        float f => Number(f),
        bool b => b ? "1" : "0",
        string s => Escape(s),
        _ => Convert.ToString(value, CultureInfo.InvariantCulture)!,
    };

    public static void Culture(string name) => CultureInfo.CurrentCulture =
        name == "invariant" ? CultureInfo.InvariantCulture : new CultureInfo(name, false);

    public static T Pick<T>(Random random, IReadOnlyList<T> from) => from[random.Next(from.Count)];
}
