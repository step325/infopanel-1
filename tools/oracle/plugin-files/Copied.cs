// Generated from the original sources: each method is copied as it is.
using System.IO.Compression;
using System.Text.RegularExpressions;
using IniParser;
using IniParser.Model;
using InfoPanel.Plugins.Loader;

/// <summary>Stands for InfoPanel.Utils.FileUtil, pointed at a temporary folder.</summary>
static class FileUtil
{
    public static string External = "";
    public static string GetExternalPluginFolder() => External;
}

static class Copied
{
    // PluginLoader.cs
        public static PluginInfo? GetPluginInfo(string folder)
        {
            var pluginInfo = Path.Combine(folder, "PluginInfo.ini");
            if(File.Exists(pluginInfo))
            {
                var parser = new FileIniDataParser();
                var config = parser.ReadFile(pluginInfo);

                return new PluginInfo
                {
                    Name = config["PluginInfo"]["Name"],
                    Description = config["PluginInfo"]["Description"],
                    Author = config["PluginInfo"]["Author"],
                    Version = config["PluginInfo"]["Version"],
                    Website = config["PluginInfo"]["Website"]
                };

            }

            return null;
        }

    // PluginMonitor.cs
        internal static string? UnzipPluginArchive(string filePath)
        {
            using var fs = new FileStream(filePath, FileMode.Open);
            using var za = new ZipArchive(fs, ZipArchiveMode.Read);
            var entry = za.Entries[0];

            var match = Regex.Match(entry.FullName, @"(InfoPanel\.[a-zA-Z0-9]+)\/");
            if (match.Success)
            {
                // Structured ZIP: has InfoPanel.Name/ folder inside
                za.ExtractToDirectory(FileUtil.GetExternalPluginFolder(), true);
                return Path.Combine(FileUtil.GetExternalPluginFolder(), match.Groups[1].Value);
            }

            // Flat ZIP: DLLs at root. Derive folder name from ZIP filename (e.g. InfoPanel.MyPlugin.zip -> InfoPanel.MyPlugin)
            var zipFileName = Path.GetFileNameWithoutExtension(filePath);
            if (!Regex.IsMatch(zipFileName, @"^InfoPanel\.[a-zA-Z0-9]+$"))
            {
                return null;
            }

            var targetFolder = Path.Combine(FileUtil.GetExternalPluginFolder(), zipFileName);
            Directory.CreateDirectory(targetFolder);
            za.ExtractToDirectory(targetFolder, true);
            return targetFolder;
        }

    // PluginMonitor.cs
        public static string? PeekZipPluginFolderName(string zipFilePath)
        {
            try
            {
                using var fs = new FileStream(zipFilePath, FileMode.Open, FileAccess.Read);
                using var za = new ZipArchive(fs, ZipArchiveMode.Read);
                if (za.Entries.Count == 0) return null;

                var entry = za.Entries[0];
                var match = Regex.Match(entry.FullName, @"(InfoPanel\.[a-zA-Z0-9]+)\/");
                if (match.Success)
                    return match.Groups[1].Value;

                // Flat ZIP: derive from filename
                var zipFileName = Path.GetFileNameWithoutExtension(zipFilePath);
                if (Regex.IsMatch(zipFileName, @"^InfoPanel\.[a-zA-Z0-9]+$"))
                    return zipFileName;
            }
            catch (Exception) { }

            return null;
        }
}
