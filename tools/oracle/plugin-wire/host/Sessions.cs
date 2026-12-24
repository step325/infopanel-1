using StreamJsonRpc;

namespace PluginWireOracle;

/// <summary>What the app does in each recording. The Rust tests repeat the same calls.</summary>
internal static class Sessions
{
    /// <summary>Every method and every notification at least once.</summary>
    public static async Task Everything(App app)
    {
        await app.InitializeAsync();
        await app.Loaded();
        await App.Until(() => app.Updates >= 2); // the null text is sent again every round
        await app.Action("wire", "Change");
        var seen = app.Updates;
        await App.Until(() => app.Updates > seen);
        await App.Until(() => app.Performances >= 1);

        await app.Properties("wire");
        await app.Properties("ghost");
        await app.Apply("wire", "flag", false);
        await app.Apply("wire", "count", 7);
        await app.Apply("wire", "ratio", 0.25);
        await app.Apply("wire", "ratio", 2.0);
        await app.Apply("wire", "title", "Città °C \"x\" \\ /\n\t\r\b\f\u0001");
        await app.Apply("wire", "mode", "b");
        await app.Apply("wire", "title", null);
        await app.Apply("wire", "count", 2.5);
        await app.Apply("wire", "unknown", 1);
        await app.Apply("wire", "title", "boom");
        await app.Apply("ghost", "flag", true);

        await app.Action("wire", "Grow");
        await app.Action("wire", "Fail");
        await app.Action("wire", "Nope");
        await app.Action("ghost", "Change");
        await App.Until(() => app.Resizes >= 1 && app.Errors >= 3);
        await app.ShutdownAsync();
    }

    public static async Task StartAndStop(App app)
    {
        await app.InitializeAsync();
        await app.Loaded();
        await app.ShutdownAsync();
    }

    /// <summary>Errors of JSON-RPC itself: an exception in a method and an unknown method.</summary>
    public static async Task Failures(App app)
    {
        await Expect(app.InitializeAsync());
        await Expect(app.Rpc.InvokeAsync("NoSuchMethodAsync"));
    }

    private static async Task Expect(Task call)
    {
        try { await call; }
        catch (RemoteRpcException ex)
        {
            Console.WriteLine($"observed: {ex.GetType().Name} {ex.ErrorCode}: {ex.Message}");
            return;
        }
        throw new InvalidOperationException("the call should have failed");
    }
}
