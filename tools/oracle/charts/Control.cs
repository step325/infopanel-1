// Bare Skia calls, none of them copied from the program: a slanted outline, a ring, a
// sector and a rounded box. crates/ip-render/tests/engine.rs makes the same calls with
// skia-safe, to measure what the two builds of Skia draw differently by themselves.
#nullable enable
using System.IO;
using SkiaSharp;

namespace InfoPanel.Drawing;

internal static class Control
{
    public static void Render(string folder)
    {
        using var bitmap = new SKBitmap(new SKImageInfo(300, 100, SKColorType.Bgra8888, SKAlphaType.Premul));
        using var canvas = new SKCanvas(bitmap);
        canvas.Clear(SKColors.Black);
        using var fill = new SKPaint { IsAntialias = true, Color = SKColors.White };
        using var stroke = new SKPaint { IsAntialias = true, Color = SKColors.White, Style = SKPaintStyle.Stroke, StrokeWidth = 2 };

        using var line = new SKPath();
        line.MoveTo(2, 90);
        for (var i = 1; i <= 40; i++) line.LineTo(2 + i * 4, 90 - i * 37 % 71);
        canvas.DrawPath(line, stroke);

        using var ring = new SKPath();
        ring.AddCircle(220, 50, 40, SKPathDirection.Clockwise);
        ring.AddCircle(220, 50, 30, SKPathDirection.CounterClockwise);
        canvas.DrawPath(ring, fill);

        using var sector = new SKPath();
        sector.ArcTo(new SKRect(195, 25, 245, 75), 0, 122.4f, false);
        sector.ArcTo(new SKRect(205, 35, 235, 65), 122.4f, -122.4f, false);
        sector.Close();
        canvas.DrawPath(sector, fill);

        using var box = new SKPath();
        box.AddRoundRect(new SKRoundRect(new SKRect(266.5f, 10.5f, 296.5f, 90.5f), 12));
        canvas.DrawPath(box, stroke);

        using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
        using var file = File.Create(Path.Combine(folder, "control.png"));
        data.SaveTo(file);
    }
}
