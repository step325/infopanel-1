// The members of the WPF enums and the code of KeyInterop.VirtualKeyFromKey, both read
// from the real WindowsBase.dll. Its native code is for Windows, so it cannot be loaded
// here: the IL of the method, a switch that reads no token, is run as a dynamic method.
#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Reflection.Emit;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;

namespace InfoPanel.Oracle
{
    internal sealed class RealWpf : IDisposable
    {
        private readonly PEReader _file;
        private readonly MetadataReader _metadata;

        public RealWpf()
        {
            var path = typeof(RealWpf).Assembly.GetCustomAttributes<AssemblyMetadataAttribute>()
                .Single(a => a.Key == "WindowsBase").Value!;
            _file = new PEReader(File.OpenRead(path));
            _metadata = _file.GetMetadataReader();
        }

        private TypeDefinition Type(string name) => _metadata.TypeDefinitions
            .Select(_metadata.GetTypeDefinition)
            .Single(t => $"{_metadata.GetString(t.Namespace)}.{_metadata.GetString(t.Name)}" == name);

        /// <summary>Names and values of an enum, in the order of declaration.</summary>
        public IEnumerable<(string Name, int Value)> Members(string type) => Type(type).GetFields()
            .Select(_metadata.GetFieldDefinition)
            .Where(f => !f.GetDefaultValue().IsNil)
            .Select(f => (_metadata.GetString(f.Name), Constant(f)));

        private int Constant(FieldDefinition field) => _metadata
            .GetBlobReader(_metadata.GetConstant(field.GetDefaultValue()).Value).ReadInt32();

        public Func<int, int> VirtualKeyFromKey()
        {
            var method = Type("System.Windows.Input.KeyInterop").GetMethods()
                .Select(_metadata.GetMethodDefinition)
                .Single(m => _metadata.GetString(m.Name) == "VirtualKeyFromKey");
            var body = _file.GetMethodBody(method.RelativeVirtualAddress);
            var code = new DynamicMethod("VirtualKeyFromKey", typeof(int), new[] { typeof(int) });
            var info = code.GetDynamicILInfo();
            info.SetCode(body.GetILBytes(), body.MaxStack);
            var locals = body.LocalSignature;
            info.SetLocalSignature(locals.IsNil
                ? new byte[] { 7, 0 }
                : _metadata.GetBlobBytes(_metadata.GetStandaloneSignature(locals).Signature));
            return code.CreateDelegate<Func<int, int>>();
        }

        public void Dispose() => _file.Dispose();
    }
}
