// Prints the settings of the serial ports the C# program builds, without opening any.
// Used by crates/ip-transport/tests/serial.rs.
using System.IO.Ports;
using System.Reflection;
using TuringSmartScreenLib;

static void Print(string label, SerialPort p) => Console.WriteLine(
    $"{label}: baud={p.BaudRate} data={p.DataBits} parity={p.Parity} stop={p.StopBits} " +
    $"handshake={p.Handshake} dtr={p.DtrEnable} rts={p.RtsEnable}");

// The .NET defaults: what a driver gets for every property it does not set.
Print(".NET default", new SerialPort("COM1", 115200));

// Every revision of the library, as its constructor leaves the port.
const BindingFlags All = BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;
var assembly = typeof(ScreenType).Assembly;
foreach (var type in assembly.GetTypes().Where(t => t.Name.StartsWith("TuringSmartScreenRevision")).OrderBy(t => t.Name))
{
    var constructor = type.GetConstructors(All).OrderBy(c => c.GetParameters().Length).First();
    var arguments = constructor.GetParameters()
        .Select(p => p.ParameterType == typeof(string) ? (object)"COM1" : p.HasDefaultValue ? p.DefaultValue! : Activator.CreateInstance(p.ParameterType)!)
        .ToArray();
    var screen = constructor.Invoke(arguments);
    for (var t = type; t != null; t = t.BaseType)
        foreach (var field in t.GetFields(All | BindingFlags.DeclaredOnly).Where(f => f.FieldType == typeof(SerialPort)))
            Print(type.Name, (SerialPort)field.GetValue(screen)!);
}
