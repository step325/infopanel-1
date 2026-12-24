// What each revision is made to do.
using System.Collections.Generic;
using System.Text;
using System.Threading.Tasks;
using InfoPanel.TuringPanel;

namespace OracleTuringSerial;

public static class Scripts
{
    private const string Again = "needReSend:1";
    private const uint Red = 0x0000ffff, Green = 0x00ff00ff, Half = 0x0a141e80;

    private static byte[] Hello(string text) => [.. Encoding.ASCII.GetBytes(text), 0];

    private static async Task<IEnumerable<string>> RevisionA()
    {
        var p0 = new Picture(320, 480);
        var p1 = p0.With(new Area(40, 60, 30, 30), new Area(200, 300, 5, 5, Half));
        var p2 = p1.With(new Area(0, 0, 320, 200, Green));
        var p3 = p2.With(new Area(319, 479, 1, 1));
        return await Sessions.Run("a", TuringPanelModel.TURING_3_5, [], 70,
            new Show(p0), new Show(p1), new Show(p1), new Light(25), new Idle(),
            new Show(p2), new Show(p3), new Light(0), new Idle());
    }

    private static async Task<IEnumerable<string>> RevisionC()
    {
        var p0 = new Picture(800, 480);
        var p1 = p0.With(new Area(40, 60, 20, 20), new Area(300, 200, 7, 7, Half));
        var p2 = p1.With(new Area(100, 100, 120, 80, Green));
        // Two rectangles: the answer to the last one decides.
        var p3 = p2.With(new Area(0, 0, 20, 20, Green), new Area(700, 400, 20, 20, Green));
        var p4 = p3.With(new Area(0, 0, 20, 20, Red), new Area(700, 400, 20, 20, Red));
        var p5 = p4.With(new Area(400, 0, 20, 20));
        // A rectangle of two tiles whose first one fails.
        var p6 = p5.With(new Area(200, 320, 120, 80, Green));
        var p7 = p6.With(new Area(0, 0, 800, 240, Red));
        return await Sessions.Run("c", TuringPanelModel.REV_5INCH, Hello("chs_5inch.dev1_rom1.87"), 60,
            new Show(p0), new Show(p1), new Show(p2), new Show(p3, Again, Panel.Fine),
            new Show(p4, Panel.Fine, Again), new Show(p4), new Show(p5, ""), new Show(p5),
            new Show(p6, Again), new Show(p6), new Show(p7), new Light(0), new Idle());
    }

    private static async Task<IEnumerable<string>> RevisionE()
    {
        var p0 = new Picture(480, 1920);
        var p1 = p0.With(new Area(32, 64, 32, 32), new Area(300, 1000, 9, 9, Half));
        var p2 = p1.With(new Area(256, 320, 128, 96, Green));
        var p3 = p2.With(new Area(0, 0, 32, 32, Green));
        var p4 = p3.With(new Area(448, 1888, 32, 32, Green));
        var p5 = p4.With(new Area(0, 960, 480, 500, Red));
        return await Sessions.Run("e", TuringPanelModel.REV_8INCH, Hello("chs_88inch.dev1_rom1.88"), 100,
            new Show(p0), new Show(p1), new Show(p2), new Show(p3, Again), new Show(p3),
            new Show(p4, ""), new Show(p4), new Show(p5), new Light(40), new Idle());
    }

    // 2.1": the Windows library takes it for 480x1920, so no picture is whole.
    private static async Task<IEnumerable<string>> Round()
    {
        var p0 = new Picture(480, 480);
        var p1 = p0.With(new Area(470, 470, 10, 10));
        var p2 = p1.With(new Area(0, 0, 480, 300, Green));
        return await Sessions.Run("e21", TuringPanelModel.REV_2INCH, Hello("chs_21inch.dev1_rom1.00"), 100,
            new Show(p0), new Show(p1), new Show(p2), new Show(p2, Again), new Show(p0, Again),
            new Show(p0));
    }

    private static async Task<IEnumerable<string>> Greetings()
    {
        var lines = new List<string>();
        foreach (var (name, model, hello) in new (string, TuringPanelModel, byte[])[]
        {
            ("c-other", TuringPanelModel.REV_5INCH, Hello("chs_88inch.dev1_rom1.88")),
            ("c-silent", TuringPanelModel.REV_5INCH, []),
            ("c-unended", TuringPanelModel.REV_5INCH, Encoding.ASCII.GetBytes("chs_5inch")),
            ("e-other", TuringPanelModel.REV_8INCH, Hello("turing")),
            ("e-short", TuringPanelModel.REV_8INCH, Hello("chs")),
            ("e-21", TuringPanelModel.REV_8INCH, Hello("chs_21inch")),
        })
            lines.AddRange(await Sessions.Run(name, model, hello, 100));
        return lines;
    }

    public static async Task<List<string>> All()
    {
        var lines = new List<string>();
        foreach (var script in new[] { RevisionA, RevisionC, RevisionE, Round, Greetings })
            lines.AddRange(await script());
        return lines;
    }
}
