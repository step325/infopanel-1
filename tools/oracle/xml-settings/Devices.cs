// One panel device of each family, and the names XmlSerializer writes for their enums.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Xml.Serialization;
using InfoPanel.BeadaPanel;
using InfoPanel.JlPanel;
using InfoPanel.JonsboPanel;
using InfoPanel.LianLiPanel;
using InfoPanel.Models;
using InfoPanel.ThermalrightPanel;
using InfoPanel.ThermaltakePanel;
using InfoPanel.TuringPanel;
using InfoPanel.ViewModels;
using InfoPanel.VmaxPanel;

internal static class Devices
{
    // What each constructor gives.
    public static Settings Default()
    {
        var settings = new Settings();
        settings.BeadaPanelDevices.Add(new BeadaPanelDevice());
        settings.TuringPanelDevices.Add(new TuringPanelDevice());
        settings.LianLiPanelDevices.Add(new LianLiPanelDevice());
        settings.ThermalrightPanelDevices.Add(new ThermalrightPanelDevice());
        settings.ThermaltakePanelDevices.Add(new ThermaltakePanelDevice());
        settings.JlPanelDevices.Add(new JlPanelDevice());
        settings.JonsboPanelDevices.Add(new JonsboPanelDevice());
        settings.VmaxPanelDevices.Add(new VmaxPanelDevice());
        return settings;
    }

    // Nothing left at its default.
    public static Settings Custom()
    {
        var settings = new Settings();
        settings.BeadaPanelDevices.Add(new BeadaPanelDevice
        {
            DeviceId = @"USB\VID_4E58&PID_1001\0", DeviceLocation = "1.4", Model = "Model6S",
            Enabled = true, ProfileGuid = Values.First, Rotation = LCD_ROTATION.Rotate90FlipNone,
            Brightness = 75,
        });
        settings.TuringPanelDevices.Add(new TuringPanelDevice
        {
            DeviceId = "COM3", DeviceLocation = "2.1", Model = "REV_88INCH_USB", Enabled = true,
            ProfileGuid = Values.Second, Rotation = LCD_ROTATION.Rotate180FlipNone, Brightness = 50,
            TargetFrameRate = 24, JpegQuality = 70,
        });
        settings.LianLiPanelDevices.Add(new LianLiPanelDevice
        {
            DeviceId = "lianli <1> & \"co\"", DeviceLocation = "3.2",
            Model = LianLiPanelModel.HydroShiftIILcd, Enabled = true, ProfileGuid = Values.First,
            Rotation = LCD_ROTATION.Rotate270FlipNone, Brightness = 40, TargetFrameRate = 60,
            JpegQuality = 100,
        });
        settings.ThermalrightPanelDevices.Add(new ThermalrightPanelDevice
        {
            DeviceId = @"HID\VID_0416", DeviceLocation = "4", Model = ThermalrightPanelModel.LC5,
            Enabled = true, ProfileGuid = Values.Second, Rotation = LCD_ROTATION.Rotate90FlipNone,
            Brightness = 30, TargetFrameRate = 25, JpegQuality = 80,
            DisplayMask = ThermalrightDisplayMask.RoundedLeft, FlickerFix = true,
        });
        Rest(settings);
        return settings;
    }

    private static void Rest(Settings settings)
    {
        settings.ThermaltakePanelDevices.Add(new ThermaltakePanelDevice
        {
            DeviceId = "tt", DeviceLocation = "5.1", Model = ThermaltakePanelModel.AsrockPhantomGaming360LCD,
            Enabled = true, ProfileGuid = Values.First, Rotation = LCD_ROTATION.Rotate180FlipNone,
            Brightness = 20, TargetFrameRate = 10, JpegQuality = 60,
        });
        settings.JlPanelDevices.Add(new JlPanelDevice
        {
            DeviceId = "jl", DeviceLocation = "COM5", Model = JlPanelModel.StripDisplay, Enabled = true,
            ProfileGuid = Values.Second, Rotation = LCD_ROTATION.Rotate270FlipNone, Brightness = 10,
            TargetFrameRate = 60, JpegQuality = 55,
        });
        settings.JonsboPanelDevices.Add(new JonsboPanelDevice
        {
            DeviceId = "jonsbo", DeviceLocation = "COM7", Model = JonsboPanelModel.DS339,
            Enabled = true, ProfileGuid = Values.First, Rotation = LCD_ROTATION.RotateNone,
            Brightness = 0, TargetFrameRate = 25, JpegQuality = 45,
        });
        settings.VmaxPanelDevices.Add(new VmaxPanelDevice
        {
            DeviceId = "vmax", DeviceLocation = "6.3", Model = VmaxPanelModel.Unknown, Enabled = true,
            ProfileGuid = Values.Second, Rotation = LCD_ROTATION.Rotate90FlipNone, Brightness = 42,
            ScreenSwitch = false, TargetFrameRate = 30, JpegQuality = 35,
        });
    }

    // Enum, declared member, and the name written for its value.
    public static void Names(string path)
    {
        var lines = new List<string>();
        lines.AddRange(Of<LCD_ROTATION>());
        lines.AddRange(Of<BeadaPanelModel>());
        lines.AddRange(Of<TuringPanelModel>());
        lines.AddRange(Of<LianLiPanelModel>());
        lines.AddRange(Of<ThermalrightPanelModel>());
        lines.AddRange(Of<ThermalrightDisplayMask>());
        lines.AddRange(Of<ThermaltakePanelModel>());
        lines.AddRange(Of<JlPanelModel>());
        lines.AddRange(Of<JonsboPanelModel>());
        lines.AddRange(Of<VmaxPanelModel>());
        File.WriteAllText(path, string.Concat(lines.Select(line => line + "\n")));
    }

    private static IEnumerable<string> Of<T>() where T : struct, Enum
    {
        var serializer = new XmlSerializer(typeof(T));
        return typeof(T).GetFields(BindingFlags.Public | BindingFlags.Static).Select(field =>
        {
            var text = new StringWriter();
            serializer.Serialize(text, (T)field.GetValue(null));
            var written = Regex.Match(text.ToString(), ">([^<]*)</").Groups[1].Value;
            return $"{typeof(T).Name}\t{field.Name}\t{written}";
        });
    }
}
