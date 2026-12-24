using InfoPanel.Plugins;
using InfoPanel.Plugins.Graphics;
using SkiaSharp;

// Prints the bytes of the shared memory of a plugin image as the original writer leaves
// them, for crates/ip-plugins/tests/image.rs. One line per step:
// step, name of the memory, width, height, the whole memory in hexadecimal.

const string Name = "InfoPanel.Image.1.wire.canvas";
var size = PluginImageWriter.ComputeMmfSize(3, 2);
var mmf = MemoryMappedFile.CreateOrOpen(Name, size);
var writer = new PluginImageWriter(Name, mmf, mmf.CreateViewAccessor(0, size), 3, 2);

void Dump(string step)
{
    var path = Path.Combine("maps", writer.MmfName);
    using var file = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
    var bytes = new byte[file.Length];
    file.ReadExactly(bytes);
    var hex = Convert.ToHexString(bytes).ToLowerInvariant();
    Console.WriteLine($"{step}\t{writer.MmfName}\t{writer.Width}\t{writer.Height}\t{hex}");
}

// One pixel, written as it is: no antialiasing and no blending with what was there.
void Pixel(SKCanvas canvas, int x, int y, byte red, byte green, byte blue, byte alpha)
{
    using var paint = new SKPaint { Color = new SKColor(red, green, blue, alpha), BlendMode = SKBlendMode.Src };
    canvas.DrawRect(SKRect.Create(x, y, 1, 1), paint);
}

void Draw(Action<SKCanvas> draw)
{
    using var canvas = new SKCanvas(writer.Bitmap);
    canvas.Clear(SKColors.Transparent);
    draw(canvas);
    canvas.Flush();
}

Dump("created");
Draw(canvas =>
{
    Pixel(canvas, 0, 0, 255, 0, 0, 255);
    Pixel(canvas, 1, 0, 0, 255, 0, 128);
    Pixel(canvas, 2, 0, 0, 0, 255, 255);
    Pixel(canvas, 0, 1, 200, 100, 50, 64);
});
Dump("drawn");
writer.Invalidate();
Dump("first");
Draw(canvas => Pixel(canvas, 2, 1, 10, 20, 30, 255));
writer.Invalidate();
Dump("second");
writer.Resize(2, 1);
Dump("resized");
Draw(canvas => Pixel(canvas, 1, 0, 255, 255, 255, 255));
writer.Invalidate();
Dump("resized-first");
writer.Dispose();
Directory.Delete("maps", true);
