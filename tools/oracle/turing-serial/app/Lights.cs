// The brightness message of each revision for every level of the settings.
using System;
using System.Collections.Generic;
using System.IO.Ports;
using System.Linq;
using System.Text;
using TuringSmartScreenLib;

namespace OracleTuringSerial;

public static class Lights
{
    public static List<string> Lines()
    {
        var lines = new List<string>();
        foreach (var (name, type, hello) in new[]
        {
            ("a", ScreenType.RevisionA, ""), ("c", ScreenType.RevisionC, "chs_5inch\0"),
            ("e", ScreenType.RevisionE, "chs_88inch\0"),
        })
        {
            Wire.Reset();
            var panel = new Panel(Encoding.ASCII.GetBytes(hello));
            Wire.Answer = panel.Answer;
            using var screen = ScreenFactory.Create(type, "COM3");
            // The levels the settings page offers.
            foreach (var level in Enumerable.Range(0, 101))
            {
                Wire.Journal.Clear();
                screen.SetBrightness((byte)level);
                var block = Wire.Journal.Single(e => e.Kind == 'W').Data;
                var used = block.Length == 250 ? 11 : block.Length;
                if (block.Skip(used).Any(b => b != 0)) throw new InvalidOperationException("padding");
                lines.Add($"{name} {level} {block.Length} {Convert.ToHexString(block[..used]).ToLowerInvariant()}");
            }
            foreach (var (on, label) in new[] { (true, "on"), (false, "off") })
            {
                Wire.Journal.Clear();
                if (on) screen.ScreenOn(); else screen.ScreenOff();
                var block = Wire.Journal.Single(e => e.Kind == 'W').Data;
                var used = block.Length == 250 ? 11 : block.Length;
                lines.Add($"{name} {label} {block.Length} {Convert.ToHexString(block[..used]).ToLowerInvariant()}");
            }
        }
        return lines;
    }
}
