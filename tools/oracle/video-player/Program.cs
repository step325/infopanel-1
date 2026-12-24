// What the player of the original (InfoPanel/Lib/FlyleafLib.dll) does, read from its CIL
// without loading it: the colour matrix it gives a video that declares none, how it opens
// an m3u list and which size it reports. Usage: dotnet run -c Release
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection.Emit;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;

var path = args.Length > 0 ? args[0] : Path.Combine(
    AppContext.BaseDirectory, "../../../../../../InfoPanel/Lib/FlyleafLib.dll");
using var pe = new PEReader(File.OpenRead(path));
var reader = pe.GetMetadataReader();
var codes = typeof(OpCodes).GetFields().Select(f => (OpCode)f.GetValue(null)!)
    .ToDictionary(c => (ushort)c.Value);

foreach (var type in reader.TypeDefinitions.Select(reader.GetTypeDefinition))
{
    var name = reader.GetString(type.Name);
    if (name is not ("VideoStream" or "OpenDefault" or "M3UPlaylist")) continue;
    foreach (var method in type.GetMethods().Select(reader.GetMethodDefinition))
    {
        if (method.RelativeVirtualAddress == 0) continue;
        var lines = Decode(pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!);
        var full = name == "M3UPlaylist" || lines.Any(l => l.Contains("\"m3u\""))
            // The colour matrix: the labels recognised and the rule of the height.
            || (name == "VideoStream" && lines.Any(l => l.EndsWith(" set_ColorSpace")));
        var shown = full ? lines : Around(lines, "set_Width", "set_Height");
        if (shown.Count == 0) continue;
        Console.WriteLine($"== {name}.{reader.GetString(method.Name)}");
        foreach (var line in shown) Console.WriteLine(line);
    }
}

// The lines around every match, each once.
List<string> Around(List<string> lines, params string[] wanted) => lines
    .Where((_, at) => Enumerable.Range(Math.Max(0, at - 7), 14)
        .Any(near => near < lines.Count && wanted.Any(lines[near].Contains)))
    .ToList();

List<string> Decode(byte[] il)
{
    var lines = new List<string>();
    for (var at = 0; at < il.Length;)
    {
        var offset = at;
        ushort value = il[at++];
        if (value == 0xfe) value = (ushort)(0xfe00 | il[at++]);
        var code = codes[value];
        var operand = Operand(code, il, ref at);
        lines.Add($"  IL_{offset:x4} {code.Name} {operand}");
    }
    return lines;
}

string Operand(OpCode code, byte[] il, ref int at)
{
    var start = at;
    switch (code.OperandType)
    {
        case OperandType.InlineNone: return "";
        case OperandType.ShortInlineBrTarget:
        case OperandType.ShortInlineI:
        case OperandType.ShortInlineVar: at += 1; return ((sbyte)il[start]).ToString();
        case OperandType.InlineVar: at += 2; return BitConverter.ToInt16(il, start).ToString();
        case OperandType.InlineI8:
        case OperandType.InlineR: at += 8; return "";
        case OperandType.InlineSwitch:
            at += 4 + 4 * BitConverter.ToInt32(il, start); return "";
        case OperandType.InlineBrTarget: at += 4; return BitConverter.ToInt32(il, start).ToString();
        case OperandType.InlineString:
            at += 4;
            var handle = MetadataTokens.UserStringHandle(BitConverter.ToInt32(il, start) & 0xffffff);
            return "\"" + reader.GetUserString(handle) + "\"";
        case OperandType.InlineI: at += 4; return BitConverter.ToInt32(il, start).ToString();
        case OperandType.ShortInlineR: at += 4; return "";
        default: at += 4; return Member(BitConverter.ToInt32(il, start));
    }
}

string Member(int token)
{
    var handle = MetadataTokens.EntityHandle(token);
    return handle.Kind switch
    {
        HandleKind.MethodDefinition => reader.GetString(
            reader.GetMethodDefinition((MethodDefinitionHandle)handle).Name),
        HandleKind.FieldDefinition => reader.GetString(
            reader.GetFieldDefinition((FieldDefinitionHandle)handle).Name),
        HandleKind.MemberReference => reader.GetString(
            reader.GetMemberReference((MemberReferenceHandle)handle).Name),
        HandleKind.TypeReference => reader.GetString(
            reader.GetTypeReference((TypeReferenceHandle)handle).Name),
        HandleKind.TypeDefinition => reader.GetString(
            reader.GetTypeDefinition((TypeDefinitionHandle)handle).Name),
        _ => $"token {token:x8}",
    };
}
