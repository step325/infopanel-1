// Settings and profiles with nothing left at its default.
using System;
using System.Collections.Generic;
using System.Windows.Input;
using InfoPanel.Models;

internal static class Values
{
    public static readonly Guid First = new("b1480583-5510-4f08-9ecb-acc427ab1afe");
    public static readonly Guid Second = new("00010203-0405-0607-0809-0a0b0c0d0e0f");

    public static Settings Settings()
    {
        var settings = new Settings
        {
            UiWidth = 1854.5f, UiHeight = 1011.25f, UiScale = 1.1f, AppTheme = 0, IsPaneOpen = false,
            AutoStart = true, AutoStartDelay = 12, StartMinimized = true, MinimizeToTray = false,
            CloseToMinimize = true, SelectedItemColor = "#80FF0000", ShowGridLines = false,
            GridLinesSpacing = 12.5f, GridLinesColor = "#FF112233", LibreHardwareMonitor = false,
            LibreHardwareMonitorStorage = false, LibreHardwareMonitorStorageInterval = 300,
            BeadaPanelMultiDeviceMode = true, TuringPanelMultiDeviceMode = true,
            LianLiPanelMultiDeviceMode = true, ThermalrightPanelMultiDeviceMode = true,
            ThermaltakePanelMultiDeviceMode = true, JlPanelMultiDeviceMode = true,
            JonsboPanelMultiDeviceMode = true, VmaxPanelMultiDeviceMode = true,
            StopwatchHotkeyStartModifiers = ModifierKeys.Control | ModifierKeys.Shift,
            StopwatchHotkeyStartKey = Key.S,
            StopwatchHotkeyStopModifiers = ModifierKeys.Windows,
            StopwatchHotkeyStopKey = Key.PageDown,
            StopwatchHotkeyResetModifiers = ModifierKeys.Alt,
            StopwatchHotkeyResetKey = Key.NumPad0,
            WebServer = true, WebServerListenIp = "0.0.0.0", WebServerListenPort = 10001,
            WebServerRefreshRate = 1000, TargetFrameRate = 60, TargetGraphUpdateRate = 100,
            Version = 131, AutosaveEnabled = true, AutosaveIdleSeconds = 500,
            ProgramSpecificPanelsEnabled = true, HideOtherProfilesWhenProgramSpecificShown = false,
        };
        foreach (var binding in Bindings()) settings.HotkeyBindings.Add(binding);
        return settings;
    }

    private static IEnumerable<HotkeyBinding> Bindings()
    {
        yield return new HotkeyBinding
        {
            ModifierKeys = ModifierKeys.Control | ModifierKeys.Alt, Key = Key.F12,
            DeviceType = "Thermalright", DeviceId = @"USB\VID_0416&PID_5302\A<1>",
            DeviceLocation = "usbdev3.9", ProfileGuid = First,
        };
        yield return new HotkeyBinding
        {
            ModifierKeys = ModifierKeys.Windows | ModifierKeys.Shift | ModifierKeys.Control | ModifierKeys.Alt,
            Key = Key.Enter, DeviceType = "Turing", DeviceId = "COM3", ProfileGuid = Second,
        };
        yield return new HotkeyBinding();
    }

    public static Profile DefaultProfile() => new() { Guid = First };

    public static List<Profile> Profiles() => new() { Profile(), Unnamed() };

    public static Profile Profile() => new("Second <screen> & \"co\"", 1920, 480)
    {
        Guid = First, Drag = false, BackgroundColor = "#80000000", Active = false, Topmost = true,
        Font = "Segoe UI", FontSize = 48, Color = "#FF00FF00", WindowX = -15, WindowY = 25,
        TargetWindow = new TargetWindow(-1920, 8, 1920, 1080, @"\\.\DISPLAY2"), Resize = false,
        StrictWindowMatching = true, TriggerProcessNames = "game.exe, another.exe",
        IsSelected = true, ShowFps = true, OpenGL = true, FontScale = 1.5f,
    };

    // A target window without a device name, and a profile that is not selected.
    private static Profile Unnamed() => new()
    {
        Guid = Second, TargetWindow = new TargetWindow(0, 0, 800, 480, null), FontScale = 1f / 3f,
    };
}
