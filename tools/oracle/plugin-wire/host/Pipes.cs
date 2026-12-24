using System.IO.Pipes;
using InfoPanel.Plugins.Host;
using StreamJsonRpc;

namespace PluginWireOracle;

/// <summary>One named pipe with the app on the server end and a plugin host on the other.</summary>
internal static class Pipes
{
    /// <summary>The two ways the original starts a host.</summary>
    public enum Mode { HostExe, AppExe }

    public static async Task Record(string name, Mode mode, string pluginPath, string outDir, Func<App, Task> script)
    {
        Console.WriteLine($"== session {name} ({mode})");
        // Saved settings of a previous session. The folder must exist, or .NET answers an empty
        // path for LocalApplicationData.
        if (Directory.Exists("data")) Directory.Delete("data", true);
        Directory.CreateDirectory("data");

        var pipeName = $"InfoPanel.Plugin.{Guid.NewGuid():N}";
        await using var server = new NamedPipeServerStream(
            pipeName, PipeDirection.InOut, 1, PipeTransmissionMode.Byte, PipeOptions.Asynchronous);
        var host = Task.Run(() => RunHost(pipeName, mode, pluginPath));
        await server.WaitForConnectionAsync();

        var recording = new RecordingStream(server);
        using (var app = new App(recording))
        {
            await script(app);
            await Task.Delay(200); // lets the last bytes of the host arrive
        }
        await host.WaitAsync(TimeSpan.FromSeconds(10));

        File.WriteAllBytes(Path.Combine(outDir, $"{name}.app.bin"), recording.Written);
        File.WriteAllBytes(Path.Combine(outDir, $"{name}.host.bin"), recording.Received);
        Console.WriteLine($"   app wrote {recording.Written.Length} bytes, host sent {recording.Received.Length}");
    }

    // InfoPanel.Plugins.Host/Program.cs and, for AppExe, InfoPanel/Program.cs.
    private static async Task RunHost(string pipeName, Mode mode, string pluginPath)
    {
        using var pipeStream = new NamedPipeClientStream(".", pipeName, PipeDirection.InOut, PipeOptions.Asynchronous);
        await pipeStream.ConnectAsync(30000);
        var hostService = new HostService(pluginPath);

        if (mode == Mode.AppExe)
        {
            using var attached = JsonRpc.Attach(pipeStream, hostService);
            hostService.SetJsonRpc(attached);
            await Completion(attached);
            return;
        }

        using var jsonRpc = new JsonRpc(pipeStream, pipeStream);
        jsonRpc.AddLocalRpcTarget(hostService);
        hostService.SetJsonRpc(jsonRpc);
        hostService.OnShutdownRequested = () => jsonRpc.Dispose();
        jsonRpc.StartListening();
        await Completion(jsonRpc);
    }

    private static async Task Completion(JsonRpc rpc)
    {
        try { await rpc.Completion; }
        catch (Exception ex) { Console.WriteLine($"   host connection ended with {ex.GetType().Name}"); }
    }
}
