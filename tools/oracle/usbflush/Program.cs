// Prints the IL of the library methods behind `_reader.ReadFlush()` (TuringDevice.cs:344,
// :419, LianLiUsbScreenDevice.cs:249). The methods need a real device to run, so their
// behaviour is read from the shipped assembly instead.
using System.Reflection;
using System.Reflection.Emit;
using LibUsbDotNet;

var opcodes = typeof(OpCodes).GetFields(BindingFlags.Public | BindingFlags.Static)
    .Select(field => (OpCode)field.GetValue(null)!)
    .ToDictionary(code => (ushort)code.Value);

var reader = typeof(UsbEndpointReader);
Console.WriteLine($"{reader.Assembly.GetName().Name} {reader.Assembly.GetName().Version}");
foreach (var method in reader.GetMethods().Where(m => m.DeclaringType == reader))
{
    var parameters = string.Join(", ", method.GetParameters().Select(p => p.ParameterType.Name));
    if (method.Name == "ReadFlush" || (method.Name == "Read" && parameters == "Byte[], Int32, Int32&"))
    {
        Console.WriteLine($"== {method.ReturnType.Name} {method.Name}({parameters})");
        Dump(method);
    }
}

void Dump(MethodInfo method)
{
    var il = method.GetMethodBody()!.GetILAsByteArray()!;
    var at = 0;
    while (at < il.Length)
    {
        var start = at;
        ushort value = il[at++];
        if (value == 0xfe) value = (ushort)(0xfe00 | il[at++]);
        var code = opcodes[value];
        var operand = "";
        switch (code.OperandType)
        {
            case OperandType.InlineNone:
                break;
            case OperandType.ShortInlineBrTarget:
                operand = $"IL_{at + 1 + (sbyte)il[at]:x4}";
                at += 1;
                break;
            case OperandType.ShortInlineI:
            case OperandType.ShortInlineVar:
                operand = ((sbyte)il[at]).ToString();
                at += 1;
                break;
            case OperandType.InlineBrTarget:
                operand = $"IL_{at + 4 + BitConverter.ToInt32(il, at):x4}";
                at += 4;
                break;
            case OperandType.InlineMethod:
                var called = method.Module.ResolveMethod(BitConverter.ToInt32(il, at))!;
                operand = $"{called.DeclaringType!.Name}.{called.Name}/{called.GetParameters().Length}";
                at += 4;
                break;
            case OperandType.InlineType:
                operand = method.Module.ResolveType(BitConverter.ToInt32(il, at)).Name;
                at += 4;
                break;
            default:
                operand = BitConverter.ToInt32(il, at).ToString();
                at += 4;
                break;
        }
        Console.WriteLine($"IL_{start:x4}: {code.Name} {operand}".TrimEnd());
    }
}
