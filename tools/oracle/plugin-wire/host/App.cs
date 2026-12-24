using InfoPanel.Plugins.Ipc;
using StreamJsonRpc;

namespace PluginWireOracle;

/// <summary>
/// The app side of PluginHostConnection: same JsonRpc construction, same options, same calls.
/// The notifications are only counted, so that a session can wait for them.
/// </summary>
internal sealed class App : IPluginClientCallback, IDisposable
{
    private readonly TaskCompletionSource _pluginsLoaded = new();

    public int Updates, Errors, Performances, Resizes;
    public JsonRpc Rpc { get; }

    public App(Stream stream)
    {
        Rpc = new JsonRpc(stream);
        Rpc.AddLocalRpcTarget<IPluginClientCallback>(this, new JsonRpcTargetOptions { NotifyClientOfEvents = false });
        Rpc.StartListening();
    }

    public async Task InitializeAsync()
    {
        using var initCts = new CancellationTokenSource(TimeSpan.FromSeconds(30));
        await Rpc.InvokeWithCancellationAsync<List<PluginMetadataDto>>(
            nameof(IPluginHostService.InitializeAsync),
            cancellationToken: initCts.Token);
    }

    public Task Loaded() => _pluginsLoaded.Task.WaitAsync(TimeSpan.FromSeconds(10));

    public Task Action(string pluginId, string methodName) =>
        Rpc.InvokeAsync(nameof(IPluginHostService.InvokeActionAsync), pluginId, methodName);

    public Task Properties(string pluginId) =>
        Rpc.InvokeAsync<List<PluginConfigPropertyDto>>(
            nameof(IPluginHostService.GetConfigPropertiesAsync), pluginId);

    public Task Apply(string pluginId, string key, object? value) =>
        Rpc.InvokeAsync<List<PluginConfigPropertyDto>>(
            nameof(IPluginHostService.ApplyConfigAsync), pluginId, key, value);

    public async Task ShutdownAsync()
    {
        try
        {
            using var cts = new CancellationTokenSource(TimeSpan.FromSeconds(5));
            await Rpc.InvokeWithCancellationAsync(
                nameof(IPluginHostService.ShutdownAsync),
                cancellationToken: cts.Token);
            Console.WriteLine("observed: ShutdownAsync was answered");
        }
        catch (Exception ex)
        {
            Console.WriteLine($"observed: ShutdownAsync failed with {ex.GetType().Name}: {ex.Message}");
        }
    }

    public static async Task Until(Func<bool> condition)
    {
        var end = DateTime.UtcNow.AddSeconds(10);
        while (!condition())
        {
            if (DateTime.UtcNow > end) throw new TimeoutException("the host did not send what was expected");
            await Task.Delay(10);
        }
    }

    public void OnPluginsLoaded(List<PluginMetadataDto> plugins, Dictionary<string, List<ContainerDto>> containersByPluginId) =>
        _pluginsLoaded.TrySetResult();
    public void OnSensorUpdate(List<SensorUpdateBatchDto> updates) => Interlocked.Increment(ref Updates);
    public void OnPluginError(string pluginId, string errorMessage) => Interlocked.Increment(ref Errors);
    public void OnPerformanceUpdate(List<PluginPerformanceDto> performances) => Interlocked.Increment(ref Performances);
    public void OnImageResize(string pluginId, ImageDescriptorDto descriptor) => Interlocked.Increment(ref Resizes);

    public void Dispose() => Rpc.Dispose();
}
