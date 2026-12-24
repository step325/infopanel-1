using System.Globalization;
using System.Security;
using System.Xml.Serialization;

namespace Oracle;

/// What XmlSerializer itself writes and accepts for the simple types.
internal static class XmlCases
{
    public static IEnumerable<string[]> Writes(int count)
    {
        var values = Values.Edges.Concat(Values.Random(count)).ToArray();
        foreach (var value in values)
        {
            yield return ["d", Tsv.Bits(value), Text(new DoubleBox { V = value })];
        }

        float[] extra = [1e7f, 1e8f, 1e9f, 16777216f, 123456.78f, 1.1f, 3.3333333f, float.Epsilon];
        foreach (var value in values.Select(v => (float)v).Concat(extra))
        {
            yield return ["f", Tsv.Bits(value), Text(new FloatBox { V = value })];
        }
    }

    public static IEnumerable<string[]> Reads() =>
        ReadInputs.Numbers.Select(i => Read<DoubleBox>("double", i, b => Tsv.Bits(b.V)))
            .Concat(ReadInputs.Numbers.Select(i => Read<FloatBox>("float", i, b => Tsv.Bits(b.V))))
            .Concat(ReadInputs.Booleans.Select(i => Read<BoolBox>("bool", i, b => b.V ? "true" : "false")))
            .Concat(ReadInputs.Integers.Select(i => Read<IntBox>("int", i, b => Invariant(b.V))))
            .Concat(ReadInputs.Integers.Select(i => Read<UIntBox>("uint", i, b => Invariant(b.V))))
            .Concat(ReadInputs.Integers.Select(i => Read<LongBox>("long", i, b => Invariant(b.V))))
            .Concat(ReadInputs.Integers.Select(i => Read<ByteBox>("byte", i, b => Invariant(b.V))))
            .Concat(ReadInputs.Guids.Select(i => Read<GuidBox>("guid", i, b => b.V.ToString())));

    private static string Invariant(IFormattable value) =>
        value.ToString(null, CultureInfo.InvariantCulture);

    private static string Text<T>(T box)
    {
        var writer = new StringWriter();
        new XmlSerializer(typeof(T)).Serialize(writer, box);
        var xml = writer.ToString();
        var start = xml.IndexOf("<V>", StringComparison.Ordinal) + 3;
        return xml[start..xml.IndexOf("</V>", StringComparison.Ordinal)];
    }

    private static string[] Read<T>(string type, string input, Func<T, string> show)
    {
        var element = SecurityElement.Escape(input).Replace("\r", "&#13;");
        var xml = $"<{typeof(T).Name}><V>{element}</V></{typeof(T).Name}>";
        try
        {
            var box = (T)new XmlSerializer(typeof(T)).Deserialize(new StringReader(xml))!;
            return [type, input, "ok", show(box)];
        }
        catch (InvalidOperationException)
        {
            return [type, input, "err", ""];
        }
    }
}
