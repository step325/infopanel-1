// Copied from LibreHardwareMonitor (MPL 2.0, Copyright (C) LibreHardwareMonitor and
// Contributors) at tag v0.9.6, LibreHardwareMonitor/Utilities/HttpServer.cs: the start of
// SendJsonAsync (lines 519-535) and GenerateJsonForNode, unchanged. It declares no
// Version. The SensorNode formats of this tag are the ones of CopiedSensorNode.cs for every
// sensor of the made up computer.
#nullable disable
using System.Text;

namespace LibreWebOracle;

internal static partial class Copied
{
    public static class V096
    {
        public static byte[] DataJson(Node _root)
        {
            Dictionary<string, object> json = new();

            int nodeIndex = 0;

            json["id"] = nodeIndex++;
            json["Text"] = "Sensor";
            json["Min"] = "Min";
            json["Value"] = "Value";
            json["Max"] = "Max";
            json["ImageURL"] = string.Empty;

            json["Children"] = new List<object> { GenerateJsonForNode(_root, ref nodeIndex) };

            byte[] buffer = Encoding.UTF8.GetBytes(System.Text.Json.JsonSerializer.Serialize(json));
            return buffer;
        }

        private static Dictionary<string, object> GenerateJsonForNode(Node n, ref int nodeIndex)
        {
            Dictionary<string, object> jsonNode = new()
            {
                ["id"] = nodeIndex++,
                ["Text"] = n.Text,
                ["Min"] = string.Empty,
                ["Value"] = string.Empty,
                ["Max"] = string.Empty
            };

            switch (n)
            {
                case SensorNode sensorNode:
                    jsonNode["SensorId"] = sensorNode.Sensor.Identifier.ToString();
                    jsonNode["Type"] = sensorNode.Sensor.SensorType.ToString();

                    // Formatted values, e.g. Throughput will be measured in KB/s or MB/s depending on the value
                    jsonNode["Min"] = sensorNode.Min;
                    jsonNode["Value"] = sensorNode.Value;
                    jsonNode["Max"] = sensorNode.Max;

                    // Unformatted values for external systems to have consistent readings, e.g. Throughput will always be measured in B/s
                    jsonNode["RawMin"] = string.Format(sensorNode.Format, sensorNode.Sensor.Min);
                    jsonNode["RawValue"] = string.Format(sensorNode.Format, sensorNode.Sensor.Value);
                    jsonNode["RawMax"] = string.Format(sensorNode.Format, sensorNode.Sensor.Max);

                    jsonNode["ImageURL"] = "images/transparent.png";
                    break;
                case HardwareNode hardwareNode:
                    jsonNode["HardwareId"] = hardwareNode.Hardware.Identifier.ToString();
                    jsonNode["ImageURL"] = "images_icon/" + GetHardwareImageFile(hardwareNode);
                    break;
                case TypeNode typeNode:
                    jsonNode["ImageURL"] = "images_icon/" + GetTypeImageFile(typeNode);
                    break;
                default:
                    jsonNode["ImageURL"] = "images_icon/computer.png";
                    break;
            }

            List<object> children = new();
            foreach (Node child in n.Nodes)
            {
                children.Add(GenerateJsonForNode(child, ref nodeIndex));
            }

            jsonNode["Children"] = children;

            return jsonNode;
        }
    }
}
