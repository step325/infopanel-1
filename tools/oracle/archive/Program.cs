using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Xml;
using System.Xml.Serialization;
using InfoPanel.Models;

if (args is ["write", var directory, var items])
{
    var output = Directory.CreateDirectory(directory).FullName;
    var scratch = Directory.CreateTempSubdirectory("archive-oracle").FullName;
    var stamp = new DateTime(2026, 1, 2, 3, 4, 6);
    string Source(string name, byte[] bytes)
    {
        var path = Path.Combine(scratch, name);
        File.WriteAllBytes(path, bytes);
        File.SetLastWriteTime(path, stamp);
        return path;
    }
    var logo = Source("logo.png", Encoding.ASCII.GetBytes("not really a png"));
    var frame = Source("frame & 1.png", Enumerable.Repeat((byte)'f', 4096).ToArray());
    var displayItems = Source("items.xml", File.ReadAllBytes(items));
    var profileXml = ProfileXml(Exported());
    File.WriteAllBytes(Path.Combine(output, "export_profile.xml"), profileXml);

    // ExportProfile. Its asset entries are Path.Combine("assets", name): "assets\name" on
    // Windows, spelled out here, and "assets/name" elsewhere.
    foreach (var (file, separator, folderEntry) in new[]
        { ("windows.infopanel", "\\", true), ("slash.infopanel", "/", false) })
    {
        var path = Path.Combine(output, file);
        File.Delete(path);
        using var archive = ZipFile.Open(path, ZipArchiveMode.Create);
        var entry = archive.CreateEntry("Profile.xml");
        entry.LastWriteTime = stamp;
        using (var stream = entry.Open()) stream.Write(profileXml);
        archive.CreateEntryFromFile(displayItems, "DisplayItems.xml");
        // A folder entry, which ExportProfile never writes but other zip tools do.
        if (folderEntry) archive.CreateEntry("assets/").LastWriteTime = stamp;
        archive.CreateEntryFromFile(logo, "assets" + separator + "logo.png");
        archive.CreateEntryFromFile(frame, "assets" + separator + "frame & 1.png");
    }
    Directory.Delete(scratch, true);
    Console.WriteLine($".NET {Environment.Version}: wrote {output}");
    return 0;
}

if (args is ["read", var source])
{
    // The classification of ImportProfile.
    using var archive = ZipFile.OpenRead(source);
    foreach (var entry in archive.Entries)
    {
        var kind = entry.FullName.Equals("Profile.xml", StringComparison.OrdinalIgnoreCase) ? "profile"
            : entry.FullName.Equals("DisplayItems.xml", StringComparison.OrdinalIgnoreCase) ? "items"
            : entry.FullName.StartsWith("assets/", StringComparison.OrdinalIgnoreCase)
              || entry.FullName.StartsWith("assets\\", StringComparison.OrdinalIgnoreCase) ? "asset"
            : "ignored";
        using var bytes = new MemoryStream();
        using (var stream = entry.Open()) stream.CopyTo(bytes);
        Console.WriteLine($"{kind}\t{entry.FullName}\t{entry.Name}\t{bytes.Length}");
        if (kind != "profile") continue;
        bytes.Position = 0;
        using var reader = XmlReader.Create(bytes);
        var profile = (Profile)new XmlSerializer(typeof(Profile)).Deserialize(reader);
        Console.WriteLine($"\tName={profile.Name} Width={profile.Width} Height={profile.Height} "
            + $"Active={profile.Active} Font={profile.Font} Color={profile.Color}");
    }
    return 0;
}

Console.Error.WriteLine("usage: Archive write <directory> <items.xml> | Archive read <archive>");
return 1;

// The profile ExportProfile builds; its random Guid is fixed here.
static Profile Exported() => new("My screen: 1/2", 1920, 480)
{
    Guid = Guid.Parse("b1480583-5510-4f08-9ecb-acc427ab1afe"),
    ShowFps = true, BackgroundColor = "#80000000", Font = "Segoe UI", FontSize = 48,
    Color = "#FF00FF00", OpenGL = true, FontScale = 1.5f,
};

// The writer of ExportProfile, with the Windows line end.
static byte[] ProfileXml(Profile profile)
{
    var stream = new MemoryStream();
    var settings = new XmlWriterSettings { Encoding = Encoding.UTF8, Indent = true, NewLineChars = "\r\n" };
    using (var writer = XmlWriter.Create(stream, settings))
        new XmlSerializer(typeof(Profile)).Serialize(writer, profile);
    return stream.ToArray();
}
