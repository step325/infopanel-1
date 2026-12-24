// Charts, shape, guide and group: defaults, non-default values of every property, and
// one file holding every type of the program.
using System.Collections.Generic;
using InfoPanel.Drawing;
using InfoPanel.Enums;
using InfoPanel.Models;

internal static class ShapeValues
{
    private static T Based<T>(T item) where T : DisplayItem
    {
        item.Name = "Named"; item.Hidden = true; item.X = -7; item.Y = 2147483647;
        item.IsLocked = true; item.Rotation = 270;
        return item;
    }

    private static T Charted<T>(T item) where T : ChartDisplayItem
    {
        Based(item);
        item.SensorName = "CPU Package"; item.SensorType = SensorType.Libre;
        item.HwInfoRemoteIndex = 2; item.Id = 4294967295; item.Instance = 1;
        item.EntryId = 134217728; item.LibreSensorId = "/amdcpu/0/load/0";
        item.PluginSensorId = "/plugin/x"; item.ValueType = SensorValueType.MIN;
        item.MinValue = -5; item.MaxValue = 250; item.AutoValue = true;
        item.Width = 320; item.Height = 64; item.FlipX = true; item.Frame = false;
        item.FrameColor = "#80112233"; item.Background = false; item.BackgroundColor = "123456";
        item.Color = "#abc"; item.ThresholdColor = "#FFFF00"; item.Threshold2Color = "#00FF00";
        return item;
    }

    private static GraphDisplayItem Graph()
    {
        var item = Charted(new GraphDisplayItem());
        item.Threshold = 60.5; item.Threshold2 = 1E+20;
        item.Type = GraphDisplayItem.GraphType.HISTOGRAM; item.Thickness = 5; item.Step = 9;
        item.Fill = false; item.FillColor = "#80FF0000";
        return item;
    }

    private static BarDisplayItem Bar()
    {
        var item = Charted(new BarDisplayItem());
        item.Gradient = false; item.GradientColor = "#112233"; item.CornerRadius = 7;
        return item;
    }

    private static DonutDisplayItem Donut()
    {
        var item = Charted(new DonutDisplayItem());
        item.Threshold = -0.5;
        item.Radius = 60; item.Thickness = 22; item.Span = 270;
        return item;
    }

    private static ShapeDisplayItem Shape()
    {
        var item = Based(new ShapeDisplayItem());
        item.Type = ShapeDisplayItem.ShapeType.Star; item.Width = 250; item.Height = -80;
        item.CornerRadius = 4; item.ShowFrame = false; item.FrameThickness = 2;
        item.FrameColor = "red"; item.ShowFill = false; item.FillColor = "#01020304";
        item.ShowGradient = false; item.GradientColor = "#111111"; item.GradientColor2 = "";
        item.GradientType = GradientType.Spiral; item.GradientAngle = -90;
        item.GradientAnimationSpeed = 0;
        return item;
    }

    private static GuideDisplayItem Guide()
    {
        var item = Based(new GuideDisplayItem());
        item.Length = 640; item.Color = "#112233";
        return item;
    }

    private static GroupDisplayItem Group()
    {
        var inner = new GroupDisplayItem { Name = "Inner" };
        inner.DisplayItems.Add(Shape());
        inner.DisplayItems.Add(new GroupDisplayItem { Name = "Empty" });
        var item = Based(new GroupDisplayItem());
        item.IsExpanded = false;
        item.DisplayItems.Add(new TextDisplayItem { Name = "first" });
        item.DisplayItems.Add(inner);
        item.DisplayItems.Add(Donut());
        return item;
    }

    private static List<DisplayItem> One(DisplayItem item) => new() { item };

    // The fifteen types of the program, three of them inside nested groups too.
    private static List<DisplayItem> Every() => new()
    {
        new TextDisplayItem(), new SensorDisplayItem(), new ClockDisplayItem(),
        new CalendarDisplayItem(), new TableSensorDisplayItem(), new ImageDisplayItem(),
        new HttpImageDisplayItem(), new SensorImageDisplayItem(), new GaugeDisplayItem(),
        Graph(), Bar(), Donut(), Shape(), Guide(), Group(),
    };

    public static (string, List<DisplayItem>)[] All => new[]
    {
        ("graph_default", One(new GraphDisplayItem())),
        ("graph_custom", One(Graph())),
        ("bar_default", One(new BarDisplayItem())),
        ("bar_custom", One(Bar())),
        ("donut_default", One(new DonutDisplayItem())),
        ("donut_custom", One(Donut())),
        ("shape_default", One(new ShapeDisplayItem())),
        ("shape_custom", One(Shape())),
        ("guide_default", One(new GuideDisplayItem())),
        ("guide_custom", One(Guide())),
        ("group_default", One(new GroupDisplayItem())),
        ("group_custom", One(Group())),
        ("every_type", Every()),
    };
}
