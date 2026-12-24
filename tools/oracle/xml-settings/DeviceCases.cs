// Hand written panel devices: what the program reads from them, saved again.
internal static class DeviceCases
{
    private static string One(string family, string body) =>
        $"<{family}PanelDevices><{family}PanelDevice>{body}</{family}PanelDevice></{family}PanelDevices>";

    private static string Thermalright(string body) => One("Thermalright", body);

    public static readonly (string, string)[] All =
    {
        ("settings_devices_no_elements",
            One("Beada", "") + One("Turing", "") + One("LianLi", "") + Thermalright("") +
            One("Thermaltake", "") + One("Jl", "") + One("Jonsbo", "") + One("Vmax", "")),
        ("settings_devices_setters",
            One("Vmax", "<Brightness>200</Brightness><TargetFrameRate>0</TargetFrameRate>") +
            One("Jl", "<Brightness>200</Brightness><TargetFrameRate>0</TargetFrameRate><JpegQuality>-1</JpegQuality>") +
            "<VmaxPanelMultiDeviceMode>true</VmaxPanelMultiDeviceMode>"),
        ("settings_devices_vmax_bounds",
            One("Vmax", "<Brightness>-5</Brightness><TargetFrameRate>99</TargetFrameRate>")),
        ("settings_devices_old_name", Thermalright("<Model>TrofeoVision686</Model>")),
        // Elements a device does not have, a stranger in the list, and another order.
        ("settings_devices_unknown_elements",
            "<BeadaPanelDevices><Stranger /><BeadaPanelDevice><TargetFrameRate>20</TargetFrameRate>" +
            "<Brightness>10</Brightness><DeviceId>a</DeviceId><Model>Model99</Model></BeadaPanelDevice>" +
            "</BeadaPanelDevices>"),
        ("settings_devices_unknown_model", Thermalright("<Model>Nope</Model>")),
        ("settings_devices_numeric_rotation", Thermalright("<Rotation>1</Rotation>")),
    };
}
