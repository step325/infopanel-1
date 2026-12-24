// The sources of the original host keep the settings of the plugins and their logs under
// %LOCALAPPDATA%\InfoPanel, the data folder of the original program, which ours never
// writes. They ask `Environment` for it: in this project that name stands for the class
// below, so they are compiled unchanged. A member they start using and it does not have
// stops the build.
global using Environment = InfoPanel.Plugins.Host.Rs.HostEnvironment;

namespace InfoPanel.Plugins.Host.Rs;

internal static class HostEnvironment
{
    /// <summary>Set by the Rust launcher (`HOST_DATA_VARIABLE` of ip-plugins).</summary>
    private const string DataVariable = "INFOPANEL_RS_DATA";

    /// <summary>Folder of the Rust program, used when the variable is missing.</summary>
    private const string OwnFolder = "infopanel-rs";

    public enum SpecialFolder
    {
        LocalApplicationData,
    }

    public static int ProcessId => System.Environment.ProcessId;

    public static int ProcessorCount => System.Environment.ProcessorCount;

    /// <summary>The folder that takes the place of %LOCALAPPDATA%.</summary>
    public static string GetFolderPath(SpecialFolder folder)
    {
        var given = System.Environment.GetEnvironmentVariable(DataVariable);
        if (!string.IsNullOrEmpty(given) && Path.IsPathFullyQualified(given))
        {
            return given;
        }

        var local = System.Environment.GetFolderPath(
            System.Environment.SpecialFolder.LocalApplicationData);
        return Path.Combine(local, OwnFolder);
    }
}
