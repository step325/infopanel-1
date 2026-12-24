// Hand written documents: what the program reads from them, saved again.
using System.Collections.Generic;

internal static class ReadCases
{
    private const string Namespaces =
        " xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\"";

    private const string Declaration = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n";

    public static string Profiles(string body) =>
        $"{Declaration}<ArrayOfProfile{Namespaces}>{body}</ArrayOfProfile>";

    public static string Settings(string body) => $"{Declaration}<Settings{Namespaces}>{body}</Settings>";

    public static readonly (string, string)[] ProfileCases =
    {
        ("profile_no_elements", "<Profile />"),
        ("profile_any_order",
            "<Profile><FontScale>2</FontScale><IsSelected>1</IsSelected><Height>10</Height><Stranger>x</Stranger>" +
            "<Width>20</Width><Name>first</Name><Name>second</Name><Drag>0</Drag>" +
            "<Guid>{B1480583-5510-4F08-9ECB-ACC427AB1AFE}</Guid></Profile><Stranger />"),
        ("profile_setters",
            "<Profile><Guid>b148058355104f089ecbacc427ab1afe</Guid><Width>0</Width><Height>-5</Height>" +
            "<BackgroundColor>123456</BackgroundColor><Font></Font><FontSize>0</FontSize><Color></Color>" +
            "<FontScale> 2.5E0 </FontScale><TriggerProcessNames></TriggerProcessNames></Profile>"),
        ("profile_target_window",
            "<Profile><TargetWindow /></Profile>" +
            "<Profile><TargetWindow xsi:nil=\"true\" /></Profile>" +
            "<Profile><TargetWindow><DeviceName></DeviceName><Height>5</Height><Width>-3</Width></TargetWindow></Profile>"),
        ("profile_bad_number", "<Profile><Width>wide</Width></Profile>"),
        ("profile_bad_guid", "<Profile><Guid>none</Guid></Profile>"),
    };

    public static readonly (string, string)[] SettingsCases =
    {
        ("settings_no_elements", ""),
        ("settings_bad_float", "<UiWidth>1,5</UiWidth>"),
        ("settings_any_order",
            "<Version>120</Version><HotkeyBindings><HotkeyBinding><Key>A</Key><Extra>1</Extra></HotkeyBinding>" +
            "<HotkeyBinding /></HotkeyBindings><Stranger><Child>x</Child></Stranger><UiScale>1.2</UiScale>"),
        // Texts .NET reads and then saves under another spelling.
        ("settings_hotkey_texts",
            "<HotkeyBindings><HotkeyBinding><ModifierKeys /><Key>Enter</Key></HotkeyBinding>" +
            "<HotkeyBinding><ModifierKeys>Control\nAlt</ModifierKeys><Key>PageDown</Key></HotkeyBinding>" +
            "</HotkeyBindings><StopwatchHotkeyStartModifiers>Windows Shift</StopwatchHotkeyStartModifiers>" +
            "<StopwatchHotkeyStartKey>PrintScreen</StopwatchHotkeyStartKey>" +
            "<StopwatchHotkeyStopModifiers>None Alt</StopwatchHotkeyStopModifiers>" +
            "<StopwatchHotkeyStopKey>Oem3</StopwatchHotkeyStopKey>"),
    };

    // Texts for the element of an enum: which ones are read, and as what.
    public static readonly string[] ModifierTexts =
    {
        "None", "Alt", "Control Alt", "Alt Control", " Windows \t Shift ", "Control\nAlt", "Alt Alt",
        "None Alt", "Control, Alt", "Control,Alt", "control", "3", "Ctrl", "", "   ",
    };

    public static readonly string[] KeyTexts =
    {
        "Enter", "Return", "PageDown", "Next", "Snapshot", "PrintScreen", "OemTilde", "Oem3",
        "return", "6", "", " A ", "Control",
    };
}
