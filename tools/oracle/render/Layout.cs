using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using SkiaSharp;

namespace InfoPanel.Drawing;

/// <summary>Writes how every case of cases.tsv is measured, broken, cut and shaped.</summary>
internal static class Layout
{
    private static string F(float value) => value.ToString("0.####", CultureInfo.InvariantCulture);

    private static string Unescape(string text) => text.Replace("\\n", "\n").Replace("\\r", "\r");

    public static void Dump(string folder)
    {
        var output = new StringBuilder();
        var faces = new SortedDictionary<string, string>(StringComparer.Ordinal);
        using var bitmap = new SKBitmap(8, 8);
        using var canvas = new SKCanvas(bitmap);
        foreach (var c in Table.Read(Path.Combine(folder, "cases.tsv")))
        {
            var (font, style, flags) = (c[1], c[2] == "-" ? "" : c[2], c[5]);
            var (size, width, text) = (int.Parse(c[3]), int.Parse(c[6]), Unescape(c[7]));
            var g = new SkiaGraphics(canvas, float.Parse(c[4], CultureInfo.InvariantCulture));
            bool Has(char flag) => flags.Contains(flag);

            var face = SkiaGraphics.CreateTypeface(font, style, Has('b'), Has('i'));
            var (w, h) = g.MeasureString(text, font, style, size, Has('b'), Has('i'), Has('u'), Has('s'), Has('w'), Has('e'), width);
            g.DrawString(text, font, style, size, "#FF000000", 0, 0, Has('r'), Has('c'), Has('b'), Has('i'), Has('u'), Has('s'), Has('w'), Has('e'), width);
            var block = g.LastBlock!;
            output.Append($"case\t{c[0]}\t{face.FamilyName}\t{face.FontWeight}\t{face.FontWidth}\t{(int)face.FontSlant}\t");
            output.Append($"{F(w)}\t{F(h)}\t{F(block.MeasuredWidth)}\t{F(g.LastX)}\n");
            foreach (var line in block.Lines)
            {
                output.Append($"line\t{F(line.YCoord)}\t{F(line.Height)}\t{F(line.BaseLine)}\t{F(line.Width)}\n");
                foreach (var run in line.Runs)
                {
                    Remember(faces, run.Typeface);
                    var glyphs = string.Join(",", run.Glyphs.ToArray());
                    var positions = string.Join(",", run.GlyphPositions.ToArray().Select(p => F(p.X) + ":" + F(p.Y)));
                    output.Append($"run\t{run.RunKind}\t{run.Typeface.FamilyName}\t{run.Start}\t{run.Length}\t");
                    output.Append($"{F(run.XCoord)}\t{F(run.Width)}\t{glyphs}\t{positions}\n");
                }
            }
        }
        File.WriteAllText(Path.Combine(folder, "layout.tsv"), output.ToString());
        File.WriteAllText(Path.Combine(folder, "fonts.tsv"), string.Concat(faces.Select(f => f.Key + "\t" + f.Value + "\n")));
    }

    // Tells the tests whether the fonts of the machine are still those of the references.
    private static void Remember(SortedDictionary<string, string> faces, SKTypeface face)
    {
        // The length of the file tells two builds of a font apart.
        using var stream = face.OpenStream(out var index);
        faces[$"{face.FamilyName}\t{face.FontWeight}\t{face.FontWidth}\t{(int)face.FontSlant}"] =
            $"{face.GlyphCount}\t{face.UnitsPerEm}\t{stream.Length}\t{index}";
    }
}
