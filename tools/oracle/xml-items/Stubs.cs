// Stand-ins for what the linked model files use but XmlSerializer never touches.
using System;
using System.Collections.Generic;
using InfoPanel.Models;
using SkiaSharp;

namespace System.Windows
{
    public struct Point { public double X; public double Y; }
}

namespace SkiaSharp
{
    public struct SKSize
    {
        public SKSize(float width, float height) { Width = width; Height = height; }
        public float Width; public float Height;
    }

    public struct SKRect
    {
        public SKRect(float left, float top, float right, float bottom) { }
        public float MidX => 0; public float MidY => 0;
        public float Width => 0; public float Height => 0;
        public void Inflate(float x, float y) { }
    }

    public class SKFontManager
    {
        public static SKFontManager Default { get; } = new SKFontManager();
        // The real default is the first family installed on the PC: fixed here.
        public string[] GetFontFamilies() => new[] { "Arial" };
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
    public class Profile
    {
        public Guid Guid { get; set; }
        public float FontScale { get; set; }
    }

    internal class SensorReader
    {
        public static SensorReading? ReadHwInfoSensor(int remote, uint id, uint instance, uint entry) => null;
        public static SensorReading? ReadLibreSensor(string id) => null;
        public static SensorReading? ReadPluginSensor(string id) => null;
    }

    // The other concrete types: DisplayItem.cs names them, and the serializer is given
    // the same fifteen types as in the program.
    public class StubItem : DisplayItem
    {
        public override string EvaluateText() => "";
        public override string EvaluateColor() => "";
        public override (string, string) EvaluateTextAndColor() => ("", "");
        public override SKSize EvaluateSize() => default;
        public override SKRect EvaluateBounds() => default;
        public override object Clone() => this;
    }

    public class GroupDisplayItem : StubItem { public List<DisplayItem> DisplayItems = new(); }
    public class GaugeDisplayItem : StubItem { public List<DisplayItem> Images = new(); }
    public class BarDisplayItem : StubItem { }
    public class GraphDisplayItem : StubItem { }
    public class DonutDisplayItem : StubItem { }
    public class SensorImageDisplayItem : StubItem { }
    public class ImageDisplayItem : StubItem { }
    public class HttpImageDisplayItem : StubItem { }
    public class ShapeDisplayItem : StubItem { }
    public class GuideDisplayItem : StubItem { }
}
