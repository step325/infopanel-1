using System;
using System.Data;
using System.Globalization;
using InfoPanel;
using InfoPanel.Monitors;
using InfoPanel.Monitors.PluginProxies;

namespace Oracle;

/// A reading as it enters the original monitors. `Source` is hwinfo, libre or plugin;
/// `Kind` is num, text, cells (a table with one row) or none.
internal record struct Input(string Source, string Kind, string Unit, double Min, double Max, double Avg, double Now, string Text)
{
    public static Input None => new("hwinfo", "none", "", 0, 0, 0, 0, "");

    /// Puts the reading where `SensorReader` looks; numbers of Libre and plugins are
    /// floats there, so they are narrowed here and reported narrowed.
    public void Publish()
    {
        HWHash.SENSORHASH.Clear();
        LibreMonitor.SENSORHASH.Clear();
        PluginMonitor.SENSORHASH.Clear();
        if (Source != "hwinfo") { Min = (float)Min; Max = (float)Max; Avg = (float)Avg; Now = (float)Now; }
        if (Source == "libre") Avg = 0;
        if (Kind == "none") return;
        if (Source == "hwinfo")
            HWHash.SENSORHASH[(-1, 1, 2, 3)] = new() { ValueMin = Min, ValueMax = Max, ValueAvg = Avg, ValueNow = Now, Unit = Unit };
        else if (Source == "libre")
            LibreMonitor.SENSORHASH["s"] = new LibreHardwareMonitor.Hardware.Sensor((float)Min, (float)Max, (float)Now, Unit);
        else
            PluginMonitor.SENSORHASH["s"] = new() { Data = Plugin() };
    }

    private object Plugin()
    {
        if (Kind == "text") return new ProxyPluginText("s", "n") { Value = Text };
        if (Kind == "num")
            return new ProxyPluginSensor("s", "n", Unit) { Value = (float)Now, ValueMin = (float)Min, ValueMax = (float)Max, ValueAvg = (float)Avg };
        var table = new DataTable();
        var row = new System.Collections.Generic.List<object>();
        foreach (var cell in Text.Split('|', StringSplitOptions.RemoveEmptyEntries))
        {
            table.Columns.Add($"c{table.Columns.Count}", typeof(InfoPanel.Plugins.IPluginData));
            row.Add(Cell(cell));
        }
        if (row.Count > 0) table.Rows.Add(row.ToArray());
        return new ProxyPluginTable("s", "n", "0:10") { Value = table };
    }

    /// `t:text` or `n:number:unit`.
    public static InfoPanel.Plugins.IPluginData Cell(string cell)
    {
        var parts = cell.Split(':');
        return parts[0] == "t"
            ? new ProxyPluginText("s", "n") { Value = parts[1] }
            : new ProxyPluginSensor("s", "n", parts[2]) { Value = float.Parse(parts[1], CultureInfo.InvariantCulture) };
    }
}
