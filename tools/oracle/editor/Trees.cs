// The short form of a list of items the scenarios are written in, shared with the tests
// of the crate: `name!~@x,y` is a locked and hidden shape at x,y, `name[...]` a group.
// Names hold `_` for a space, and `name:kind` picks another class than the shape.
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Linq;
using System.Text;
using InfoPanel.Models;

internal static class Trees
{
    public static ObservableCollection<DisplayItem> Parse(string text)
    {
        var at = 0;
        return List(text, ref at);
    }

    private static ObservableCollection<DisplayItem> List(string text, ref int at)
    {
        var items = new ObservableCollection<DisplayItem>();
        while (at < text.Length && text[at] != ']')
        {
            if (text[at] == ' ') { at++; continue; }
            var start = at;
            while (at < text.Length && text[at] != ' ' && text[at] != '[' && text[at] != ']') at++;
            var word = text[start..at];
            var group = at < text.Length && text[at] == '[';
            var item = Item(word, group);
            if (group)
            {
                at++;
                foreach (var child in List(text, ref at)) ((GroupDisplayItem)item).DisplayItems.Add(child);
                at++;
            }
            items.Add(item);
        }
        return items;
    }

    private static DisplayItem Item(string word, bool group)
    {
        var parts = word.Split('@');
        var head = parts[0].Split(':');
        var name = head[0].TrimEnd('!', '~').Replace('_', ' ');
        DisplayItem item = group ? new GroupDisplayItem() : Kind(head.Length > 1 ? head[1] : "shape");
        item.Name = name;
        item.Hidden = parts[0].Contains('~');
        item.IsLocked = parts[0].Contains('!');
        var position = parts.Length > 1 ? parts[1].Split(',').Select(int.Parse).ToArray() : new[] { 0, 0 };
        item.X = position[0];
        item.Y = position[1];
        if (item is ShapeDisplayItem shape) { shape.Width = 10; shape.Height = 10; }
        return item;
    }

    private static DisplayItem Kind(string kind) => kind switch
    {
        "text" => new TextDisplayItem(),
        "sensor" => new SensorDisplayItem(),
        "table" => new TableSensorDisplayItem(),
        "clock" => new ClockDisplayItem(),
        "calendar" => new CalendarDisplayItem(),
        "image" => new ImageDisplayItem(),
        "http" => new HttpImageDisplayItem(),
        "sensorimage" => new SensorImageDisplayItem(),
        "graph" => new GraphDisplayItem(),
        "bar" => new BarDisplayItem(),
        "donut" => new DonutDisplayItem(),
        "gauge" => new GaugeDisplayItem(),
        "guide" => new GuideDisplayItem(),
        _ => new ShapeDisplayItem(),
    };

    public static List<DisplayItem> Flatten(IEnumerable<DisplayItem> items) => items
        .SelectMany(item => item is GroupDisplayItem group ? group.DisplayItems.Prepend(item) : new[] { item })
        .ToList();

    // The tree with `*` on what an operation would act on: a selected group hides its
    // children.
    public static string Dump(IEnumerable<DisplayItem> items, bool covered = false)
    {
        var parts = items.Select(item =>
        {
            var text = new StringBuilder(item.Name.Replace(' ', '_'));
            if (item.IsLocked) text.Append('!');
            if (item.Hidden) text.Append('~');
            if (item.Selected && !covered) text.Append('*');
            if (item.X != 0 || item.Y != 0) text.Append($"@{item.X},{item.Y}");
            if (item is GroupDisplayItem group)
                text.Append('[').Append(Dump(group.DisplayItems, covered || item.Selected)).Append(']');
            return text.ToString();
        });
        return string.Join(" ", parts);
    }

    // Selects the named items as a click in the list does: a group with its children.
    public static void Select(IEnumerable<DisplayItem> items, IEnumerable<string> names)
    {
        foreach (var item in Flatten(items).Where(item => names.Contains(item.Name)).ToList())
        {
            item.Selected = true;
            if (item is GroupDisplayItem group)
                foreach (var child in group.DisplayItems) child.Selected = true;
        }
    }
}
