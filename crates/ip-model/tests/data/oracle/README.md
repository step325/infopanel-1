# Files written by .NET

Every `.xml` here was written by `tools/oracle/xml-items` (.NET 8.0.34), which compiles
the model classes of the Windows program, unchanged, and serialises them with the
settings of `SharedModel.SaveDisplayItems`. `\r\n` is set explicitly, as on Windows;
`*_lf.xml` and `read_*.out.xml` use `\n`. The `read_*.in.xml` files are hand written;
their `.out.xml` is what the program reads from them, saved again (`error` when it
refuses the file). The default font of the oracle is fixed to `Arial`.

`layer_colors.tsv` says which texts the setter of `LayerColor` accepts (`SKColor.Parse`
of SkiaSharp 3.119.2), with tab and line feed written `\t` and `\n`.

    dotnet build -c Release tools/oracle/xml-items
    dotnet tools/oracle/xml-items/bin/Release/net8.0/XmlItems.dll crates/ip-model/tests/data/oracle
