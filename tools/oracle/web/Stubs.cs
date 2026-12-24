// Stand-ins for the parts of InfoPanel that WebServerTask reads.
using System.Collections.Generic;
using SkiaSharp;

namespace InfoPanel
{
    public sealed class Settings
    {
        public string WebServerListenIp { get; set; } = "127.0.0.1";
        public int WebServerListenPort { get; set; } = 80;
        public int WebServerRefreshRate { get; set; } = 66;
    }

    public sealed class Profile
    {
        public string Name { get; set; } = "";
        public int Width { get; set; }
        public int Height { get; set; }
    }

    public sealed class ConfigModel
    {
        public static ConfigModel Instance { get; } = new();
        public Settings Settings { get; } = new();
        public List<Profile> Profiles { get; } = new();
    }

    public static class PanelDrawTask
    {
        // Only the size and the pixel type of the real method matter here.
        public static SKBitmap RenderSK(Profile profile, bool preview)
        {
            var bitmap = new SKBitmap(profile.Width, profile.Height, SKColorType.Bgra8888, SKAlphaType.Premul);
            bitmap.Erase(SKColors.Red);
            return bitmap;
        }
    }
}
