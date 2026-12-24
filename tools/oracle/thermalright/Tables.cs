// The model table and every lookup the Rust repeats, straight from the database.
using System;
using System.Collections.Generic;
using System.Linq;
using InfoPanel.ThermalrightPanel;
using Db = InfoPanel.ThermalrightPanel.ThermalrightPanelModelDatabase;

namespace OracleThermalright;

public static class Tables
{
    public static IEnumerable<string> Models() => Db.Models.Values.Select(m => string.Join('|',
        m.Model, m.Name, m.DeviceIdentifier, m.RenderWidth, m.RenderHeight,
        m.VendorId.ToString("x4"), m.ProductId.ToString("x4"),
        m.TransportType, m.ProtocolType, m.PixelFormat,
        m.PmByte?.ToString() ?? "-", m.SubByte?.ToString() ?? "-"));

    private static string Named(ThermalrightPanelModelInfo? model) => model?.Model.ToString() ?? "-";

    // "key first last model", for the runs of equal answers over the second byte.
    private static IEnumerable<string> Runs(string key, Func<byte, ThermalrightPanelModelInfo?> ask)
    {
        var first = 0;
        for (var sub = 1; sub <= 256; sub++)
        {
            var model = Named(ask((byte)first));
            if (sub < 256 && Named(ask((byte)sub)) == model) continue;
            if (model != "-") yield return $"{key} {first} {sub - 1} {model}";
            first = sub;
        }
    }

    public static IEnumerable<string> Lookups()
    {
        var lines = new List<string>();
        for (var pm = 0; pm < 256; pm++)
        {
            var p = (byte)pm;
            lines.AddRange(Runs($"chizhu {pm}", sub => Db.GetModelByChiZhuPM(p, sub)));
            lines.AddRange(Runs($"hid {pm}", sub => Db.GetModelByPM(p, sub)));
            // The resolution-only fallback of the task, reached when this is empty.
            if (Db.GetResolutionFromPM(p) != null && Db.GetModelByPM(p, null) == null)
                lines.Add($"resolution-only {pm}");
        }
        var identifiers = Db.Models.Values.Select(m => m.DeviceIdentifier)
            .Where(id => id != "").Distinct().Append("sscrm-v1").Append("SSCRM-V9");
        foreach (var id in identifiers)
        {
            lines.Add($"identifier {id} {Named(Db.GetModelByIdentifier(id))}");
            lines.AddRange(Runs($"identifier-sub {id}", sub => Db.GetModelByIdentifierAndSub(id, sub)));
        }
        return lines;
    }
}
