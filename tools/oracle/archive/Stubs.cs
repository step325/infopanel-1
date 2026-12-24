// Stand-ins for what Profile.cs uses.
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
