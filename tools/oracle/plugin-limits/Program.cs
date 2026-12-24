// The app side calls a host whose method outlasts the limit of the caller and takes no
// CancellationToken, as the methods of IPluginHostService (IPluginHostService.cs:5-9).
using System.Diagnostics;
using System.IO.Pipes;
using InfoPanel.Plugins.Ipc;
using StreamJsonRpc;

// Scaled down, then the real 30 seconds of PluginHostConnection.cs:142, then the real 5
// seconds that PluginHostConnection.cs:205 puts on ShutdownAsync.
foreach (var (limit, work, shutdown) in new[]
{
    (1_000, 4_000, false), (30_000, 33_000, false), (5_000, 9_000, true),
})
{
    var name = $"InfoPanel.Oracle.{Guid.NewGuid():N}";
    using var server = new NamedPipeServerStream(
        name, PipeDirection.InOut, 1, PipeTransmissionMode.Byte, PipeOptions.Asynchronous);
    using var client = new NamedPipeClientStream(".", name, PipeDirection.InOut, PipeOptions.Asynchronous);
    var waiting = server.WaitForConnectionAsync();
    await client.ConnectAsync(5_000);
    await waiting;

    using var host = JsonRpc.Attach(client, new SlowHost(work));
    using var _jsonRpc = new JsonRpc(server);
    _jsonRpc.StartListening();

    var watch = Stopwatch.StartNew();
    try
    {
        if (shutdown)
        {
            // PluginHostConnection.cs:205-209, with the limit as a parameter.
            using var cts = new CancellationTokenSource(TimeSpan.FromMilliseconds(limit));
            await _jsonRpc.InvokeWithCancellationAsync(
                nameof(IPluginHostService.ShutdownAsync),
                cancellationToken: cts.Token);

            Console.WriteLine($"ShutdownAsync, limit {limit} ms, method {work} ms: answer after "
                + $"{watch.ElapsedMilliseconds} ms, token cancelled: {cts.IsCancellationRequested}");
            continue;
        }

        // PluginHostConnection.cs:141-146, with the limit as a parameter.
        using var initCts = new CancellationTokenSource();
        initCts.CancelAfter(TimeSpan.FromMilliseconds(limit));

        var metadata = await _jsonRpc.InvokeWithCancellationAsync<List<PluginMetadataDto>>(
            nameof(IPluginHostService.InitializeAsync),
            cancellationToken: initCts.Token);

        Console.WriteLine($"limit {limit} ms, method {work} ms: answer with {metadata.Count} "
            + $"plugins after {watch.ElapsedMilliseconds} ms, token cancelled: {initCts.IsCancellationRequested}");
    }
    catch (Exception e)
    {
        Console.WriteLine($"limit {limit} ms, method {work} ms: {e.GetType().Name} "
            + $"after {watch.ElapsedMilliseconds} ms");
    }
}

internal sealed class SlowHost(int work)
{
    // A plugin that is slow to stop: HostService.ShutdownAsync awaits its update and Close().
    public async Task ShutdownAsync() => await Task.Delay(work);

    public async Task<List<PluginMetadataDto>> InitializeAsync()
    {
        await Task.Delay(work);
        return [new PluginMetadataDto()];
    }
}
