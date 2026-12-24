// Chart, shape, guide and group documents .NET did not write, read by the real setters.
using System.Collections.Generic;

internal static class ChartCases
{
    private static string Item(string type, string body) =>
        $"<DisplayItem xsi:type=\"{type}\">{body}</DisplayItem>";

    private static string Graph(string body) => Item("GraphDisplayItem", body);

    private static string Donut(string body) => Item("DonutDisplayItem", body);

    private static string Group(string body) => Item("GroupDisplayItem", body);

    private const string Size = "<Width>90</Width><Height>70</Height>";

    public static Dictionary<string, string> All => new()
    {
        ["chart_no_elements"] = Graph("") + Item("BarDisplayItem", "") + Donut("")
            + Item("ShapeDisplayItem", "") + Item("GuideDisplayItem", "") + Group(""),
        ["chart_setters"] = Graph("<Width>0</Width><Height>-1</Height><FrameColor>nope</FrameColor>"
                + "<BackgroundColor>123456</BackgroundColor><Color /><ThresholdColor>#</ThresholdColor>"
                + "<Threshold2Color>abc</Threshold2Color><Thickness>0</Thickness><Step>-2</Step>"
                + "<FillColor>12</FillColor>")
            + Item("BarDisplayItem", "<Color>123</Color><GradientColor>445566</GradientColor>"
                + "<FrameColor>FF000000</FrameColor><CornerRadius>-4</CornerRadius>")
            + Donut("<Thickness>0</Thickness><Span>0</Span>") + Donut("<Span>361</Span>")
            + Donut("<Span>1</Span>")
            + Item("ShapeDisplayItem", "<Width>0</Width><FrameColor>abc</FrameColor>")
            + Item("GuideDisplayItem", "<Length>-5</Length><Color>abc</Color>"),
        ["donut_radius"] = Donut("<Width>101</Width><Height>101</Height><Radius>50</Radius>")
            + Donut("<Width>400</Width><Height>50</Height><Radius>200</Radius>")
            + Donut("<Radius>30</Radius>") + Donut("<Width>101</Width><Height>80</Height>")
            + Donut(Size + "<Radius>0</Radius>") + Donut(Size + "<Radius>-4</Radius>")
            + Donut("<Radius>30</Radius>" + Size)
            + Donut("<Width>90</Width><Radius>30</Radius><Height>70</Height>")
            + Donut("<Radius>30</Radius><Width>0</Width>")
            + Donut(Size + "<Radius>1500000000</Radius>")
            + Donut(Size + "<Radius>-1500000000</Radius>")
            + Donut(Size + "<Radius>30</Radius><Radius>40</Radius>"),
        ["threshold_nil"] = Graph("<Threshold xsi:nil=\"true\" /><Threshold2>5</Threshold2>")
            + Graph("<Threshold xsi:nil=\"1\" /><Threshold2 xsi:nil=\"false\">7</Threshold2>")
            + Graph("<Threshold xsi:nil=\"true\">5</Threshold><Threshold2 xsi:nil=\" true \" />")
            + Graph("<Threshold>NaN</Threshold><Threshold2>-INF</Threshold2>"),
        ["threshold_empty"] = Graph("<Threshold />"),
        ["threshold_not_nil_empty"] = Graph("<Threshold xsi:nil=\"false\" />"),
        ["fraction_in_chart_range"] = Graph("<MinValue>12.5</MinValue>"),
        ["unknown_shape"] = Item("ShapeDisplayItem", "<Type>Blob</Type>"),
        ["group_count"] = Group("<DisplayItems>" + Item("TextDisplayItem", "") + "<Stranger />"
                + "</DisplayItems><DisplayItemsCount>7</DisplayItemsCount>")
            + Group("<DisplayItemsCount>7</DisplayItemsCount><DisplayItems>"
                + Item("TextDisplayItem", "") + "</DisplayItems><IsExpanded>false</IsExpanded>"),
        ["group_children_setters"] = Group("<DisplayItems>"
            + Donut("<Width>101</Width><Height>101</Height><Radius>50</Radius>")
            + Group("<DisplayItems>" + Item("TextDisplayItem", "<Color>abc</Color>") + "</DisplayItems>")
            + "</DisplayItems><DisplayItemsCount>2</DisplayItemsCount>"),
    };
}
