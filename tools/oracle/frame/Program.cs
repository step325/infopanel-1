using System;
using System.IO;

namespace OracleFrame;

/// <summary>
/// Writes the expected values used by the tests of crates/ip-frame. From this
/// folder: dotnet build -c Release, then dotnet bin/Release/net8.0/oracle-frame.dll
/// </summary>
public static class Program
{
    public static void Main(string[] args)
    {
        var dir = args.Length > 0 ? args[0] : "../../../crates/ip-frame/tests/data";
        Directory.CreateDirectory(dir);
        PixelVectors.Write(Path.Combine(dir, "pixels.txt"));
        SerialVectors.Write(Path.Combine(dir, "serial.txt"));
        Tables.Write(dir);
        RotationVectors.Write(Path.Combine(dir, "rotation.txt"));
        SectorVectors.Write(Path.Combine(dir, "sectors.txt"));
        JpegVectors.Write(Path.Combine(dir, "jpeg.txt"));
        OverlayVectors.Write(dir);
    }
}
