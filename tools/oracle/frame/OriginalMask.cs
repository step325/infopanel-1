using System.Collections.Generic;
using System.Reflection;
using InfoPanel.ViewModels;
using SkiaSharp;

namespace OracleFrame;

internal enum ThermalrightDisplayMask { None, RoundedLeft, RoundedAll }

/// <summary>
/// The display mask of InfoPanel/Services/ThermalrightPanelDeviceTask.cs, copied
/// as it is. Only change: the warning for a missing resource is gone.
/// </summary>
internal static partial class Original
{
    private static readonly Dictionary<(ThermalrightDisplayMask, int), SKBitmap> _maskCache = new();
    private static readonly object _maskCacheLock = new();

    public static void ApplyDisplayMask(SKBitmap target, ThermalrightDisplayMask mask, LCD_ROTATION rotation, int maskRotationOffset = 0)
    {
        if (mask == ThermalrightDisplayMask.None) return;

        int degrees = rotation switch
        {
            LCD_ROTATION.Rotate90FlipNone => 90,
            LCD_ROTATION.Rotate180FlipNone => 180,
            LCD_ROTATION.Rotate270FlipNone => 270,
            _ => 0
        };
        degrees = (degrees + maskRotationOffset) % 360;

        var key = (mask, degrees);
        SKBitmap? overlay;

        lock (_maskCacheLock)
        {
            if (!_maskCache.TryGetValue(key, out overlay))
            {
                overlay = LoadMaskBitmap(mask, degrees);
                if (overlay != null)
                    _maskCache[key] = overlay;
            }
        }

        if (overlay != null)
        {
            using var canvas = new SKCanvas(target);
            canvas.DrawBitmap(overlay, 0, 0);
        }
    }

    public static SKBitmap? LoadMaskBitmap(ThermalrightDisplayMask mask, int degrees)
    {
        string prefix = mask == ThermalrightDisplayMask.RoundedLeft ? "mask_rounded_left" : "mask_rounded_all";
        string resourceName = $"InfoPanel.Resources.Overlays.{prefix}_{degrees}.png";

        var assembly = Assembly.GetExecutingAssembly();
        using var stream = assembly.GetManifestResourceStream(resourceName);
        if (stream == null)
        {
            return null;
        }

        return SKBitmap.Decode(stream);
    }
}
