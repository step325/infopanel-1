// Documents whose namespace declarations are not the ones .NET writes: the type of an
// item follows the namespace of the attribute, whatever its prefix.
using System.Collections.Generic;

internal static class NamespaceCases
{
    private const string Xsi = "http://www.w3.org/2001/XMLSchema-instance";
    private const string Xsd = "http://www.w3.org/2001/XMLSchema";
    private const string Declaration = "<?xml version=\"1.0\" encoding=\"utf-8\"?>";

    private static string List(string namespaces, string body) =>
        $"<ArrayOfDisplayItem {namespaces}>{body}</ArrayOfDisplayItem>";

    public static Dictionary<string, string> All => new()
    {
        ["prefix"] = List($"xmlns:i=\"{Xsi}\"",
            "<DisplayItem i:type=\"TextDisplayItem\"><Name>a</Name><Extra i:nil=\"true\" /></DisplayItem>"
            + "<DisplayItem i:type=\"GraphDisplayItem\"><Threshold i:nil=\"true\" />"
            + "<Threshold2>5</Threshold2></DisplayItem>"),
        // What this port writes back for "prefix": .NET has to read it the same way.
        ["prefix_rewritten"] = string.Join("\n",
            Declaration,
            $"<ArrayOfDisplayItem xmlns:i=\"{Xsi}\" xmlns:xsi=\"{Xsi}\" xmlns:xsd=\"{Xsd}\">",
            "  <DisplayItem xsi:type=\"TextDisplayItem\">",
            "    <Name>a</Name>",
            "    <Extra i:nil=\"true\" />",
            "  </DisplayItem>",
            "  <DisplayItem xsi:type=\"GraphDisplayItem\">",
            "    <Threshold xsi:nil=\"true\" />",
            "    <Threshold2>5</Threshold2>",
            "  </DisplayItem>",
            "</ArrayOfDisplayItem>"),
    };
}
