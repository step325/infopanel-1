using InfoPanel.Plugins;

namespace FrameworksPlugin;

public class Frameworks : BasePlugin
{
    public Frameworks() : base("frameworks-plugin", "Frameworks", "Uses what InfoPanel.exe brings.")
    {
    }

    public override TimeSpan UpdateInterval => TimeSpan.FromSeconds(1);

    public override void Initialize()
    {
    }

    // One type of each framework: without it this method does not even start, and the host
    // reports the plugin as failed instead of listing it.
    public override void Load(List<IPluginContainer> containers)
    {
        var container = new PluginContainer("found", "Found");
        container.Entries.Add(new PluginText("wpf", "WPF",
            System.Windows.Media.Color.FromRgb(1, 2, 3).ToString()));
        container.Entries.Add(new PluginText("forms", "Windows Forms",
            new System.Windows.Forms.Padding(1).ToString()));
        container.Entries.Add(new PluginText("web", "ASP.NET",
            new Microsoft.AspNetCore.Http.PathString("/panel").ToString()));
        containers.Add(container);
    }

    public override Task UpdateAsync(CancellationToken cancellationToken) => Task.CompletedTask;

    public override void Update()
    {
    }

    public override void Close()
    {
    }
}
