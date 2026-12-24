// Documents .NET did not write: what the program reads from them, as it would save it.
using System.Collections.Generic;

internal static class ReadCases
{
    public const string Root = "<ArrayOfDisplayItem xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">";

    private static string Item(string type, string body) =>
        $"<DisplayItem xsi:type=\"{type}\">{body}</DisplayItem>";

    public static Dictionary<string, string> All => new()
    {
        ["no_elements"] = Item("TextDisplayItem", "") + Item("SensorDisplayItem", "")
            + Item("ClockDisplayItem", "") + Item("CalendarDisplayItem", "")
            + Item("TableSensorDisplayItem", ""),
        ["any_order"] = Item("SensorDisplayItem",
            "<DivisionToggle>1</DivisionToggle><Color>#111111</Color><Y> 5 </Y><Name>n</Name>"
            + "<Future><X>9</X></Future><Hidden>1</Hidden><Threshold1>INF</Threshold1>"
            + "<Threshold2>-INF</Threshold2><AdditionModifier>NaN</AdditionModifier>"),
        ["duplicates"] = Item("TextDisplayItem",
            "<X>1</X><X>2</X><Name>a</Name><Name>b</Name><FontSize>30</FontSize><FontSize>40</FontSize>"),
        ["value_type_last_wins"] = Item("SensorDisplayItem",
            "<ValueType>MIN</ValueType><_valueType>MAX</_valueType>")
            + Item("TableSensorDisplayItem", "<_valueType>MIN</_valueType><ValueType>MAX</ValueType>"),
        ["setters"] = Item("TextDisplayItem",
            "<FontSize>0</FontSize><GlowRadius>50</GlowRadius><Color>abc</Color>")
            + Item("SensorDisplayItem", "<FontSize>-3</FontSize><GlowRadius>1</GlowRadius>"
                + "<Color /><Threshold1Color>FF00FF</Threshold1Color><Threshold2Color />")
            + Item("ClockDisplayItem", "<Format>\\</Format>")
            + Item("CalendarDisplayItem", "<Format></Format>"),
        ["whitespace_text"] = Item("TextDisplayItem", "<Name>   </Name><Font></Font><FontStyle> a </FontStyle>"),
        ["invalid_calendar"] = Item("CalendarDisplayItem", "<Format>\\</Format>"),
        ["invalid_number"] = Item("TextDisplayItem", "<X>ten</X>"),
        ["empty_number"] = Item("TextDisplayItem", "<Width />"),
        ["unknown_enum"] = Item("SensorDisplayItem", "<SensorType>Hwmon</SensorType>"),
        ["spaced_enum"] = Item("SensorDisplayItem", "<SensorType> Libre </SensorType>"),
    };
}
