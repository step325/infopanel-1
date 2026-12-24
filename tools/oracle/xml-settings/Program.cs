using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using InfoPanel.Models;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: XmlSettings <output directory>");
    return 1;
}

WpfCheck.Run();
var output = Directory.CreateDirectory(args[0]).FullName;
string At(string name) => Path.Combine(output, name);

Files.WriteSettings(At("settings_default.xml"), new Settings());
Files.WriteSettings(At("settings_custom.xml"), Values.Settings());
var lines = new Settings { WebServerListenIp = "a\r\nb\rc\nd\te \"q\" 'a' <>&", SelectedItemColor = "" };
Files.WriteSettings(At("settings_texts.xml"), lines);
Files.WriteSettings(At("settings_devices_default.xml"), Devices.Default());
Files.WriteSettings(At("settings_devices_custom.xml"), Devices.Custom());
Devices.Names(At("panel_enums.tsv"));
Files.Write(At("profiles_default.xml"), new List<Profile> { Values.DefaultProfile() });
Files.Write(At("profiles_custom.xml"), Values.Profiles());
Files.Write(At("profiles_empty.xml"), new List<Profile>());
Files.Write(At("profile_archive.xml"), Values.Profile());

// Each case is written back with "\n". A profile without a Guid gets a random one when
// read; it is emptied so that the output can be compared.
void Case<T>(string name, string document, Action<T, string> write, Action<T> settle)
{
    var input = At($"read_{name}.in.xml");
    var result = At($"read_{name}.out.xml");
    File.WriteAllText(input, document);
    try
    {
        var value = Files.Read<T>(input);
        settle(value);
        write(value, result);
    }
    catch (InvalidOperationException error)
    {
        File.WriteAllText(result, "error");
        Console.WriteLine($"{name}: refused: {error.InnerException?.GetType().Name}");
    }
}

foreach (var (name, body) in ReadCases.ProfileCases)
    Case<List<Profile>>(name, ReadCases.Profiles(body), (value, path) => Files.Write(path, value, "\n"),
        value =>
        {
            foreach (var profile in value.Where(_ => !body.Contains("<Guid>"))) profile.Guid = Guid.Empty;
        });
foreach (var (name, body) in ReadCases.SettingsCases.Concat(DeviceCases.All))
    Case<Settings>(name, ReadCases.Settings(body), (value, path) => Files.WriteSettings(path, value, "\n"), _ => { });

EnumTables.Keys(At("keys.tsv"));
EnumTables.Modifiers(At("modifiers.tsv"));
EnumTables.Reads(At("modifier_reads.tsv"), "ModifierKeys", ReadCases.ModifierTexts, b => b.ModifierKeys.ToString("D"));
EnumTables.Reads(At("key_reads.tsv"), "Key", ReadCases.KeyTexts, b => b.Key.ToString("D"));
Console.WriteLine($".NET {Environment.Version}: wrote {output}");
return 0;
