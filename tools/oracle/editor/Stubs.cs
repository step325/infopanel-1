// Stand-ins for what the model files and the copied functions use but the editing does
// not depend on: WPF types, sensor readers, the image cache and text measurement.
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Collections.ObjectModel;
using System.Linq;
using InfoPanel.Models;

namespace System.Windows
{
    public struct Point
    {
        public double X;
        public double Y;
        public Point(double x, double y) { X = x; Y = y; }
    }
    public class RoutedEventArgs { }
}

namespace System.Windows.Controls
{
    public class ContextMenu { public object PlacementTarget; }
    public class MenuItem { public object Parent; }
    public class FrameworkElement { public object DataContext; }
}

namespace System.Windows.Data
{
    public class FilterEventArgs { public object Item; public bool Accepted; }
}

namespace SkiaSharp
{
    public class SKFontManager
    {
        public static SKFontManager Default { get; } = new SKFontManager();
        // The real default is the first family installed on the PC. Fixed to the font
        // of the profile below, which is the same one on an untouched PC.
        public string[] GetFontFamilies() => new[] { "Segoe UI" };
    }
}

namespace InfoPanel.Extensions
{
    internal static class Unused { }
}

namespace InfoPanel
{
    // No image is ever loaded.
    internal static class Cache
    {
        public sealed class Loaded { public int Width = 0; public int Height = 0; }

        public static Loaded GetLocalImage(Models.ImageDisplayItem item, bool initialise) => null;

        public static void InvalidateImage(string path) { }
    }

    // What SharedModel keeps: one profile and its items. The undo snapshots and the
    // change notifications of the program are left out.
    public partial class SharedModel
    {
        public static SharedModel Instance = new();
        public ObservableCollection<DisplayItem> DisplayItems = new();
        public Profile SelectedProfile = new();
        public GroupDisplayItem DragHoverGroup;

        public void AccessDisplayItems(Action<ObservableCollection<DisplayItem>> action) => action(DisplayItems);

        public void AccessDisplayItems(Profile profile, Action<ObservableCollection<DisplayItem>> action) => action(DisplayItems);

        public ImmutableList<DisplayItem> GetProfileDisplayItemsCopy(Profile profile) => DisplayItems.ToImmutableList();

        private void PushUndoSnapshot(Profile profile, ObservableCollection<DisplayItem> displayItems) { }

        private void UpdateLastStateSnapshot() { }

        private void OnPropertyChanged(string name) { }
    }
}

namespace InfoPanel.Drawing
{
    internal class SkiaGraphics
    {
        public static SkiaGraphics FromEmpty(float fontScale) => new SkiaGraphics();

        public (float, float) MeasureString(string text, string font, string style, int size,
            bool bold, bool italic, bool underline, bool strikeout, bool wrap, bool ellipsis,
            int width, int height = 0) => (0, 0);
    }
}

namespace InfoPanel.Models
{
    public partial class Profile
    {
        public Guid Guid { get; set; }
        public float FontScale { get; set; }
        public string Font { get; set; } = "Segoe UI";
        public int FontSize { get; set; } = 33;
        public string Color { get; set; } = "#FF112233";
        public int Width { get; set; } = 801;
        public int Height { get; set; } = 480;
    }

    internal class SensorReader
    {
        public static SensorReading? ReadHwInfoSensor(int remote, uint id, uint instance, uint entry) => null;
        public static SensorReading? ReadLibreSensor(string id) => null;
        public static SensorReading? ReadPluginSensor(string id) => id == "/plugin/table"
            ? new SensorReading((System.Data.DataTable)null, "0:50|1:70", null)
            : null;
    }
}

namespace InfoPanel
{
    // The rows of the sensor trees, with what the actions read from them.
    public class SensorTreeItem { public string Name; public string Unit = string.Empty; }

    public class HwInfoSensorItem : SensorTreeItem
    {
        public uint ParentId; public uint ParentInstance; public uint SensorId; public int RemoteIndex;
    }

    public class LibreSensorItem : SensorTreeItem { public string SensorId; }

    public class PluginSensorItem : SensorTreeItem { public string SensorId; }
}
