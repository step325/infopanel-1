// What XmlSerializer writes and reads for the two enums of a hotkey.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Security;
using System.Text.RegularExpressions;
using System.Windows.Input;
using System.Xml;
using System.Xml.Serialization;
using InfoPanel.Models;

internal static class EnumTables
{
    private static readonly XmlSerializer Serializer = new(typeof(HotkeyBinding));

    private static string Written(HotkeyBinding binding, string element)
    {
        var text = new StringWriter();
        Serializer.Serialize(text, binding);
        return Regex.Match(text.ToString(), $"<{element}>(.*)</{element}>").Groups[1].Value;
    }

    // Every declared name, its value, and the name written for that value.
    public static void Keys(string path) => Lines(path,
        typeof(Key).GetFields(BindingFlags.Public | BindingFlags.Static).Select(field =>
        {
            var key = (Key)field.GetRawConstantValue();
            return $"{field.Name}\t{(int)key}\t{Written(new HotkeyBinding { Key = key }, "Key")}";
        }));

    public static void Modifiers(string path) => Lines(path, Enumerable.Range(0, 16).Select(value =>
        $"{value}\t{Written(new HotkeyBinding { ModifierKeys = (ModifierKeys)value }, "ModifierKeys")}"));

    // The text, with tab and line feed written \t and \n, and the value read or "error".
    public static void Reads(string path, string element, IEnumerable<string> texts,
        Func<HotkeyBinding, string> value) => Lines(path, texts.Select(text =>
        {
            var shown = text.Replace("\t", "\\t").Replace("\n", "\\n");
            var document = $"<HotkeyBinding><{element}>{SecurityElement.Escape(text)}</{element}></HotkeyBinding>";
            try
            {
                using var reader = XmlReader.Create(new StringReader(document));
                return $"{shown}\t{value((HotkeyBinding)Serializer.Deserialize(reader))}";
            }
            catch (InvalidOperationException)
            {
                return $"{shown}\terror";
            }
        }));

    private static void Lines(string path, IEnumerable<string> lines) =>
        File.WriteAllText(path, string.Concat(lines.Select(line => line + "\n")));
}
