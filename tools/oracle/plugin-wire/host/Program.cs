using PluginWireOracle;
using Serilog;

// Arguments: output folder of the recordings, test plugin DLL, scratch folder.
var outDir = Path.GetFullPath(args[0]);
var plugin = Path.GetFullPath(args[1]);
Directory.CreateDirectory(outDir);
Directory.CreateDirectory(Path.Combine(args[2], "tmp"));
Directory.SetCurrentDirectory(args[2]);

// The host writes the settings under LocalApplicationData and sends that path to the app:
// an absolute path that names no user and still lands in the scratch folder.
Environment.SetEnvironmentVariable("XDG_DATA_HOME", "/proc/self/cwd/data");
Environment.SetEnvironmentVariable("TMPDIR", "/proc/self/cwd/tmp"); // the socket of the named pipe

// The host logs the CLR type of each value it receives: printed as evidence.
Log.Logger = new LoggerConfiguration().MinimumLevel.Debug()
    .WriteTo.Console(outputTemplate: "   host {Level:u3} {Message:lj}{NewLine}").CreateLogger();

await Pipes.Record("session", Pipes.Mode.HostExe, plugin, outDir, Sessions.Everything);
await Pipes.Record("app-exe", Pipes.Mode.AppExe, plugin, outDir, Sessions.StartAndStop);
await Pipes.Record("errors", Pipes.Mode.HostExe, "/proc/self/cwd/missing/missing.dll", outDir, Sessions.Failures);
Log.CloseAndFlush();
