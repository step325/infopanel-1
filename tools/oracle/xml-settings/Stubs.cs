// Stand-ins for what the linked model files use.
using System;
using System.Collections.Generic;

namespace System.Windows.Media
{
    // The real default font is the first family installed on the PC: fixed here.
    internal static class Fonts
    {
        public static IEnumerable<string> SystemFontFamilies => new[] { "Arial" };
    }
}

namespace SkiaSharp
{
    public class SKBitmap { }
}

namespace InfoPanel.ViewModels
{
    // Copy of the enum of UsbPanelsViewModel.cs, which cannot be linked without the whole
    // view model: the names are what the file holds.
    public enum LCD_ROTATION
    {
        RotateNone = 0,
        Rotate90FlipNone = 1,
        Rotate180FlipNone = 2,
        Rotate270FlipNone = 3,
    }
}

// What the device classes use to log and to reach the interface thread: never called
// while serializing.
namespace Serilog
{
    public interface ILogger
    {
        void Debug(string template, params object[] values);
    }

    public static class Log
    {
        public static ILogger ForContext<T>() => null;
    }
}

namespace System.Windows
{
    public class Application
    {
        public static Application Current => null;

        public Threading.Dispatcher Dispatcher => null;
    }
}

namespace System.Windows.Threading
{
    public class Dispatcher
    {
        public void BeginInvoke(Action action) { }
    }
}

// Namespaces the linked files import and do not use.
namespace Flurl.Util { internal static class Unused { } }
namespace Org.BouncyCastle.Bcpg.OpenPgp { internal static class Unused { } }
namespace System.Drawing.Text { internal static class Unused { } }

namespace InfoPanel
{
    // Only the properties HotkeyBinding shows use it, and they are never serialized.
    public class ConfigModel
    {
        public static ConfigModel Instance { get; } = new ConfigModel();
        public List<Models.Profile> Profiles { get; } = new();
        public Models.Settings Settings { get; } = new();
    }
}
