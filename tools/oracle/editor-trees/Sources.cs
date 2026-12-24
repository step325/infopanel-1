// The made up sensors: names that meet every rule of the icons, readings of no type,
// hardware with parts, plugins with two containers.
using System.Collections.Generic;
using InfoPanel;
using InfoPanel.Monitors;
using LibreHardwareMonitor.Hardware;

internal static class Sources
{
    private static readonly string[] Groups =
    {
        "CPU [#0]: AMD Ryzen 7", "GPU [#0]: NVIDIA GeForce RTX", "Radeon RX 7800", "AMD Integrated GPU",
        "Intel Arc A770", "Intel UHD GPU", "Drive: Samsung SSD 990", "S.M.A.R.T.: WD NVMe", "Seagate HDD",
        "Motherboard: ASUS", "MSI Mainboard", "Memory Timings", "DIMM RAM", "Network: Realtek",
        "Intel NIC", "ethernet 2", "Wi-Fi 6E", "Front Fan Hub", "Cooler Master", "Arctic AIO",
        "Battery: ACPI", "Corsair PSU", "Power Supply Unit", "System: Desktop", "[PC-2] Nuvoton NCT",
        "[] empty prefix", "[no bracket", "Program Files",
    };

    private static readonly string[] Kinds =
    {
        "Temperature", "Voltage", "Fan", "Current", "Power", "Frequency", "Usage", "Other", "None", "Unknown",
    };

    // hwinfo remote groupId instance position entry kind group name
    public static void HwInfo(int remote, List<string> rows)
    {
        HWHash.Sensors = new List<HWHash.HWINFO_HASH>();
        for (uint position = 0; position < Groups.Length; position++)
        {
            var (id, instance) = (0xf0000100u + position * 3, position % 2);
            var group = (remote >= 0 && position % 2 == 0 ? "[DESKTOP-9] " : "") + Groups[position];
            for (uint n = 0; n < 4; n++)
            {
                var kind = Kinds[(position * 3 + n / 2 * 7 + n % 2 * 0) % Kinds.Length];
                var (entry, name) = (0x1000000u + position * 16 + n, $"reading {position}.{n}");
                HWHash.Sensors.Add(new HWHash.HWINFO_HASH
                {
                    ReadingType = kind,
                    SensorID = entry,
                    UniqueID = HWHash.Concat(entry, position),
                    NameDefault = name,
                    ParentNameDefault = group,
                    ParentID = id,
                    ParentInstance = instance,
                    ParentUniqueID = HWHash.Concat(id, instance),
                });
                rows.Add($"hwinfo\t{remote}\t{id}\t{instance}\t{position}\t{entry}\t{kind}\t{group}\t{name}");
            }
        }
    }

    private sealed class Hardware : IHardware
    {
        public string Identifier { get; init; }
        public string Name { get; init; }
        public HardwareType HardwareType { get; init; }
        public IHardware Parent { get; init; }
    }

    private sealed class Sensor : ISensor
    {
        public string Identifier { get; init; }
        public string Name { get; init; }
        public SensorType SensorType { get; init; }
        public IHardware Hardware { get; init; }
    }

    // hardware index id type parent name, then libre id hardware type name
    public static void Libre(List<string> rows)
    {
        var hardware = new List<Hardware>();
        var parents = new List<int>();
        void Add(HardwareType type, string name, int parent)
        {
            var id = $"/{type.ToString().ToLower()}/{hardware.Count}";
            rows.Add($"hardware\t{hardware.Count}\t{id}\t{type}\t{parent}\t{name}");
            hardware.Add(new Hardware
            {
                Identifier = id,
                Name = name,
                HardwareType = type,
                Parent = parent < 0 ? null : hardware[parent],
            });
            parents.Add(parent);
        }

        foreach (var type in System.Enum.GetValues<HardwareType>()) Add(type, $"{type} device", -1);
        Add(HardwareType.SuperIO, "Nuvoton", 0);
        Add(HardwareType.EmbeddedController, "EC", 0);

        LibreMonitor.Sensors = new List<ISensor>();
        var types = System.Enum.GetValues<SensorType>();
        for (var i = 0; i < 64; i++)
        {
            var at = i % hardware.Count;
            var type = types[(i * 7) % types.Length];
            var sensor = new Sensor
            {
                Identifier = $"{hardware[at].Identifier}/{type.ToString().ToLower()}/{i}",
                Name = $"{type} #{i}",
                SensorType = type,
                Hardware = hardware[at],
            };
            LibreMonitor.Sensors.Add(sensor);
            rows.Add($"libre\t{sensor.Identifier}\t{at}\t{type}\t{sensor.Name}");
        }
    }

    // plugin pluginId pluginName containerId containerName id name
    public static void Plugins(List<string> rows)
    {
        PluginMonitor.Sensors = new List<PluginMonitor.PluginReading>();
        for (var i = 0; i < 18; i++)
        {
            var (plugin, container) = (i % 3, i / 3 % 2);
            var reading = new PluginMonitor.PluginReading
            {
                PluginId = $"plugin-{plugin}",
                PluginName = $"Plugin {plugin}",
                ContainerId = $"box-{container}",
                ContainerName = $"Box {container} of {plugin}",
                Id = $"/plugin-{plugin}/box-{container}/{i}",
                Name = $"Value {i}",
            };
            PluginMonitor.Sensors.Add(reading);
            rows.Add($"plugin\t{reading.PluginId}\t{reading.PluginName}\t{reading.ContainerId}\t{reading.ContainerName}\t{reading.Id}\t{reading.Name}");
        }
    }
}
