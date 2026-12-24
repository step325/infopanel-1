// The creation handlers of CommonActions.xaml.cs, SensorActions.xaml.cs and
// PluginSensors.xaml.cs: their object initialisers, unchanged, one per button and source.
using System.Collections.Generic;
using InfoPanel;
using InfoPanel.Enums;
using InfoPanel.Models;

internal static class Created
{
    public static readonly HwInfoSensorItem HwInfo = new()
    {
        Name = "CPU Package", Unit = "°C", ParentId = 4026531840, ParentInstance = 1,
        SensorId = 16777216, RemoteIndex = 2,
    };

    public static readonly LibreSensorItem Libre = new() { Name = "GPU Core", Unit = "MHz", SensorId = "/gpu/0/clock/0" };

    public static readonly PluginSensorItem Plugin = new() { Name = "Drives", Unit = "GB", SensorId = "/plugin/table" };

    public static List<DisplayItem> Plain(Profile selectedProfile) => new()
    {
        new TextDisplayItem("Custom Text", selectedProfile)
        {
            Font = selectedProfile.Font,
            FontSize = selectedProfile.FontSize,
            Color = selectedProfile.Color
        },
        new ImageDisplayItem("Image", selectedProfile),
        new ClockDisplayItem("Clock", selectedProfile)
        {
            Font = selectedProfile.Font,
            FontSize = selectedProfile.FontSize,
            Color = selectedProfile.Color,
            Uppercase = true
        },
        new CalendarDisplayItem("Calendar", selectedProfile)
        {
            Font = selectedProfile.Font,
            FontSize = selectedProfile.FontSize,
            Color = selectedProfile.Color,
            Uppercase = true
        },
        new ShapeDisplayItem("Shape", selectedProfile),
        new GroupDisplayItem { Name = "New Group", },
        new GuideDisplayItem("Guide", selectedProfile)
        {
            X = selectedProfile.Width / 2,
            Y = selectedProfile.Height / 2,
            Length = System.Math.Min(selectedProfile.Width, selectedProfile.Height)
        },
    };

    public static List<DisplayItem> FromHwInfo(Profile selectedProfile, HwInfoSensorItem hwInfoItem) => new()
    {
        new SensorDisplayItem(hwInfoItem.Name, selectedProfile, hwInfoItem.ParentId, hwInfoItem.ParentInstance, hwInfoItem.SensorId)
        {
            HwInfoRemoteIndex = hwInfoItem.RemoteIndex,
            Font = selectedProfile.Font,
            FontSize = selectedProfile.FontSize,
            Color = selectedProfile.Color,
            Unit = hwInfoItem.Unit,
        },
        new GraphDisplayItem(hwInfoItem.Name, selectedProfile, GraphDisplayItem.GraphType.LINE,
            hwInfoItem.ParentId, hwInfoItem.ParentInstance, hwInfoItem.SensorId)
        { HwInfoRemoteIndex = hwInfoItem.RemoteIndex },
        new BarDisplayItem(hwInfoItem.Name, selectedProfile, hwInfoItem.ParentId, hwInfoItem.ParentInstance, hwInfoItem.SensorId)
        { HwInfoRemoteIndex = hwInfoItem.RemoteIndex },
        new DonutDisplayItem(hwInfoItem.Name, selectedProfile, hwInfoItem.ParentId, hwInfoItem.ParentInstance, hwInfoItem.SensorId)
        { HwInfoRemoteIndex = hwInfoItem.RemoteIndex },
        new GaugeDisplayItem(hwInfoItem.Name, selectedProfile, hwInfoItem.ParentId, hwInfoItem.ParentInstance, hwInfoItem.SensorId)
        { HwInfoRemoteIndex = hwInfoItem.RemoteIndex },
        new SensorImageDisplayItem(hwInfoItem.Name, selectedProfile, hwInfoItem.ParentId, hwInfoItem.ParentInstance, hwInfoItem.SensorId)
        {
            HwInfoRemoteIndex = hwInfoItem.RemoteIndex,
            Width = 100,
            Height = 100,
        },
    };

    public static List<DisplayItem> FromLibre(Profile selectedProfile, LibreSensorItem libreItem) => new()
    {
        new SensorDisplayItem(libreItem.Name, selectedProfile, libreItem.SensorId)
        {
            Font = selectedProfile.Font,
            FontSize = selectedProfile.FontSize,
            Color = selectedProfile.Color,
            Unit = libreItem.Unit,
        },
        new GraphDisplayItem(libreItem.Name, selectedProfile, GraphDisplayItem.GraphType.LINE, libreItem.SensorId),
        new BarDisplayItem(libreItem.Name, selectedProfile, libreItem.SensorId),
        new DonutDisplayItem(libreItem.Name, selectedProfile, libreItem.SensorId),
        new GaugeDisplayItem(libreItem.Name, selectedProfile, libreItem.SensorId),
        new SensorImageDisplayItem(libreItem.Name, selectedProfile, libreItem.SensorId)
        {
            Width = 100,
            Height = 100,
        },
        // A hardware node of the Libre tree, added as a plain text.
        new TextDisplayItem("Radeon", selectedProfile)
        {
            Font = selectedProfile.Font,
            FontSize = selectedProfile.FontSize,
            Color = selectedProfile.Color
        },
    };

    public static List<DisplayItem> FromPlugin(Profile selectedProfile, PluginSensorItem pluginItem)
    {
        var table = new TableSensorDisplayItem(pluginItem.Name, selectedProfile, pluginItem.SensorId);
        if (SensorReader.ReadPluginSensor(pluginItem.SensorId) is SensorReading sensorReading && sensorReading.ValueTableFormat is string format)
        {
            table.TableFormat = format;
        }
        return new()
        {
            new SensorDisplayItem(pluginItem.Name, selectedProfile)
            {
                SensorType = SensorType.Plugin,
                PluginSensorId = pluginItem.SensorId,
                Font = selectedProfile.Font,
                FontSize = selectedProfile.FontSize,
                Color = selectedProfile.Color,
                Unit = pluginItem.Unit,
            },
            new GraphDisplayItem(pluginItem.Name, selectedProfile, GraphDisplayItem.GraphType.LINE)
            {
                PluginSensorId = pluginItem.SensorId,
                SensorType = SensorType.Plugin
            },
            new BarDisplayItem(pluginItem.Name, selectedProfile)
            {
                PluginSensorId = pluginItem.SensorId,
                SensorType = SensorType.Plugin
            },
            new DonutDisplayItem(pluginItem.Name, selectedProfile)
            {
                PluginSensorId = pluginItem.SensorId,
                SensorType = SensorType.Plugin
            },
            new GaugeDisplayItem(pluginItem.Name, selectedProfile)
            {
                PluginSensorId = pluginItem.SensorId,
                SensorType = SensorType.Plugin
            },
            new SensorImageDisplayItem(pluginItem.Name, selectedProfile)
            {
                Width = 100,
                Height = 100,
                PluginSensorId = pluginItem.SensorId,
                SensorType = SensorType.Plugin
            },
            new HttpImageDisplayItem(pluginItem.Name, selectedProfile)
            {
                Width = 100,
                Height = 100,
                PluginSensorId = pluginItem.SensorId,
                SensorType = SensorType.Plugin
            },
            table,
        };
    }
}
