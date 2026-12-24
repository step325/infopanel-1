using System.IO.Compression;
using System.Text;

static class Cases
{
    static readonly (string Name, string Text)[] IniTexts =
    [
        ("plain", "[PluginInfo]\r\nName=A\r\nDescription=B\r\nAuthor=C\r\nVersion=1.2\r\nWebsite=https://x.example/?a=1\r\n"),
        ("spaces", "  [PluginInfo]  \n  Name  =  A B  \n\tVersion\t=\t1.0\t\n"),
        ("bom", "\uFEFF[PluginInfo]\nName=Città\n"),
        ("utf8-without-bom", "[PluginInfo]\nName=Città\n"),
        ("comments", "; top\n[PluginInfo]\n;Name=no\nName=A ; tail\n# Version=no\nVersion=1.0 # tail\n"),
        ("quotes", "[PluginInfo]\nName=\"A\"\nDescription='B'\n"),
        ("empty-value", "[PluginInfo]\nName=\nVersion=1.0\n"),
        ("key-case", "[PluginInfo]\nname=a\nVERSION=2\n"),
        ("section-case", "[plugininfo]\nName=a\n"),
        ("section-spaces", "[ PluginInfo ]\nName=a\n"),
        ("no-section", "Name=a\nVersion=1.0\n"),
        ("other-section", "[Other]\nName=no\n[PluginInfo]\nName=yes\n[More]\nName=no\n"),
        ("duplicate-key", "[PluginInfo]\nName=first\nName=second\n"),
        ("duplicate-section", "[PluginInfo]\nName=first\n[PluginInfo]\nVersion=2\n"),
        ("junk-line", "[PluginInfo]\nName=a\nthis is not a key\nVersion=1\n"),
        ("no-key", "[PluginInfo]\n=value\nName=a\n"),
        ("cr-only", "[PluginInfo]\rName=a\rVersion=1\r"),
        ("empty-file", ""),
    ];

    public static object Ini(string work) => IniTexts.Select(c =>
    {
        var folder = Directory.CreateDirectory(Path.Combine(work, "ini-" + c.Name)).FullName;
        File.WriteAllBytes(Path.Combine(folder, "PluginInfo.ini"), Encoding.UTF8.GetBytes(c.Text));
        try
        {
            var info = Copied.GetPluginInfo(folder)!;
            return (object)new
            {
                name = c.Name, text = c.Text, error = (string?)null,
                fields = new[] { info.Name, info.Description, info.Author, info.Version, info.Website },
            };
        }
        catch (Exception e)
        {
            return new { name = c.Name, text = c.Text, error = e.GetType().Name, fields = (string?[]?)null };
        }
    }).ToArray();

    public static object ReadLines(string work) => new[]
    {
        "", "a\r\nb\r\n", "a\nb", "a\rb\r", "\r\n\r\n", "a\r\n\r\nb\r\n", "\uFEFFa\r\n", "a\r\n ",
    }.Select(text =>
    {
        var path = Path.Combine(work, "lines");
        File.WriteAllBytes(path, Encoding.UTF8.GetBytes(text));
        return new { text, lines = File.ReadAllLines(path) };
    }).ToArray();

    public static object WriteLines(string work) => new[]
    {
        [],
        new[]
        {
            @"plugins\InfoPanel.Extras\InfoPanel.Extras.dll",
            @"C:\ProgramData\InfoPanel\plugins\InfoPanel.Città\InfoPanel.Città.dll",
        },
    }.Select(lines =>
    {
        // The same call as SavePluginState, then the line ends of Windows.
        var path = Path.Combine(work, "written");
        File.WriteAllLines(path, lines);
        var unix = File.ReadAllBytes(path);
        var windows = Encoding.UTF8.GetString(unix).Replace("\n", "\r\n");
        return new { lines, hex = Convert.ToHexString(Encoding.UTF8.GetBytes(windows)) };
    }).ToArray();

    // PluginBrowserItemViewModel.cs: both must parse, then latest > installed.
    public static object Versions() => new (string Latest, string Installed)[]
    {
        ("1.0.1", "1.0.0"), ("1.0.0", "1.0.0"), ("1.0", "1.0.0"), ("1.0.0", "1.0"),
        ("1.10.0", "1.9.0"), ("2.0", "1.9.9.9"), ("v1.1", "1.0"), ("1.1", "v1.0"),
        ("1.1.0-beta", "1.0"), ("2", "1.0"), ("1.2.3.4.5", "1.0"), (" 1.1 ", "1.0"),
        ("1. 1", "1.0"), ("+1.1", "1.0"), ("-1.1", "1.0"), ("01.02", "1.1"),
        ("", "1.0"), ("1.2147483648", "1.0"), ("1..1", "1.0"), ("1.1.0.1", "1.1.0"),
    }.Select(c =>
    {
        var newer = Version.TryParse(c.Latest, out var latest);
        var older = Version.TryParse(c.Installed, out var installed);
        return new
        {
            latest = c.Latest, installed = c.Installed, latestParses = newer,
            installedParses = older, update = newer && older && latest > installed,
        };
    }).ToArray();

    static readonly (string File, string[] Entries)[] ZipCases =
    [
        ("InfoPanel.Demo.zip", ["InfoPanel.Demo/InfoPanel.Demo.dll"]),
        ("download.zip", ["InfoPanel.Demo/", "InfoPanel.Demo/InfoPanel.Demo.dll"]),
        ("InfoPanel.Demo.zip", ["InfoPanel.Demo.dll", "PluginInfo.ini"]),
        ("InfoPanel.Demo-v1.0.0.zip", ["InfoPanel.Demo.dll"]),
        ("InfoPanel.My.Plugin.zip", ["InfoPanel.My.Plugin/a.dll"]),
        ("x.zip", ["InfoPanel.My-Plugin/a.dll"]),
        ("x.zip", ["InfoPanel.Città/a.dll"]),
        ("x.zip", ["other/InfoPanel.Demo/a.dll"]),
        ("InfoPanel.Demo.zip", ["InfoPanel.Demo\\InfoPanel.Demo.dll"]),
        ("x.zip", ["InfoPanel.Demo/a.dll", "../escaped.txt"]),
        ("InfoPanel.Demo.zip", []),
    ];

    public static object Zips(string work) => ZipCases.Select((c, i) =>
    {
        var folder = Directory.CreateDirectory(Path.Combine(work, $"zip{i}")).FullName;
        var zip = Path.Combine(folder, c.File);
        using (var archive = ZipFile.Open(zip, ZipArchiveMode.Create))
        {
            foreach (var entry in c.Entries) archive.CreateEntry(entry);
        }
        FileUtil.External = Directory.CreateDirectory(Path.Combine(folder, "plugins")).FullName;
        var peeked = Copied.PeekZipPluginFolderName(zip);
        string? extracted = null, error = null;
        try
        {
            var path = Copied.UnzipPluginArchive(zip);
            extracted = path == null ? null : Path.GetRelativePath(FileUtil.External, path);
        }
        catch (Exception e) { error = e.GetType().Name; }
        return new { file = c.File, entries = c.Entries, peeked, extracted, error };
    }).ToArray();

    // Archives written by .NET, the writer of Compress-Archive: deflate, both layouts.
    public static void Fixtures(string work, string outFolder)
    {
        var plugin = Directory.CreateDirectory(Path.Combine(work, "InfoPanel.Demo")).FullName;
        Directory.CreateDirectory(Path.Combine(plugin, "runtimes"));
        File.WriteAllText(Path.Combine(plugin, "InfoPanel.Demo.dll"), new string('x', 4000));
        File.WriteAllText(Path.Combine(plugin, "PluginInfo.ini"), "[PluginInfo]\r\nName=Demo\r\nVersion=1.0.0\r\n");
        File.WriteAllText(Path.Combine(plugin, "runtimes", "native.dll"), "native");
        foreach (var (name, withFolder) in new[] { ("dotnet-structured.zip", true), ("dotnet-flat.zip", false) })
        {
            var target = Path.Combine(outFolder, name);
            File.Delete(target);
            ZipFile.CreateFromDirectory(plugin, target, CompressionLevel.Optimal, withFolder);
        }
    }
}
