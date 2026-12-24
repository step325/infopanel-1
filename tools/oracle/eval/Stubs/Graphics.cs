// A SkiaGraphics that writes down what it is asked to draw.
using System;
using System.Collections.Generic;
using System.Linq;
using SkiaSharp;

namespace InfoPanel.Drawing
{
    public record Call(string Kind, string Color, int[] Numbers, string Text, SKPoint[] Points, SKRect? Round);

    public class SkiaGraphics : IDisposable
    {
        public readonly List<Call> Calls = [];
        public float FontScale => 1.33f;
        public static SkiaGraphics FromEmpty(float fontScale) => new();
        public void Dispose() { }

        private void Add(string kind, string color, int[]? numbers = null, string text = "", SKPath? path = null)
            => Calls.Add(new(kind, color, numbers ?? [], text, path?.Points.ToArray() ?? [], path?.Round));

        public void Clear(SKColor color) { }
        public void FillRectangle(string color, int x, int y, int w, int h) => Add("fillRect", color, [x, y, w, h]);
        public void DrawRectangle(SKColor color, int stroke, int x, int y, int w, int h) => Add("drawRect", color.Text, [x, y, w, h]);
        public void FillPath(SKPath path, SKColor color) => Add("fillPath", color.Text, path: path);
        public void FillPath(SKPath path, SKColor a, SKColor b, SKColor c) => Add("fillPath", a.Text, path: path);
        public void DrawPath(SKPath path, SKColor color, int stroke) => Add("drawPath", color.Text, [stroke], path: path);

        public void FillDonut(int x, int y, int radius, int thickness, int rotation, int percentage, int span,
            string color, string background, int strokeWidth, string frameColor)
            => Add("donut", color, [percentage]);

        public (float width, float height) MeasureString(string text, string font, string fontStyle, int size,
            bool bold = false, bool italic = false, bool underline = false, bool strikeout = false,
            bool wrap = false, bool ellipsis = true, int width = 0, int height = 0)
            => (0, 10);

        public void DrawString(string text, string font, string fontStyle, int size, string color, int x, int y,
            bool rightAlign, bool centerAlign, bool bold, bool italic, bool underline, bool strikeout,
            bool wrap, bool ellipsis, int width, int height, int glowRadius, string? glowColor, string? glowBlend)
            => Add("text", color, [x, y, rightAlign ? 1 : 0, width], text);
    }
}
