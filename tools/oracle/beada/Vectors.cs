// Messages, tables and formulas, from the original types.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using InfoPanel.BeadaPanel;
using InfoPanel.BeadaPanel.PanelLink;
using InfoPanel.BeadaPanel.StatusLink;
using InfoPanel.Models;
using InfoPanel.Utils;

namespace OracleBeada;

public static class Vectors
{
    public static string Hex(byte[] data) => data.Length == 0 ? "-" : Convert.ToHexString(data).ToLowerInvariant();

    public static IEnumerable<string> Messages()
    {
        foreach (var type in Enum.GetValues<StatusLinkMessageType>())
        {
            yield return $"status {(byte)type} - {Hex(new StatusLinkMessage { Type = type }.ToBuffer())}";
        }
        foreach (byte level in new byte[] { 0, 25, 62, 100, 255 })
        {
            var message = new StatusLinkMessage { Type = StatusLinkMessageType.SetBacklight, Payload = [level] };
            yield return $"status 3 {level:x2} {Hex(message.ToBuffer())}";
        }
        var texts = new[]
        {
            "",
            Format(480, 1280, 480, 1280, true),
            Format(800, 480, 800, 480, false),
            new string('x', 256),
        };
        foreach (var type in Enum.GetValues<PanelLinkMessageType>())
        {
            foreach (var text in texts)
            {
                var bytes = Encoding.ASCII.GetBytes(text);
                var message = new PanelLinkMessage { Type = type, FormatString = bytes };
                yield return $"panel {(byte)type} {Hex(bytes)} {Hex(message.ToBuffer())}";
            }
        }
    }

    private static string Format(int width, int height, int resX, int resY, bool writeThrough)
    {
        var info = new BeadaPanelInfo
        {
            ResolutionX = resX,
            ResolutionY = resY,
            ModelInfo = new BeadaPanelModelInfo { Width = width, Height = height },
        };
        return Encoding.ASCII.GetString(PanelLinkMessage.BuildFormatString(info, writeThrough));
    }

    // Model sizes and reported sizes differ, to show which one each mode takes.
    public static IEnumerable<string> Formats()
    {
        yield return $"1 {Format(480, 1280, 100, 200, true)}";
        yield return $"0 {Format(480, 1280, 100, 200, false)}";
    }

    public static IEnumerable<string> Models() => Enumerable.Range(0, 256)
        .Select(code => (byte)code)
        .Where(code => BeadaPanelModelDatabase.Models.ContainsKey((BeadaPanelModel)code))
        .Select(code =>
        {
            var model = (BeadaPanelModel)code;
            var info = BeadaPanelModelDatabase.Models[model];
            return $"{code} {model} {info.Name} {info.Width} {info.Height} {info.WidthMM} {info.HeightMM}";
        });

    // BeadaPanelDeviceTask.cs:180 and :248
    public static IEnumerable<string> Brightness() => Enumerable.Range(0, 101)
        .Select(brightness => $"{brightness} {(byte)((brightness / 100.0 * 75) + 25)}");

    // BeadaPanelDeviceTask.cs:217-218
    public static IEnumerable<string> Pacing()
    {
        foreach (var rate in new[] { 1, 7, 15, 30, 60 })
        {
            foreach (long frameTime in new long[] { 0, 10, 33, 70, 74, 75, 111, 999, 2000 })
            {
                var targetFrameTime = 1000 / rate;
                var desiredFrameTime = Math.Max((int)(frameTime * 0.9), targetFrameTime);
                yield return $"{rate} {frameTime} {desiredFrameTime}";
            }
        }
    }

    // FrameTime after each send of the given duration.
    public static IEnumerable<string> FrameTimes()
    {
        var counter = new FpsCounter(60);
        for (var i = 0; i < 70; i++)
        {
            long sample = i < 3 ? 10 + i : (i * 7) % 41;
            counter.Update(sample);
            yield return $"{sample} {counter.FrameTime}";
        }
    }

    public static IEnumerable<string> Matching()
    {
        var saved = new[] { @"USB\VID_4E58&PID_1001\ABC123", @"USB\VID_4E58&PID_1001\5&1A2B", "" };
        var found = new[] { saved[0], saved[1], @"USB\VID_4E58&PID_1001\OTHER" };
        foreach (var deviceId in saved)
        foreach (var seen in found)
        foreach (var serial in new[] { "", "ABC123", "abc123", "BC123", "ZZZ" })
        {
            var device = new BeadaPanelDevice { DeviceId = deviceId, DeviceLocation = "Port_#0001.Hub_#0002", Model = "Model6" };
            var info = new BeadaPanelInfo { SerialNumber = serial, Model = BeadaPanelModel.Model6, ModelInfo = BeadaPanelModelDatabase.Models[BeadaPanelModel.Model6] };
            var matched = device.IsMatching(seen, "Port_#0001.Hub_#0002", info);
            yield return $"{Text(deviceId)} {Text(seen)} {Text(serial)} {(matched ? 1 : 0)}";
        }
    }

    private static string Text(string value) => Hex(Encoding.ASCII.GetBytes(value));
}
