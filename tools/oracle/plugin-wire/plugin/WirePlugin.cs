using System.Data;
using InfoPanel.Plugins;
using InfoPanel.Plugins.Graphics;

namespace WirePlugin;

/// <summary>A synchronous, configurable plugin with an image: values change only on actions.</summary>
public partial class Wire() : BasePlugin("wire", "Wire °", "Wire \"test\" plugin"),
    IPluginConfigurable, IPluginImageProvider
{
    private readonly PluginSensor _load = new("load", "Load", 12.5f, "%");
    private readonly PluginSensor _nan = new("nan", "Not a number", float.NaN, "°C");
    private readonly PluginSensor _high = new("high", "Infinity", float.PositiveInfinity, null);
    private readonly PluginSensor _low = new("low", "Negative infinity", float.NegativeInfinity, "");
    private readonly PluginSensor _tenth = new("tenth", "Tenth", 0.1f, "s");
    private readonly PluginSensor _huge = new("huge", "Huge", 1e20f, "B");
    private readonly PluginText _greeting = new("greeting", "Greeting", "Città \"°C\"\n\\/");
    private readonly PluginText _late = new("late", "Late text", null!);
    private readonly DataTable _rows = new();
    private IPluginImageWriter? _canvas;

    public override TimeSpan UpdateInterval => TimeSpan.Zero;

    public IReadOnlyList<PluginImageDescriptor> ImageDescriptors { get; } =
        [new("canvas", "Canvas °", 4, 2)];

    public override void Initialize() { }
    public override void Close() { }
    public override void Update() { }
    public override Task UpdateAsync(CancellationToken cancellationToken) => Task.CompletedTask;

    public void OnImageBuffersReady(IReadOnlyDictionary<string, IPluginImageWriter> writers) =>
        _canvas = writers["canvas"];

    public override void Load(List<IPluginContainer> containers)
    {
        _rows.Columns.Add("Process", typeof(object));
        _rows.Columns.Add("CPU", typeof(object));
        _rows.Columns.Add("Extra", typeof(object));
        _rows.Rows.Add(new PluginText("name", "Name", "a.exe"),
            new PluginSensor("cpu", "CPU °", 45.25f, "%"), "plain");
        _rows.Rows.Add(null, 5, new PluginSensor("n", "Nan", float.NaN, null));

        var values = new PluginContainer("values", "Values");
        values.Entries.AddRange([_load, _nan, _high, _low, _tenth, _huge, _greeting, _late,
            new PluginTable("table", "Table", _rows, "0:200|1:60"),
            new PluginTable("empty", "No data", null!, ""),
            new Marker()]);
        containers.Add(values);
    }

    [PluginAction("Change values")]
    public void Change()
    {
        _load.Value = 80;
        _greeting.Value = "bye";
        _late.Value = "now set";
        _rows.Rows.Add(new PluginText("name", "Name", "b.exe"),
            new PluginSensor("cpu", "CPU °", 1f, "%"), "more");
    }

    [PluginAction("Grow image")]
    public void Grow() => _canvas?.Resize(6, 3);

    [PluginAction("Fail")]
    public void Fail() => throw new InvalidOperationException("boom °");

    /// <summary>Data that is neither a sensor, a text nor a table: its DTO type is empty.</summary>
    private sealed class Marker : IPluginData
    {
        public string Id => "marker";
        public string Name => "Marker";
        public override string ToString() => Name;
    }
}
