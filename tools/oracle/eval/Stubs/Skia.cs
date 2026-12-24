// The few SkiaSharp types the linked files name. Paths only remember their points.
using System;
using System.Collections.Generic;

namespace SkiaSharp
{
    public record struct SKPoint(float X, float Y);

    public record struct SKSize(float Width, float Height);

    public record struct SKRect(float Left, float Top, float Right, float Bottom)
    {
        public float Width => Right - Left;
        public float Height => Bottom - Top;
        public void Inflate(float x, float y) { Left -= x; Top -= y; Right += x; Bottom += y; }
    }

    public record struct SKColor(string Text)
    {
        public static SKColor Parse(string text) => new(text);
        public static bool TryParse(string text, out SKColor color) { color = new(text); return true; }
    }

    public static class SKColors { public static SKColor Transparent => new("#00000000"); }

    public class SKRoundRect(SKRect rect, float radius)
    {
        public SKRect Rect = rect;
        public float Radius = radius;
    }

    public class SKPath : IDisposable
    {
        public readonly List<SKPoint> Points = [];
        public SKRect? Round;
        public SKPath() { }
        public SKPath(SKPath other) { Points.AddRange(other.Points); }
        public void MoveTo(float x, float y) => Points.Add(new(x, y));
        public void MoveTo(SKPoint point) => Points.Add(point);
        public void LineTo(float x, float y) => Points.Add(new(x, y));
        public void LineTo(SKPoint point) => Points.Add(point);
        public void Close() { }
        public void AddRoundRect(SKRoundRect rect) => Round = rect.Rect;
        public void AddRect(SKRect rect) { }
        public void Dispose() { }
    }

    public class SKFontManager
    {
        public static SKFontManager Default { get; } = new();
        public string[] GetFontFamilies() => ["Arial"];
    }
}
