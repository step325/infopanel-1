// A made up computer. Its name is a sentinel: the Rust side must never keep it.
using LibreHardwareMonitor.Hardware;

namespace LibreWebOracle;

internal static class Tree
{
    public static Node Build(UnitManager units)
    {
        var root = new Node("ORACLE-PC");
        var board = Hardware(root, HardwareType.Motherboard, "Demo Board", "motherboard");
        var chip = Hardware(board, HardwareType.SuperIO, "ITE IT8688E", "lpc", "it8688e", "0");
        Sensors(chip, units, SensorType.Fan, (0, "Fan #1", 1150f), (1, "Fan #2", null));
        var ec = Hardware(board, HardwareType.EmbeddedController, "Embedded Controller", "lpc", "ec");
        Sensors(ec, units, SensorType.Temperature, (0, "T Sensor", -12.5f));
        var cpu = Hardware(root, HardwareType.Cpu, "Demo CPU", "amdcpu", "0");
        Sensors(cpu, units, SensorType.Load, (0, "CPU Total", float.NaN));
        Sensors(cpu, units, SensorType.Temperature, (2, "Core (Tctl/Tdie)", 61.625f));
        Sensors(cpu, units, SensorType.Factor, (0, "Bus multiplier", 42f));
        var gpu = Hardware(root, HardwareType.GpuNvidia, "Demo GPU", "gpu-nvidia", "0");
        Sensors(gpu, units, SensorType.SmallData, (1, "GPU Memory Used", 2048.5f));
        Sensors(gpu, units, SensorType.Power, (0, "GPU Package", float.PositiveInfinity));
        var nic = Hardware(root, HardwareType.Network, "Ethernet", "nic", "{8A1F-guid}");
        Sensors(nic, units, SensorType.Throughput, (7, "Upload Speed", 3145728f));
        var disk = Hardware(root, HardwareType.Storage, "Demo SSD", "nvme", "0");
        Sensors(disk, units, SensorType.TimeSpan, (0, "Uptime", 3600f));
        return root;
    }

    // The memory, data and traffic counters, whose unit changed with 677a3a56: the same
    // computer as the build of the profiles (GB and MB) or a later one (bytes) sees it.
    public static Node Counters(UnitManager units)
    {
        var root = new Node("ORACLE-PC");
        float mega = units.ByteData ? 1 << 20 : 1;
        float giga = units.ByteData ? 1 << 30 : 1;
        var small = units.ByteData ? SensorType.Data : SensorType.SmallData;
        var ram = Hardware(root, HardwareType.Memory, "Demo RAM", "ram");
        Sensors(ram, units, SensorType.Data, giga,
            (0, "Memory Used", 12.5f * giga), (1, "Memory Available", 19.25f * giga));
        var gpu = Hardware(root, HardwareType.GpuNvidia, "Demo GPU", "gpu-nvidia", "0");
        Sensors(gpu, units, small, mega,
            (1, "GPU Memory Used", 2048.5f * mega), (3, "D3D Dedicated Memory Used", 0.5f * mega));
        var nic = Hardware(root, HardwareType.Network, "Ethernet", "nic", "{8A1F-guid}");
        Sensors(nic, units, SensorType.Data, giga, (2, "Data Uploaded", 0.00048828125f * giga));
        var disk = Hardware(root, HardwareType.Storage, "Demo SSD", "nvme", "0");
        Sensors(disk, units, SensorType.Data, giga, (22, "Data Written", 20000.25f * giga));
        return root;
    }

    private static HardwareNode Hardware(Node owner, HardwareType type, string name, params string[] id)
    {
        var node = new HardwareNode(new FakeHardware(type, new Identifier(id), name));
        owner.Nodes.Add(node);
        return node;
    }

    private static void Sensors(HardwareNode owner, UnitManager units, SensorType type,
        params (int Index, string Name, float? Value)[] sensors) => Sensors(owner, units, type, 1, sensors);

    // `step` is how far the minimum and the maximum are from the value.
    private static void Sensors(HardwareNode owner, UnitManager units, SensorType type, float step,
        params (int Index, string Name, float? Value)[] sensors)
    {
        var group = new TypeNode(type);
        owner.Nodes.Add(group);
        foreach (var (index, name, value) in sensors)
            group.Nodes.Add(new SensorNode(new ISensor(owner.Hardware, type, index, name, value, step), units));
    }
}
