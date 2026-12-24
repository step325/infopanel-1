// The replies of the panels, laid out as TDT:750-835 (ChiZhu) and TDT:1650-1735
// (Trofeo HID) read them.
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;
using SkiaSharp;
using Model = InfoPanel.ThermalrightPanel.ThermalrightPanelModel;

namespace OracleThermalright;

public static partial class Sessions
{
    private static byte[] ChiZhuReply(string identifier, byte pm, byte sub, int length = 64, bool serial = false)
    {
        var data = new byte[64];
        Encoding.ASCII.GetBytes(identifier).CopyTo(data, 4);
        if (serial)
        {
            data[17] = 0x10;
            for (var i = 0; i < 16; i++) data[21 + i] = (byte)(0xa0 + i);
        }
        (data[20], data[24], data[28]) = (serial ? data[20] : (byte)0x05, pm, sub);
        (data[32], data[36], data[40]) = (serial ? data[32] : (byte)1, serial ? data[36] : (byte)2, 3);
        return data.Take(length).ToArray();
    }

    private static byte[] Booting() => [0, 0, 0, 0, 0xa1, 0xa2, 0xa3, 0xa4, .. new byte[56]];

    // The first drawing of Skia may take longer than a frame period, which would
    // send the picture twice.
    private static void WarmUp()
    {
        using var bitmap = new SKBitmap(8, 8, SKColorType.Rgba8888, SKAlphaType.Opaque);
        using var canvas = new SKCanvas(bitmap);
        using var paint = new SKPaint { ColorFilter = SKColorFilter.CreateColorMatrix(new float[20]) };
        canvas.DrawBitmap(bitmap, 0, 0, paint);
    }

    public static Task<List<string>> ChiZhu()
    {
        WarmUp();
        const Model none = Model.Unknown;
        Case One(string name, Model saved, byte[] reply) => new(name, saved, [reply]);
        return All(
        [
            One("v1-pm1", none, ChiZhuReply("SSCRM-V1", 1, 0)),
            One("v1-pm7-stream", none, ChiZhuReply("SSCRM-V1", 7, 1)),
            One("wonder-v1", none, ChiZhuReply("SSCRM-V3", 6, 1)),
            One("wonder-v2", none, ChiZhuReply("SSCRM-V3", 7, 0x20)),
            One("wonder-v2-serial", none, ChiZhuReply("SSCRM-V3", 7, 0x20, serial: true)),
            One("spi-v2", none, ChiZhuReply("SPISCRM-V2", 0x20, 0x20)),
            One("pm32", none, ChiZhuReply("ABCDEFGH", 0x20, 0)),
            One("unknown", none, ChiZhuReply("XYZ", 200, 0)),
            One("unknown-saved-rgb", Model.ChiZhuVision320x320, ChiZhuReply("XYZ", 200, 0)),
            One("short24-v4", none, ChiZhuReply("SSCRM-V4", 0, 0, 24)),
            One("short24-saved", Model.LC3, ChiZhuReply("SSCRM-V4", 0, 0, 24)),
            One("short28", none, ChiZhuReply("SSCRM-V1", 10, 5, 28)),
            One("short29", none, ChiZhuReply("SSCRM-V1", 10, 5, 29)),
            One("short12", none, ChiZhuReply("SSCRM-V3", 0, 0, 12)),
            One("short5", Model.LC3, ChiZhuReply("SSCRM-V1", 0, 0, 5)),
            new("silent", Model.LC3, []),
            new("boot-once", none, [Booting(), ChiZhuReply("SSCRM-V1", 4, 1)]),
            new("boot-always", Model.LC3, [Booting(), Booting(), Booting(), Booting(), Booting()]),
            One("serial-pm4", none, ChiZhuReply("SSCRM-V1", 4, 2, serial: true)),
            new("zlp-448", none, [ChiZhuReply("SSCRM-V1", 4, 1)]) { Data = 448 },
            new("no-zlp-447", none, [ChiZhuReply("SSCRM-V1", 4, 1)]) { Data = 447 },
            new("no-zlp-449", none, [ChiZhuReply("SSCRM-V1", 4, 1)]) { Data = 449 },
            new("zlp-960", none, [ChiZhuReply("SSCRM-V4", 0, 0)]) { Data = 960 },
            new("draw-be-dimmed", Model.ChiZhuVision320x320, [ChiZhuReply("ABCDEFGH", 0x20, 0)]) { Draw = true, Brightness = 50 },
        ]);
    }

    private static byte[] TrofeoReply(byte pm, byte sub, bool serial = false, int length = 512)
    {
        var data = new byte[512];
        (data[0], data[1], data[2], data[3]) = (0xda, 0xdb, 0xdc, 0xdd);
        (data[4], data[5], data[12]) = (sub, pm, 1);
        Encoding.ASCII.GetBytes("BP21940\a").CopyTo(data, 20);
        if (serial)
        {
            data[15] = 0x10;
            for (var i = 0; i < 16; i++) data[19 + i] = (byte)(0xc0 + i);
        }
        return data.Take(length).ToArray();
    }

    public static Task<List<string>> Trofeo()
    {
        const Model saved = Model.TrofeoVision;
        Case One(string name, byte[] reply, int length = 10) => new(name, saved, [reply]) { Data = length };
        var wrong = TrofeoReply(0x80, 0);
        (wrong[0], wrong[12]) = (0, 7);
        var cases = new List<Case>
        {
            One("jpeg-1000", TrofeoReply(0x80, 0), 1000),
            One("rgb-se", TrofeoReply(0x3a, 0), 2000),
            One("rgb-lm26", TrofeoReply(0x3a, 1), 2000),
            One("rgb-be", TrofeoReply(0x20, 0), 2000),
            One("unknown-pm", TrofeoReply(0x77, 0)),
            new("unknown-pm-saved", Model.LC5, [TrofeoReply(0x77, 0)]),
            One("short5", TrofeoReply(0x32, 0, length: 5)),
            One("short6", TrofeoReply(0x32, 0, length: 6)),
            One("serial", TrofeoReply(0x80, 0, serial: true)),
            One("wrong-magic", wrong),
            new("silent", saved, []),
            new("draw-le-dimmed", Model.FrozenWarframe, [TrofeoReply(0x3a, 0)]) { Draw = true, Brightness = 50 },
            new("bulk-composite", saved, [TrofeoReply(0x80, 0)])
                { Data = 1000, Bulk = [[0x81, 0x01], [0x02, 0x82]] },
            new("bulk-last-interface", saved, [TrofeoReply(0x80, 0)])
                { Data = 1000, Bulk = [[0x01], [0x03, 0x04]] },
            new("bulk-no-out", saved, [TrofeoReply(0x80, 0)]) { Data = 1000, Bulk = [[0x81]] },
            new("bulk-rgb", saved, [TrofeoReply(0x3a, 0)]) { Data = 2000, Bulk = [[0x02]] },
        };
        cases.AddRange(new[] { 1, 491, 492, 493, 1004, 1984 }
            .Select(n => One($"jpeg-{n}", TrofeoReply(0x80, 0), n)));
        return All(cases);
    }
}
