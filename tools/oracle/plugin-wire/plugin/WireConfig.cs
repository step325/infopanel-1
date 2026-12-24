using InfoPanel.Plugins;

namespace WirePlugin;

public partial class Wire
{
    private bool _flag = true;
    private int _count = 5;
    private double _ratio = 0.5;
    private string _title = "Hello";
    private string _mode = "a";

    public IReadOnlyList<PluginConfigProperty> ConfigProperties =>
    [
        new() { Key = "flag", DisplayName = "Flag", Description = "Enabled", Type = PluginConfigType.Boolean, Value = _flag },
        new() { Key = "count", DisplayName = "Count", Type = PluginConfigType.Integer, Value = _count, MinValue = 0, MaxValue = 10, Step = 1 },
        new() { Key = "ratio", DisplayName = "Ratio", Type = PluginConfigType.Double, Value = _ratio, MinValue = double.NegativeInfinity, MaxValue = 2.5 },
        new() { Key = "title", DisplayName = "Title", Type = PluginConfigType.String, Value = _title },
        new() { Key = "mode", DisplayName = "Mode", Type = PluginConfigType.Choice, Value = _mode, Options = ["a", "b"] },
        new() { Key = "nothing", DisplayName = "Nothing", Type = PluginConfigType.String, Value = null },
    ];

    public void ApplyConfig(string key, object? value)
    {
        // Printed to observe what the host really hands to a plugin.
        Console.WriteLine($"plugin got {key}=[{value}] ({value?.GetType().Name ?? "null"})");
        switch (key)
        {
            case "flag" when value is bool flag:
                _flag = flag;
                if (!flag) _count = 0; // one property changes another
                break;
            case "count" when value is int count: _count = count; break;
            case "ratio" when value is double ratio: _ratio = ratio; break;
            case "title" when value is "boom": throw new InvalidOperationException("boom °");
            case "title": _title = value as string ?? ""; break;
            case "mode" when value is string mode: _mode = mode; break;
        }
    }
}
