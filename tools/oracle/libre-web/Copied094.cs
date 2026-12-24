// Copied from LibreHardwareMonitor (MPL 2.0, Copyright (C) LibreHardwareMonitor and
// Contributors) at tag v0.9.4, LibreHardwareMonitor/Utilities/HttpServer.cs: the start of
// SendJson and GenerateJsonForNode, unchanged. No Version, no Raw* and no HardwareId.
#nullable disable
using System.Text;
using Newtonsoft.Json.Linq;

namespace LibreWebOracle;

internal static partial class Copied
{
    public static class V094
    {
        public static byte[] DataJson(Node _root)
        {
            JObject json = new();

            int nodeIndex = 0;

            json["id"] = nodeIndex++;
            json["Text"] = "Sensor";
            json["Min"] = "Min";
            json["Value"] = "Value";
            json["Max"] = "Max";
            json["ImageURL"] = string.Empty;

            json["Children"] = new JArray { GenerateJsonForNode(_root, ref nodeIndex) };

    #if DEBUG
            string responseContent = json.ToString(Newtonsoft.Json.Formatting.Indented);
    #else
            string responseContent = json.ToString(Newtonsoft.Json.Formatting.None);
    #endif
            byte[] buffer = Encoding.UTF8.GetBytes(responseContent);
            return buffer;
        }

        private static JObject GenerateJsonForNode(Node n, ref int nodeIndex)
        {
            JObject jsonNode = new()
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
                    jsonNode["Min"] = sensorNode.Min;
                    jsonNode["Value"] = sensorNode.Value;
                    jsonNode["Max"] = sensorNode.Max;
                    jsonNode["ImageURL"] = "images/transparent.png";
                    break;
                case HardwareNode hardwareNode:
                    jsonNode["ImageURL"] = "images_icon/" + GetHardwareImageFile(hardwareNode);
                    break;
                case TypeNode typeNode:
                    jsonNode["ImageURL"] = "images_icon/" + GetTypeImageFile(typeNode);
                    break;
                default:
                    jsonNode["ImageURL"] = "images_icon/computer.png";
                    break;
            }

            JArray children = [];
            foreach (Node child in n.Nodes)
            {
                children.Add(GenerateJsonForNode(child, ref nodeIndex));
            }

            jsonNode["Children"] = children;

            return jsonNode;
        }
    }
}
