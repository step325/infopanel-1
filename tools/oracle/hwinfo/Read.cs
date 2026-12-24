using System.Globalization;
using System.IO.MemoryMappedFiles;

/// <summary>Runs the copied C# reader over a block and prints what it stored.</summary>
internal static partial class HwHashCopy
{
    private static readonly StubLog Logger = new();
    private static Stats SelfData;

    private struct Stats { public uint TotalCategories; public uint TotalEntries; }

    private sealed class StubLog { public void Debug(string _, params object[] __) { } }

    private static void MiniBenchmark(int mode) { }

    private static string F(double value) => value.ToString("R", CultureInfo.InvariantCulture);

    private static ShmConnection Open(byte[] block, int remote)
    {
        var map = MemoryMappedFile.CreateNew(null, block.Length);
        using (var writer = map.CreateViewAccessor()) writer.WriteArray(0, block, 0, block.Length);
        var conn = new ShmConnection { RemoteIndex = remote, MemMap = map };
        conn.MemAcc = map.CreateViewAccessor(0, System.Runtime.InteropServices.Marshal.SizeOf<HWINFO_MEM>());
        return conn;
    }

    private static readonly List<ShmConnection> _connections = new();

    // Remote n (1, 2, ...) has firstGroups[n - 1] as the name of its group 0; remote -1 is the local PC.
    public static IEnumerable<string> ConnectionNames(string?[] firstGroups)
    {
        _connections.Clear();
        _connections.Add(new ShmConnection { RemoteIndex = -1 });
        for (var i = 0; i < firstGroups.Length; i++)
        {
            var conn = new ShmConnection { RemoteIndex = i + 1 };
            if (firstGroups[i] is { } name) conn.HeaderDict.Add(0, new HWHASH_HEADER { NameDefault = name });
            _connections.Add(conn);
        }

        foreach (var (remote, display) in GetAvailableConnections())
        {
            var group = remote < 1 ? null : firstGroups[remote - 1];
            yield return string.Join('\t', "connection", remote, group is null ? "-" : "+", group ?? "", display);
        }
    }

    public static IEnumerable<string> Dump(byte[] block, int remote)
    {
        var conn = Open(block, remote);
        if (!CheckMem(conn)) throw new InvalidOperationException("sample block reported as dead");
        BuildHeaders(conn);
        ReadSensors(conn);

        foreach (var (index, g) in conn.HeaderDict.OrderBy(p => p.Key))
            yield return string.Join('\t', "group", index, g.ID, g.Instance, g.NameDefault, g.NameCustom);

        foreach (var r in GetOrderedList(remote))
            yield return string.Join('\t', "reading", r.RemoteIndex, r.ParentID, r.ParentInstance, r.SensorID,
                r.ReadingType, r.NameDefault, r.NameCustom, r.Unit,
                F(r.ValueNow), F(r.ValueMin), F(r.ValueMax), F(r.ValueAvg));
    }

    public static string Alive(uint signature)
    {
        var block = Build(System.Text.Encoding.UTF8, signature);
        return string.Join('\t', "alive", Convert.ToHexString(block, 0, 4), CheckMem(Open(block, -1)));
    }

    // Same test and lookup as InfoPanel/Models/SharedModel.cs:1135-1141.
    public static string Relink(int remote, uint id, uint instance, uint entryId, string sensorName)
    {
        var result = (id, instance, entryId);
        if (!SENSORHASH.TryGetValue((remote, id, instance, entryId), out _))
        {
            var hash = GetOrderedList(remote).Find(h => h.NameDefault == sensorName);
            if (hash.NameDefault != null)
                result = (hash.ParentID, hash.ParentInstance, hash.SensorID);
        }

        return string.Join('\t', "relink", remote, id, instance, entryId, sensorName,
            result.id, result.instance, result.entryId);
    }
}
