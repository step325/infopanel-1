using System.Data;
using System.Globalization;
using InfoPanel.Monitors.PluginProxies;

// Prints ProxyPluginTable.ToString() for the tables of crates/ip-sensors/tests/table.rs.
CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;

ProxyPluginText Text(string value) => new("id", "name") { Value = value };
ProxyPluginSensor Sensor(float value, string unit) => new("id", "name", unit) { Value = value };

void Dump(string label, string[] columns, params object[][] rows)
{
    var data = new DataTable();
    foreach (var column in columns) data.Columns.Add(column, typeof(object));
    foreach (var cells in rows)
    {
        var row = data.NewRow();
        for (var i = 0; i < cells.Length; i++) row[i] = cells[i];
        data.Rows.Add(row);
    }
    var table = new ProxyPluginTable("id", "name", "0:10") { Value = data };
    Console.WriteLine($"{label}\t[{table}]");
}

Dump("no-rows", ["a", "b"]);
Dump("first-row", ["Process", "CPU", "Load"],
    [Text("game.exe"), Sensor(45.25f, "°C"), Sensor(100f, "%")],
    [Text("other"), Sensor(1f, "°C"), Sensor(2f, "%")]);
Dump("short-row", ["a", "b", "c"], [Text("x")]);
Dump("empty-texts", ["a", "b"], [Text(""), Text("")]);
Dump("no-columns", [], new object[0][] { });
Dump("no-columns-one-row", [], new object[][] { new object[0] });
