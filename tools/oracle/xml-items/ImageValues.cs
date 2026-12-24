// Image and gauge items: defaults, non-default values of every property, and the
// images a gauge holds.
using System.Collections.Generic;
using InfoPanel.Enums;
using InfoPanel.Models;

internal static class ImageValues
{
    private static T Based<T>(T item) where T : DisplayItem
    {
        item.Name = "Named"; item.Hidden = true; item.X = -7; item.Y = 2147483647;
        item.IsLocked = true; item.Rotation = 270;
        return item;
    }

    private static T Pictured<T>(T item) where T : ImageDisplayItem
    {
        Based(item);
        item.Type = ImageDisplayItem.ImageType.RTSP; item.FilePath = "C:\\pics\\a & b.png";
        item.RelativePath = true; item.RtspUrl = "RTSP://camera/1";
        item.Cache = false; item.RefreshInterval = 30; item.Scale = 150; item.Layer = true;
        item.LayerColor = "#80112233"; item.ShowPanel = true; item.Volume = 40;
        item.Width = 320; item.Height = 64;
        return item;
    }

    private static ImageDisplayItem Image()
    {
        var item = Pictured(new ImageDisplayItem());
        item.HttpUrl = "https://example.test/i.png";
        return item;
    }

    private static HttpImageDisplayItem Http(string plugin)
    {
        var item = Pictured(new HttpImageDisplayItem());
        item.SensorName = "Cover"; item.SensorType = SensorType.Plugin;
        item.HwInfoRemoteIndex = 2; item.Id = 4294967295; item.Instance = 1;
        item.EntryId = 134217728; item.LibreSensorId = "/lpc/0/fan/1";
        item.PluginSensorId = plugin; item.ValueType = SensorValueType.AVERAGE;
        return item;
    }

    private static SensorImageDisplayItem SensorImage()
    {
        var item = Pictured(new SensorImageDisplayItem());
        item.SensorName = "CPU Package"; item.SensorType = SensorType.Libre;
        item.HwInfoRemoteIndex = 2; item.Id = 4294967295; item.Instance = 1;
        item.EntryId = 134217728; item.LibreSensorId = "/amdcpu/0/temperature/2";
        item.PluginSensorId = "/plugin/x"; item.ValueType = SensorValueType.MIN;
        item.Threshold1 = -0.5; item.Threshold2 = 1E+20;
        item.HttpUrl = "http://example.test/i.png";
        return item;
    }

    private static GaugeDisplayItem Gauge()
    {
        var item = Based(new GaugeDisplayItem());
        item.SensorName = "GPU Load"; item.SensorType = SensorType.Libre;
        item.HwInfoRemoteIndex = 2; item.Id = 4294967295; item.Instance = 1;
        item.EntryId = 134217728; item.LibreSensorId = "/gpu/0/load/0";
        item.PluginSensorId = "/plugin/x"; item.FlipX = true; item.ValueType = SensorValueType.MAX;
        item.MinValue = -12.5; item.MaxValue = 1E-05; item.Scale = 50;
        item.AnimationSpeed = 7.25; item.Width = 200; item.Height = 100;
        item.Images.Add(Image());
        item.Images.Add(new ImageDisplayItem { Name = "frame.png", FilePath = "frame.png", RelativePath = true });
        item.Images.Add(new ImageDisplayItem());
        return item;
    }

    // The program only puts plain images in a gauge; the serializer accepts more.
    private static GaugeDisplayItem DerivedImages()
    {
        var item = new GaugeDisplayItem();
        item.Images.Add(new SensorImageDisplayItem());
        item.Images.Add(new HttpImageDisplayItem());
        return item;
    }

    private static List<DisplayItem> One(DisplayItem item) => new() { item };

    public static (string, List<DisplayItem>)[] All => new[]
    {
        ("image_default", One(new ImageDisplayItem())),
        ("image_custom", One(Image())),
        ("image_empty_texts", One(new ImageDisplayItem { FilePath = "", RtspUrl = "", HttpUrl = "" })),
        ("http_default", One(new HttpImageDisplayItem())),
        ("http_custom", One(Http("/plugin/url"))),
        ("http_plugin_image", One(Http("/plugin/image"))),
        ("sensor_image_default", One(new SensorImageDisplayItem())),
        ("sensor_image_custom", One(SensorImage())),
        ("gauge_default", One(new GaugeDisplayItem())),
        ("gauge_custom", One(Gauge())),
        ("gauge_derived_images", One(DerivedImages())),
    };
}
