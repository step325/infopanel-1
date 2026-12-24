# Files written by .NET

Every `.xml` here was written by `tools/oracle/xml-items` (.NET 8.0.34), which compiles
the model classes of the Windows program, unchanged, and serialises them with the
settings of `SharedModel.SaveDisplayItems`. `\r\n` is set explicitly, as on Windows;
`*_lf.xml` and `read_*.out.xml` use `\n`. The `read_*.in.xml` files are hand written;
their `.out.xml` is what the program reads from them, saved again (`error` when it
refuses the file). The default font of the oracle is fixed to `Arial`.
`read_prefix_rewritten.in.xml` (`NamespaceCases.cs`) is, byte for byte, what the Rust writes
for `read_prefix.in.xml`: its `.out.xml` shows that .NET reads the two the same way.

`layer_colors.tsv` says which texts the setter of `LayerColor` accepts (`SKColor.Parse`
of SkiaSharp 3.119.2), with tab and line feed written `\t` and `\n`.

    dotnet build -c Release tools/oracle/xml-items
    dotnet tools/oracle/xml-items/bin/Release/net8.0/XmlItems.dll crates/ip-model/tests/data/oracle

## `config/`

Written by `tools/oracle/xml-settings`, which compiles `Profile.cs`, `Settings.cs`,
`HotkeyBinding.cs`, the panel devices and their model tables of the Windows program,
unchanged, and serialises them as
`ConfigModel` does: `profiles*.xml` and `profile_archive.xml` with a byte order mark,
`settings*.xml` without. The line end is `\r\n`; `read_*.out.xml` use `\n`.
`settings_devices_*.xml` hold one panel device of each family, `panel_enums.tsv` the name
written for every declared member of the enums a device saves. `keys.tsv` and `modifiers.tsv` hold
what is written for every member of the two WPF enums, `*_reads.tsv` what each text is
read as. The default font is fixed to `Arial`.

    dotnet build -c Release tools/oracle/xml-settings
    dotnet tools/oracle/xml-settings/bin/Release/net8.0/XmlSettings.dll crates/ip-model/tests/data/oracle/config
