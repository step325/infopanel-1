using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.CompilerServices;
using SkiaSharp;
using TuringSmartScreenLib;
using TuringSmartScreenLib.Helpers.SkiaSharp;

namespace OracleFrame;

/// <summary>
/// The serial library itself (InfoPanel/Lib) reading a premultiplied BGRA picture,
/// which is what TuringPanelSerialTask hands to it.
/// </summary>
internal static class SerialVectors
{
    private const BindingFlags Any = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance;

    public static void Write(string path)
    {
        using var output = new StreamWriter(path);
        using var source = Premultiplied(8, 4);
        output.Line("input_bgra_premul", source.Bytes);
        var assembly = typeof(IScreenBuffer).Assembly;
        foreach (var name in new[] { "Rgb353", "Bgr353", "Bgr888", "Bgra8888" })
        {
            var type = assembly.GetType($"TuringSmartScreenLib.ScreenBuffer{name}", true)!;
            var buffer = (IScreenBuffer)Activator.CreateInstance(type, Any, null, [8, 4], null)!;
            buffer.ReadFrom(source);
            var bytes = (byte[])type.GetProperty("Buffer", Any)!.GetValue(buffer)!;
            var size = 8 * 4 * (name == "Bgra8888" ? 4 : name == "Bgr888" ? 3 : 2);
            output.Line($"buffer_{name.ToLowerInvariant()}", bytes.Take(size).ToArray());
        }
        WriteRevisionBuffers(output, assembly);
        foreach (var argb in new[] { "#80FF0000", "#40C08020" })
            WriteBackground(output, assembly, argb);
    }

    /// <summary>
    /// A see-through profile background on the two surfaces a driver can ask of
    /// PanelDrawTask.RenderSK: what is stored, what the serial library reads from
    /// it, and whether the JPEG of the two differs.
    /// </summary>
    private static void WriteBackground(TextWriter output, Assembly assembly, string argb)
    {
        var name = $"background_{argb[1..]}";
        var jpegs = new List<byte[]>();
        foreach (var alpha in new[] { SKAlphaType.Premul, SKAlphaType.Opaque })
        {
            var surface = $"{name}_{alpha.ToString().ToLowerInvariant()}";
            // The two lines of PanelDrawTask.RenderSK and the Clear of PanelDraw.Run.
            using var bitmap = new SKBitmap(16, 16, SKColorType.Bgra8888, alpha);
            using (var canvas = new SKCanvas(bitmap)) canvas.Clear(SKColor.Parse(argb));
            output.Line(surface, bitmap.Bytes.Take(4).ToArray());
            var type = assembly.GetType("TuringSmartScreenLib.ScreenBufferBgr888", true)!;
            var buffer = (IScreenBuffer)Activator.CreateInstance(type, Any, null, [16, 16], null)!;
            buffer.ReadFrom(bitmap);
            var sent = (byte[])type.GetProperty("Buffer", Any)!.GetValue(buffer)!;
            output.Line($"{surface}_bgr888", sent.Take(3).ToArray());
            using var pixmap = bitmap.PeekPixels();
            using var jpeg = pixmap.Encode(SKEncodedImageFormat.Jpeg, 90);
            jpegs.Add(jpeg!.ToArray());
        }
        output.WriteLine($"{name}_same_jpeg {jpegs[0].SequenceEqual(jpegs[1])}");
    }

    /// <summary>Which buffer each screen revision asks for.</summary>
    private static void WriteRevisionBuffers(TextWriter output, Assembly assembly)
    {
        foreach (var revision in new[] { "A", "B", "C", "E" })
        {
            var type = assembly.GetType($"TuringSmartScreenLib.ScreenWrapperRevision{revision}");
            if (type == null || type.IsAbstract) continue;
            var wrapper = RuntimeHelpers.GetUninitializedObject(type);
            var method = type.GetMethod("CreateBuffer", Any, [typeof(int), typeof(int)])!;
            var buffer = method.Invoke(wrapper, [2, 2])!;
            output.WriteLine($"revision_{revision.ToLowerInvariant()} {buffer.GetType().Name}");
        }
    }

    private static SKBitmap Premultiplied(int width, int height)
    {
        byte[] alphas = [0, 1, 2, 17, 64, 127, 128, 129, 200, 254, 255];
        using var opaque = Common.Pattern(width, height, SKColorType.Bgra8888);
        var bytes = opaque.Bytes;
        for (int i = 0; i < width * height; i++)
        {
            int alpha = alphas[(i * 5) % alphas.Length];
            for (int c = 0; c < 3; c++) bytes[i * 4 + c] = (byte)(bytes[i * 4 + c] * alpha / 255);
            bytes[i * 4 + 3] = (byte)alpha;
        }
        return Common.FromBytes(width, height, SKColorType.Bgra8888, SKAlphaType.Premul, bytes);
    }
}
