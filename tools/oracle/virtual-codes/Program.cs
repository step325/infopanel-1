// One line for each virtual-key code, "code name", as WPF names it.
using System;
using System.IO;
using System.Reflection;

var wpf = Assembly.LoadFile(Path.Combine(AppContext.BaseDirectory, "wpf", "WindowsBase.dll"));
var interop = wpf.GetType("System.Windows.Input.KeyInterop", throwOnError: true)!;
var fromVirtualKey = interop.GetMethod("KeyFromVirtualKey")!;
for (var code = 0; code < 256; code++)
{
    Console.WriteLine($"{code} {fromVirtualKey.Invoke(null, new object[] { code })}");
}
