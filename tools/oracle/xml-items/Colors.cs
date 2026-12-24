// Which texts the setter of LayerColor accepts (SKColor.Parse), and what it keeps.
using System.IO;
using System.Text;
using InfoPanel.Models;

internal static class Colors
{
    private static readonly string[] Inputs =
    {
        "#123", "123", "#1234", "#12345", "#123456", "123456", "#1234567", "#12345678",
        "#123456789", "#aBcDeF", "", "#", "##123456", "###123", " #123456", "#123456 ",
        " 123456 ", "# 123456", "# 12345", "#12345 ", "#12 456", "#\t123456", "#123456\n",
        "\u00a0#123456", "#\u00a0123456", "#1234\u00a0", "#12345g", "#gggggg", "red",
        "#\t12345", "#\n12345", "#  1234", "# 1234567", "#\t12", "#-12345", "+12345", "+123456", "0x123456", "#0x1234", "#１２３", "# 12", "# 123", "#12 ",
    };

    private const string Default = "#77FFFFFF";

    private static string Escape(string text) => text.Replace("\t", "\\t").Replace("\n", "\\n");

    public static void Write(string path)
    {
        var lines = new StringBuilder();
        foreach (var input in Inputs)
        {
            var item = new ImageDisplayItem { LayerColor = input };
            var kept = item.LayerColor == Default ? "refused" : "accepted";
            lines.Append(Escape(input)).Append('\t').Append(kept).Append('\n');
        }
        File.WriteAllText(path, lines.ToString(), new UTF8Encoding(false));
    }
}
