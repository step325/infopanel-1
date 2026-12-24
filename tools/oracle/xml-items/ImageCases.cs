// Image and gauge documents .NET did not write, read by the real setters.
using System.Collections.Generic;

internal static class ImageCases
{
    private static string Item(string type, string body) =>
        $"<DisplayItem xsi:type=\"{type}\">{body}</DisplayItem>";

    private static string Image(string body) => Item("ImageDisplayItem", body);

    public static Dictionary<string, string> All => new()
    {
        ["image_no_elements"] = Image("") + Item("HttpImageDisplayItem", "")
            + Item("SensorImageDisplayItem", "") + Item("GaugeDisplayItem", ""),
        ["image_setters"] = Image("<ReadOnly>true</ReadOnly><RtspUrl>ftp://x</RtspUrl>"
                + "<HttpUrl>HTTPS://x</HttpUrl><RefreshInterval>-5</RefreshInterval><LayerColor>123456</LayerColor>")
            + Image("<RtspUrl>RTSPS://x</RtspUrl><HttpUrl>HTTP://x</HttpUrl><LayerColor>nope</LayerColor>")
            + Image("<RtspUrl>rtsps://x</RtspUrl><HttpUrl>https://x</HttpUrl><LayerColor />")
            + Image("<RtspUrl></RtspUrl><HttpUrl>rtsp://x</HttpUrl>"),
        ["image_both_intervals"] = Image("<RefreshIntervalSeconds>30</RefreshIntervalSeconds><RefreshInterval>10</RefreshInterval>"),
        ["image_linux_interval"] = Image("<RefreshIntervalSeconds>30</RefreshIntervalSeconds>"),
        ["http_fixed_members"] = Item("HttpImageDisplayItem",
            "<Type>FILE</Type><ReadOnly>false</ReadOnly><HttpUrl>http://old.test/</HttpUrl>"),
        ["gauge_images"] = Item("GaugeDisplayItem", "<Images><ImageDisplayItem><Scale>80</Scale>"
            + "<FilePath>b.png</FilePath></ImageDisplayItem><Stranger>x</Stranger><ImageDisplayItem /></Images>"),
        ["gauge_bad_image"] = Item("GaugeDisplayItem",
            "<Images><ImageDisplayItem><Scale>big</Scale></ImageDisplayItem></Images>"),
    };
}
