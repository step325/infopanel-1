using System.Collections.Generic;
using InfoPanel.ViewModels.Components;

internal static class Dumps
{
    // tree depth name icon details
    public static void Add(List<string> rows, string tree, IEnumerable<TreeItem> items, int depth = 0)
    {
        foreach (var item in items)
        {
            var icon = item.Icon is null ? "" : item.Icon[(item.Icon.LastIndexOf('/') + 1)..];
            var details = item switch
            {
                HwInfoSensorItem s => $"{s.RemoteIndex},{s.ParentId},{s.ParentInstance},{s.SensorId}",
                LibreSensorItem s => s.SensorId,
                PluginSensorItem s => s.SensorId,
                _ => "",
            };
            rows.Add($"{tree}\t{depth}\t{item.Name}\t{icon}\t{details}");
            Add(rows, tree, item.Children, depth + 1);
        }
    }
}
