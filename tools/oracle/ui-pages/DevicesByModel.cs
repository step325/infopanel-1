// Each IsMatching below is copied verbatim from InfoPanel/Models/*PanelDevice.cs: the
// families whose devices are told apart by model. Stubs are in Devices.cs.
using ThermalrightPanelModel = Oracle.Model;
using ThermaltakePanelModel = Oracle.Model;
using JlPanelModel = Oracle.Model;
using JonsboPanelModel = Oracle.Model;
using VmaxPanelModel = Oracle.Model;
// The saved model stays at its default (Model.A) on purpose: Program.cs asks for A and B.
#pragma warning disable CS0649
namespace Oracle;

class Thermalright
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public Model Model;
    public string DevicePort => DeviceLocation.Split('.').FirstOrDefault() ?? string.Empty;

        public bool IsMatching(string deviceId, string deviceLocation, ThermalrightPanelModel model)
        {
            string matchRule = "None";
            bool matched = false;

            // priority 1: match by deviceId and location and model
            if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation) && Model.Equals(model))
            {
                matchRule = "DeviceId+Location+Model";
                matched = true;
            }
            // priority 2: match by deviceId and port (location without hub) and model
            else
            {
                string port = deviceLocation.Split('.').FirstOrDefault() ?? string.Empty;
                if (DeviceId.Equals(deviceId) && DevicePort.Equals(port) && Model.Equals(model))
                {
                    matchRule = "DeviceId+Port+Model";
                    matched = true;
                }
                // priority 3: match by deviceId and port
                else if (DeviceId.Equals(deviceId) && DevicePort.Equals(port))
                {
                    matchRule = "DeviceId+Port";
                    matched = true;
                }
                // priority 4: match by deviceId and location
                else if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation))
                {
                    matchRule = "DeviceId+Location";
                    matched = true;
                }
                // fallback: match by deviceId and model (but NOT for HID devices with shared VID/PID)
                else if (DeviceId.Equals(deviceId) && !deviceId.StartsWith("HID\\", StringComparison.OrdinalIgnoreCase))
                {
                    matchRule = "DeviceId";
                    matched = true;
                }
            }

            Logger.Debug("ThermalrightPanel {Model} match result: {Matched}, Rule: {MatchRule}, DeviceId: {DeviceId}, Location: {Location}",
                model, matched, matchRule, DeviceId, deviceLocation);

            return matched;
        }
}

class Thermaltake
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public Model Model;
    public string DevicePort => DeviceLocation.Split('.').FirstOrDefault() ?? string.Empty;

        public bool IsMatching(string deviceId, string deviceLocation, ThermaltakePanelModel model)
        {
            bool matched = false;

            if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation) && Model.Equals(model))
                matched = true;
            else
            {
                string port = deviceLocation.Split('.').FirstOrDefault() ?? string.Empty;
                if (DeviceId.Equals(deviceId) && DevicePort.Equals(port) && Model.Equals(model))
                    matched = true;
                else if (DeviceId.Equals(deviceId) && DevicePort.Equals(port))
                    matched = true;
                else if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation))
                    matched = true;
            }

            return matched;
        }
}

class Jl
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public Model Model;

        public bool IsMatching(string deviceId, string deviceLocation, JlPanelModel model)
        {
            if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation) && Model.Equals(model))
                return true;
            // Fallback: match by PNP device id alone (COM ports can change)
            if (DeviceId.Equals(deviceId) && Model.Equals(model))
                return true;
            return false;
        }
}

class Jonsbo
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public Model Model;

        public bool IsMatching(string deviceId, string deviceLocation, JonsboPanelModel model)
        {
            if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation) && Model.Equals(model))
                return true;
            // Fallback: match by PNP device id alone (COM ports can change)
            if (DeviceId.Equals(deviceId) && Model.Equals(model))
                return true;
            return false;
        }
}

class Vmax
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public Model Model;

        public bool IsMatching(string deviceId, string deviceLocation, VmaxPanelModel model)
        {
            return DeviceId.Equals(deviceId, StringComparison.OrdinalIgnoreCase)
                && (DeviceLocation.Equals(deviceLocation, StringComparison.OrdinalIgnoreCase) || string.IsNullOrEmpty(DeviceLocation))
                && Model.Equals(model);
        }
}
