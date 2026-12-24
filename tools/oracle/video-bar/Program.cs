// Draws each case of cases.tsv: the bar of a video on a gray canvas, as PanelDraw places it
// on a picture of the given box and rotation; and writes in icons.tsv the code point of the
// icon of the volume at the edges of its choice.
#nullable enable
using System;
using System.Globalization;
using System.IO;
using System.Linq;
using SkiaSharp;

public enum Status { Playing, Paused }

/// <summary>What the copied code reads of LockedImage.</summary>
public sealed class LockedImage
{
    public TimeSpan? CurrentTime;
    public TimeSpan? Duration;
    public double? FrameRate;
    public float Volume;
    public Status? VideoPlayerStatus;
}

public sealed class ImageDisplayItem { public int Rotation; }

public static class Clock
{
    /// <summary>What DateTime.Now.Ticks gives in the case.</summary>
    public static long Ticks;
}

internal static class Program
{
    private static double Number(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    public static void Main(string[] args)
    {
        var folder = Path.GetFullPath(args[0]);
        var rows = File.ReadAllLines(Path.Combine(folder, "cases.tsv")).Where(line => line.Length > 0 && !line.StartsWith('#'));
        foreach (var row in rows.Select(line => line.Split('\t'))) Draw(folder, row);
        Icons(folder);
    }

    private static void Icons(string folder)
    {
        // volume in percent, code point; the float is that of LockedImage.UpdateVolume.
        var lines = new[] { 0, 1, 32, 33, 65, 66, 100 }
            .Select(volume => $"{volume}\tU+{char.ConvertToUtf32(PanelDraw.Icon(volume / 100f), 0):X4}")
            .ToArray();
        File.WriteAllText(Path.Combine(folder, "icons.tsv"), "# volume\tcode point\n" + string.Join("\n", lines) + "\n");
        foreach (var line in lines) Console.WriteLine($"icon {line}");
    }

    // name, x, y, width, height, rotation, current ms, duration ms, frame rate, volume, status, clock ms
    private static void Draw(string folder, string[] row)
    {
        var video = new LockedImage
        {
            CurrentTime = TimeSpan.FromMilliseconds(long.Parse(row[6])),
            Duration = TimeSpan.FromMilliseconds(long.Parse(row[7])),
            FrameRate = Number(row[8]),
            // As LockedImage.UpdateVolume: the percent of the item over 100.
            Volume = int.Parse(row[9]) / 100f,
            VideoPlayerStatus = Enum.Parse<Status>(row[10]),
        };
        Clock.Ticks = long.Parse(row[11]) * TimeSpan.TicksPerMillisecond;
        var item = new ImageDisplayItem { Rotation = int.Parse(row[5]) };
        using var bitmap = new SKBitmap(new SKImageInfo(360, 260, SKColorType.Bgra8888, SKAlphaType.Premul));
        using (var canvas = new SKCanvas(bitmap))
        {
            canvas.Clear(new SKColor(0xFF404040));
            PanelDraw.Place(canvas, video, item, int.Parse(row[1]), int.Parse(row[2]), int.Parse(row[3]), int.Parse(row[4]));
        }
        using var data = bitmap.Encode(SKEncodedImageFormat.Png, 100);
        using var file = File.Create(Path.Combine(folder, row[0] + ".png"));
        data.SaveTo(file);
        Console.WriteLine($"case {row[0]}");
    }
}
