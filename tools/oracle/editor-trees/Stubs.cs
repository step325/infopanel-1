// Stand-ins for the three sources of sensors, which give the lists of made up sensors.
using System.Collections.Generic;
using InfoPanel.Models;

namespace LibreHardwareMonitor.Hardware
{
    public enum HardwareType
    {
        Motherboard, SuperIO, Cpu, Memory, GpuNvidia, GpuAmd, GpuIntel, Storage, Network,
        Cooler, EmbeddedController, Psu, Battery,
    }

    public enum SensorType
    {
        Voltage, Current, Power, Clock, Temperature, Load, Frequency, Fan, Flow, Control,
        Level, Factor, Data, SmallData, Throughput, TimeSpan, Energy, Noise, Conductivity, Humidity,
    }

    public interface IHardware
    {
        string Identifier { get; }
        string Name { get; }
        HardwareType HardwareType { get; }
        IHardware Parent { get; }
    }

    public interface ISensor
    {
        string Identifier { get; }
        string Name { get; }
        SensorType SensorType { get; }
        IHardware Hardware { get; }
    }
}

namespace InfoPanel.Extensions
{
    internal static class DoubleExtensions
    {
        public static string ToFormattedString(this double value) => value.ToString();
    }
}

namespace InfoPanel.Models
{
    internal static class SensorReader
    {
        public static SensorReading? ReadHwInfoSensor(int remote, uint id, uint instance, uint entry) => null;
        public static SensorReading? ReadLibreSensor(string id) => null;
        public static SensorReading? ReadPluginSensor(string id) => null;
    }
}

namespace InfoPanel
{
    public static partial class HWHash
    {
        public struct HWINFO_HASH
        {
            public string ReadingType;
            public uint SensorID;
            public ulong UniqueID;
            public string NameDefault;
            public string ParentNameDefault;
            public uint ParentID;
            public uint ParentInstance;
            public ulong ParentUniqueID;
        }

        public static List<HWINFO_HASH> Sensors = new();

        public static List<HWINFO_HASH> GetOrderedList(int remoteIndex) => Sensors;

        public static ulong Concat(uint a, uint b) => FastConcat(a, b);
    }
}

namespace InfoPanel.Monitors
{
    public static class LibreMonitor
    {
        public static List<LibreHardwareMonitor.Hardware.ISensor> Sensors = new();

        public static List<LibreHardwareMonitor.Hardware.ISensor> GetOrderedList() => Sensors;
    }

    public static class PluginMonitor
    {
        public struct PluginReading
        {
            public string Id;
            public string Name;
            public string ContainerId;
            public string ContainerName;
            public string PluginId;
            public string PluginName;
        }

        public static List<PluginReading> Sensors = new();

        public static List<PluginReading> GetOrderedList() => Sensors;
    }
}

namespace InfoPanel.Views.Components
{
    public partial class HwInfoSensors
    {
        public readonly ViewModels.Components.HwInfoSensorsVM ViewModel = new();
        private int _lastSensorCount = -1;

        public void Load(int remote)
        {
            ViewModel.SelectedConnection = new ViewModels.Components.HwInfoConnectionItem(remote, "");
            LoadSensorTree();
        }
    }

    public partial class LibreSensors
    {
        public readonly ViewModels.Components.LibreSensorsVM ViewModel = new();
        private int _lastSensorCount = -1;

        public void Load() => LoadSensorTree();
    }

    public partial class PluginSensors
    {
        public readonly ViewModels.Components.PluginSensorsVM ViewModel = new();
        private int _lastSensorCount = -1;

        public void Load() => LoadSensorTree();
    }
}
