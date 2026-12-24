// The scripted cases: every item and every pair of a few lists, against every button.
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Linq;
using InfoPanel;
using InfoPanel.Models;

internal static class Scenarios
{
    private static readonly string[] Lists =
    {
        "a b c",
        "a G[b c] d",
        "a G![b c] d",
        "G[b] a H[] c",
        "a H![] G[b c d]",
        "G[a] H[b]",
        "a! b~ G~[c d!]",
    };

    private static ObservableCollection<DisplayItem> Load(string tree, string selection)
    {
        SharedModel.Instance = new SharedModel { DisplayItems = Trees.Parse(tree) };
        var items = SharedModel.Instance.DisplayItems;
        Trees.Select(items, selection.Split(','));
        return items;
    }

    private static IEnumerable<string> Selections(string tree)
    {
        var names = Trees.Flatten(Trees.Parse(tree)).Select(item => item.Name).ToList();
        var pairs = names.SelectMany((one, i) => names.Skip(i + 1).Select(two => $"{one},{two}"));
        return new[] { "-" }.Concat(names).Concat(pairs);
    }

    public static IEnumerable<string> Operations()
    {
        foreach (var tree in Lists)
            foreach (var selection in Selections(tree))
                foreach (var operation in new[] { "up", "down", "top", "end", "delete", "duplicate", "add", "group" })
                {
                    var single = !selection.Contains(',');
                    // The buttons to the ends are enabled with one item only.
                    if ((operation is "top" or "end") && !single) continue;
                    var items = Load(tree, selection);
                    new Buttons().Run(operation);
                    yield return $"{tree}\t{selection}\t{operation}\t{Trees.Dump(items)}";
                }
    }

    public static IEnumerable<string> Drags()
    {
        // No selection drags everything a group shows: there the crate differs.
        const string tree = "a G[b@100,0 c@120,0] H[d@200,0] e@300,0 I![f@400,0] J~[g@500,0]";
        var moves = new[] { (1, 0), (100, 0), (105, 5), (120, 0), (200, 0), (300, 0), (400, 0), (500, 0), (-100, 0), (0, 500) };
        foreach (var selection in new[] { "a", "b", "c", "e", "f", "a,e", "b,e", "a,b", "c,e", "G,a" })
            foreach (var (dx, dy) in moves)
            {
                var items = Load(tree, selection);
                new DragOracle().Run(dx, dy);
                yield return $"{tree}\t{selection}\t{dx},{dy}\t{Trees.Dump(items)}";
            }
    }

    public static IEnumerable<string> Searches()
    {
        const string tree = "CPU_Load:sensor gpu_temp:graph Fans[case_fan:gauge pump:sensorimage] " +
            "Clock:clock Today:calendar wall:image web:http Drives:table ring:donut fill:bar " +
            "Title:text line:guide Sensor_box Empty[]";
        var queries = new[]
        {
            "", " ", "cpu", "CPU load", "load cpu", "sensor", "cpu sensor", "graph", "temp graph",
            "fan", "fans", "case", "group", "gauge", "image", "http image", "sensor image",
            "clock", "calendar", "table", "donut", "bar", "text", "guide", "shape", "a", "zz",
        };
        foreach (var query in queries)
        {
            var items = Trees.Parse(tree);
            var visible = new ListOracle().Visible(items, query).Select(item => item.Name.Replace(' ', '_'));
            yield return $"{tree}\t{query}\t{string.Join(" ", visible)}";
        }
        // Letters outside ASCII: a capital sigma that ends a word is one of them.
        const string greek = "ΟΔΟΣΑ οδοσ_Β ΟΔΟΣ:graph ÉTÉ G[ΝΗΣΟΣ]";
        foreach (var query in new[] { "ΟΔΟ", "ΟΔΟΣ", "οδοσ", "ΟΔΟΣΑ", "été", "ΝΗΣΟΣ" })
        {
            var visible = new ListOracle().Visible(Trees.Parse(greek), query).Select(item => item.Name.Replace(' ', '_'));
            yield return $"{greek}\t{query}\t{string.Join(" ", visible)}";
        }
    }
}
