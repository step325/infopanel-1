using System.Text;

/// <summary>What .NET decodes for the Windows ANSI code pages.</summary>
internal static class CodePages
{
    public static IEnumerable<string> Dump()
    {
        foreach (var page in new[] { 874, 1250, 1251, 1252, 1253, 1254, 1255, 1256, 1257, 1258 })
        {
            var encoding = Encoding.GetEncoding(page);
            var points = Enumerable.Range(0, 256)
                .Select(b => ((int)encoding.GetString([(byte)b])[0]).ToString("X4"));
            yield return string.Join('\t', "single", page, string.Join(' ', points));
        }

        foreach (var (page, text) in new[] { (932, "温度 ℃"), (936, "温度 ℃"), (949, "온도 ℃"), (950, "溫度 ℃"), (65001, "温度 °C") })
        {
            var bytes = Encoding.GetEncoding(page).GetBytes(text);
            yield return string.Join('\t', "multi", page, Convert.ToHexString(bytes), Encoding.GetEncoding(page).GetString(bytes));
        }
    }
}
