using SkiaSharp;
using Topten.RichTextKit;

namespace InfoPanel.Drawing;

/// <summary>What the copied code takes from the rest of the program.</summary>
internal partial class SkiaGraphics(SKCanvas canvas, float fontScale)
{
    public readonly SKCanvas Canvas = canvas;
    public readonly float FontScale = fontScale;
    public TextBlock? LastBlock;
    public float LastX;
    private static readonly Log Logger = new();

    private sealed class Log
    {
        public void Debug(string message, params object[] values) { }
        public void Information(string message, params object[] values) { }
        public void Warning(string message, params object[] values) { }
    }
}

internal static class Clock
{
    public static long UtcMilliseconds;
}

/// <summary>The properties of the C# TextDisplayItem, with its defaults.</summary>
internal class TextDisplayItem
{
    public string Name = "DisplayItem";
    public bool Hidden;
    public int X = 100;
    public int Y = 100;
    public int Rotation;
    public string Font = "Arial";
    public string FontStyle = "";
    public int FontSize = 20;
    public bool Bold, Italic, Underline, Strikeout, RightAlign, CenterAlign, Marquee, GlowEnabled;
    public bool Wrap = true;
    public bool Ellipsis = true;
    public int Width, Height;
    public int MarqueeSpeed = 50;
    public int MarqueeSpacing = 40;
    public int GlowRadius = 8;
    public string GlowColor = "#000000";
    public string GlowBlendMode = "SrcOver";
    public string Color = "#000000";
}
