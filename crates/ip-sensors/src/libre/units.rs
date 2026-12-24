//! The unit of each quantity, as `GetUnit` of `LibreMonitor.cs`.

/// The unit of a `SensorType` given by name; empty for the quantities C# has none for,
/// `SmallData` among them.
pub fn unit_for(kind: &str) -> &'static str {
    match kind {
        "Voltage" => "V",
        "Current" => "A",
        "Clock" => "MHz",
        "Temperature" => "°C",
        "Load" | "Control" | "Level" | "Humidity" => "%",
        "Fan" => "RPM",
        "Flow" => "L/h",
        // Written after the number as in C#: a multiplier of 42 reads "421".
        "Factor" => "1",
        "Power" => "W",
        "Data" => "GB",
        "Frequency" => "Hz",
        "Energy" => "mWh",
        "Noise" => "dBA",
        "Conductivity" => "µS/cm",
        // The library's number is not converted; the label is the one of the C#.
        "Throughput" => "KB/s",
        _ => "",
    }
}
