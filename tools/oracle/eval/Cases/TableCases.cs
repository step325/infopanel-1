using System;
using System.Data;
using System.Linq;
using InfoPanel.Drawing;
using InfoPanel.Models;

namespace Oracle;

/// What `PanelDraw.DrawTableSensorDisplay` draws; the line height is 10 and the table at (0, 0).
internal static class TableCases
{
    private static readonly string[][] Rows =
    [
        ["t:Disk C", "n:45.67:%", "n:100:°C"], ["t:Disk D", "n:0.02:%", "n:-3.25:GB"], ["t:", "n:99.95:%", "t:x"],
    ];

    public static void Write(string path)
    {
        var tsv = new Tsv("culture\tformat\tmax_rows\theader\tright\trows\tout");
        var formats = new[] { "0:10|1:10|2:10|3:10", "2:30|0:50", "1:5|x:3|0:7", "9:10|1:20", "", "0:10:1|1", " 1 : 8 |+2:4", "0:-20|1:30" };
        foreach (var culture in new[] { "invariant", "it-IT" })
            foreach (var format in formats)
                Case(tsv, culture, format, 10, true, true, 3);
        Case(tsv, "en-US", "0:10|1:20", 2, false, false, 3);
        Case(tsv, "en-US", "0:10|1:20", 0, true, false, 3);
        Case(tsv, "en-US", "0:10|1:20", -1, true, false, 3);
        Case(tsv, "en-US", "1:20|0:4", 10, true, true, 0);
        tsv.Save(path);
    }

    private static void Case(Tsv tsv, string culture, string format, int maxRows, bool header, bool right, int rows)
    {
        Tsv.Culture(culture);
        var table = new DataTable();
        for (var c = 0; c < 3; c++) table.Columns.Add($"Col {c}", typeof(InfoPanel.Plugins.IPluginData));
        foreach (var row in Rows.Take(rows)) table.Rows.Add(row.Select(cell => (object)Input.Cell(cell)).ToArray());
        var item = new TableSensorDisplayItem { TableFormat = format, MaxRows = maxRows, ShowHeader = header, RightAlign = right, Color = "#1" };
        var graphics = new SkiaGraphics();
        PanelDraw.DrawTableSensorDisplay(graphics, item, 0, 0, 1, item.Color, table);
        var calls = graphics.Calls.Select(c => $"{c.Numbers[0]},{c.Numbers[1]},{c.Numbers[2]},{c.Numbers[3]},{c.Text}");
        var input = string.Join(";", Rows.Take(rows).Select(r => string.Join("|", r)));
        tsv.Row(culture, format, maxRows, header, right, input, string.Join(";", calls));
    }
}
