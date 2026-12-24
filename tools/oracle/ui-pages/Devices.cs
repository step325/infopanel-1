// Each IsMatching below is copied verbatim from InfoPanel/Models/*PanelDevice.cs.
// Stubs replace the loggers, the enums and the observable properties.
namespace Oracle;

enum Model { A, B }
enum BeadaPanelModel { Model5, Model6 }
class BeadaModelInfo { public string Name = ""; }
class BeadaPanelInfo { public string SerialNumber = ""; public BeadaPanelModel Model; public BeadaModelInfo ModelInfo = new(); }
class Log { public void Debug(string format, params object?[] values) { } }

class Beada
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public string Model = string.Empty;
    public string DevicePort => DeviceLocation.Split('.').FirstOrDefault() ?? string.Empty;

        public bool IsMatching(string deviceId, string deviceLocation, BeadaPanelInfo panelInfo)
        {
            string matchRule = "None";
            bool matched = false;
            
            // priority 1: match by serial
            if (!string.IsNullOrEmpty(panelInfo.SerialNumber) && DeviceId.EndsWith(panelInfo.SerialNumber)){
                matchRule = "SerialNumber";
                matched = true;
            }
            // priority 2: match by deviceId and location and model;
            else if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation) && Model.Equals(panelInfo.Model))
            {
                matchRule = "DeviceId+Location+Model";
                matched = true;
            }
            // priority 3: match by deviceId and port (location without hub) and model
            else
            {
                string port = deviceLocation.Split('.').FirstOrDefault() ?? string.Empty;
                if (DeviceId.Equals(deviceId) && DevicePort.Equals(port) && Model.Equals(panelInfo.Model))
                {
                    matchRule = "DeviceId+Port+Model";
                    matched = true;
                }
                // priority 4: match by deviceId and port
                else if (DeviceId.Equals(deviceId) && DevicePort.Equals(port))
                {
                    matchRule = "DeviceId+Port";
                    matched = true;
                }
                // priority 5: match by deviceId and location
                else if (DeviceId.Equals(deviceId) && DeviceLocation.Equals(deviceLocation))
                {
                    matchRule = "DeviceId+Location";
                    matched = true;
                }
                // fallback: match by deviceId only
                else if (DeviceId.Equals(deviceId))
                {
                    matchRule = "DeviceId";
                    matched = true;
                }
            }
            
            Logger.Debug("BeadaPanel {PanelName} match result: {Matched}, Rule: {MatchRule}, DeviceId: {DeviceId}, Location: {Location}", 
                panelInfo.ModelInfo.Name, matched, matchRule, DeviceId, deviceLocation);
            
            return matched;
        }
}

class Turing
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public string Model = string.Empty;

        public bool IsMatching(string deviceId)
        {
            // Simple matching by device ID
            bool matched = !string.IsNullOrEmpty(deviceId) && DeviceId.Equals(deviceId, StringComparison.OrdinalIgnoreCase);
            
            Logger.Debug("TuringPanel device match result: {Matched}, DeviceId: {DeviceId}", 
                matched, DeviceId);
            
            return matched;
        }
}

class LianLi
{
    static readonly Log Logger = new();
    public string DeviceId = ""; public string DeviceLocation = "";
    public string Model = string.Empty;

        public bool IsMatching(string deviceId)
        {
            var matched = !string.IsNullOrEmpty(deviceId) &&
                DeviceId.Equals(deviceId, StringComparison.OrdinalIgnoreCase);

            Logger.Debug("Lian Li panel device match result: {Matched}, DeviceId: {DeviceId}",
                matched, DeviceId);

            return matched;
        }
}
