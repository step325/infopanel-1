using InfoPanel.Plugins;

namespace WirePlugin;

/// <summary>No configuration, no image, its own update loop and an ephemeral container.</summary>
public class Bare() : BasePlugin("bare", "Bare", "")
{
    public override TimeSpan UpdateInterval => TimeSpan.FromSeconds(1);
    public override void Initialize() { }
    public override void Close() { }
    public override void Update() { }
    public override Task UpdateAsync(CancellationToken cancellationToken) => Task.CompletedTask;

    public override void Load(List<IPluginContainer> containers)
    {
        var drive = new PluginContainer("drive", "Drive", true);
        drive.Entries.Add(new PluginSensor("free", "Free", 3f, " GB"));
        containers.Add(drive);
    }
}

/// <summary>Fails while loading, so the host reports an error before the list of plugins.</summary>
public class Broken() : BasePlugin("broken", "Broken", "")
{
    public override TimeSpan UpdateInterval => TimeSpan.Zero;
    public override void Initialize() => throw new InvalidOperationException("no hardware");
    public override void Close() { }
    public override void Update() { }
    public override Task UpdateAsync(CancellationToken cancellationToken) => Task.CompletedTask;
    public override void Load(List<IPluginContainer> containers) { }
}
