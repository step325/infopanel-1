using System;
using System.IO;
using System.Reflection;
using System.Text;
using Topten.RichTextKit;

namespace InfoPanel.Drawing;

/// <summary>
/// Writes the code points RichTextKit counts as spaces, which never start a font
/// fallback. Read from the classes of the library itself, one range per line.
/// </summary>
internal static class Spaces
{
    public static void Dump(string folder)
    {
        const BindingFlags Any = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Static;
        var classes = typeof(TextBlock).Assembly.GetType("Topten.RichTextKit.UnicodeClasses", true)!;
        var group = classes.GetMethod("BoundaryGroup", Any)!;
        var output = new StringBuilder("# first\tlast (hexadecimal), BoundaryGroup == Space\n");
        var start = -1;
        for (var point = 0; point <= 0x110000; point++)
        {
            var space = point <= 0x10FFFF && group.Invoke(null, new object[] { point })!.ToString() == "Space";
            if (space && start < 0) start = point;
            if (space || start < 0) continue;
            output.Append($"{start:X4}\t{point - 1:X4}\n");
            start = -1;
        }
        File.WriteAllText(Path.Combine(folder, "spaces.tsv"), output.ToString());
    }
}
