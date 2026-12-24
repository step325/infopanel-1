// Fails unless the enums of WpfKeys.cs are those of the real WindowsBase.dll: XmlSerializer
// writes the first member declared with a value, so the order counts.
using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;

internal static class WpfCheck
{
    public static void Run()
    {
        var path = typeof(WpfCheck).Assembly.GetCustomAttributes<AssemblyMetadataAttribute>()
            .Single(a => a.Key == "WindowsBase").Value;
        using var file = new PEReader(File.OpenRead(path));
        var metadata = file.GetMetadataReader();
        foreach (var type in new[] { typeof(System.Windows.Input.Key), typeof(System.Windows.Input.ModifierKeys) })
        {
            var real = Members(metadata, type.FullName);
            var copy = string.Join(" ", type.GetFields(BindingFlags.Public | BindingFlags.Static)
                .Select(f => $"{f.Name}={(int)f.GetRawConstantValue()}"));
            if (real != copy) throw new InvalidOperationException($"{type.Name} differs from WPF: {real}");
        }
    }

    private static string Members(MetadataReader metadata, string fullName)
    {
        var type = metadata.TypeDefinitions.Select(metadata.GetTypeDefinition).Single(t =>
            $"{metadata.GetString(t.Namespace)}.{metadata.GetString(t.Name)}" == fullName);
        var constants = type.GetFields().Select(metadata.GetFieldDefinition)
            .Where(f => !f.GetDefaultValue().IsNil)
            .Select(f => $"{metadata.GetString(f.Name)}={Value(metadata, f)}");
        return string.Join(" ", constants);
    }

    private static int Value(MetadataReader metadata, FieldDefinition field) =>
        metadata.GetBlobReader(metadata.GetConstant(field.GetDefaultValue()).Value).ReadInt32();
}
