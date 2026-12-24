// Stand-ins for what the linked model files use. The panel devices are left empty: their
// lists are written as empty elements, which is all this oracle needs of them.
using System.Collections.Generic;
using System.Xml.Serialization;
using CommunityToolkit.Mvvm.ComponentModel;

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
    internal static class Unused { }
}

namespace InfoPanel.BeadaPanel
{
    public enum BeadaPanelModel { Unknown }

    public class BeadaModelInfo { public string Name = ""; }

    public static class BeadaPanelModelDatabase
    {
        public static Dictionary<BeadaPanelModel, BeadaModelInfo> Models = new();
    }
}

namespace InfoPanel.Models
{
    public class PanelInfo { public BeadaPanel.BeadaModelInfo ModelInfo = null; }

    public class Runtime { public PanelInfo PanelInfo = null; public string Name = null; }

    public class PanelDevice : ObservableObject
    {
        public string DeviceId { get; set; } = "";
        public string Model { get; set; } = "";

        [XmlIgnore]
        public string Name { get; set; }

        [XmlIgnore]
        public Runtime RuntimeProperties { get; set; }

        [XmlIgnore]
        public BeadaPanel.BeadaModelInfo ModelInfo { get; set; }
    }

    public class BeadaPanelDevice : PanelDevice { }
    public class TuringPanelDevice : PanelDevice { }
    public class LianLiPanelDevice : PanelDevice { }
    public class ThermalrightPanelDevice : PanelDevice { }
    public class ThermaltakePanelDevice : PanelDevice { }
    public class JlPanelDevice : PanelDevice { }
    public class JonsboPanelDevice : PanelDevice { }
    public class VmaxPanelDevice : PanelDevice { }
}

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
