// The writer and reader settings of ConfigModel (SaveSettingsInternalAsync, SaveProfiles)
// and of SharedModel.ExportProfile.
using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Xml;
using System.Xml.Serialization;

internal static class Files
{
    // SaveSettingsInternalAsync hands the serializer a stream: UTF-8 without a mark, and
    // Environment.NewLine as line end. The second writer says the same with the line end
    // spelled out; it must give the same bytes here before its "\r\n" stands for Windows.
    public static void WriteSettings<T>(string path, T value, string newline = "\r\n")
    {
        var serializer = new XmlSerializer(typeof(T));
        var asProgram = new MemoryStream();
        serializer.Serialize(asProgram, value);
        if (!asProgram.ToArray().SequenceEqual(Bytes(serializer, value, Environment.NewLine)))
            throw new InvalidOperationException("the explicit writer differs from the stream one");
        File.WriteAllBytes(path, Bytes(serializer, value, newline));
    }

    private static byte[] Bytes<T>(XmlSerializer serializer, T value, string newline)
    {
        var stream = new MemoryStream();
        var settings = new XmlWriterSettings { Indent = true, Encoding = new UTF8Encoding(false), NewLineChars = newline };
        using (var writer = XmlWriter.Create(stream, settings)) serializer.Serialize(writer, value);
        return stream.ToArray();
    }

    // SaveProfiles and ExportProfile: Encoding.UTF8, hence with a byte order mark.
    public static void Write<T>(string path, T value, string newline = "\r\n")
    {
        var settings = new XmlWriterSettings { Encoding = Encoding.UTF8, Indent = true, NewLineChars = newline };
        using var writer = XmlWriter.Create(path, settings);
        new XmlSerializer(typeof(T)).Serialize(writer, value);
    }

    public static T Read<T>(string path)
    {
        using var reader = XmlReader.Create(path);
        return (T)new XmlSerializer(typeof(T)).Deserialize(reader);
    }
}
