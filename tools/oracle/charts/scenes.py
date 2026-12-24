import math, sys, os
out = sys.argv[1]
def w(name, text):
    with open(os.path.join(out, name), "w") as f:
        f.write(text)

wave = [round(50 + 45 * math.sin(i / 5.0) + (i % 7) - 3, 2) for i in range(140)]
ramp = [i * 5 for i in range(0, 21)] + [100 - i * 4 for i in range(0, 26)] + [i * 3 for i in range(0, 34)]
signed = [round(60 * math.sin(i / 6.0), 2) for i in range(80)]
short = [10, 80, 35, 90, 55, 20, 70]
sensors = [
    ("wave", wave[-1], wave), ("ramp", ramp[-1], ramp), ("signed", signed[-1], signed),
    ("short", short[-1], short), ("low", 2, [2]), ("mid", 55, [55]), ("high", 92, [92]),
    ("full", 100, [100]), ("zero", 0, [0]), ("third", 33.9, [33.9]), ("over", 250, [250]),
    ("none", None, []),
]
w("sensors.tsv", "# id\tnow\tsamples, oldest first\n" + "".join(
    f"{i}\t{'-' if n is None else n}\t{','.join(map(str, s)) if s else '-'}\n" for i, n, s in sensors))
w("tables.tsv", "# table\trow of cells; the first row of a table names its columns\n" + "".join(
    f"drives\t{r}\n" for r in ["Drive|Used|Free|Temp", "C:|81.5%|120.0GB|41.0°C", "D: a very long volume name|7.0%|1.8TB|35.5°C",
                              "E:|100%|0.0B|29.0°C", "F:|0%|500.0GB|"]))

def item(kind, props):
    body = "".join(f"<{k}>{v}</{k}>" for k, v in props.items())
    return f'  <DisplayItem xsi:type="{kind}">\n    {body}\n  </DisplayItem>\n'

def chart(kind, sensor, x, y, **props):
    base = {"Name": f"{sensor} at {x},{y}", "X": x, "Y": y}
    base.update(props)
    base.update({"SensorType": "Plugin", "PluginSensorId": sensor})
    return item(kind, base)

def graph(sensor, x, y, **p):
    base = dict(Width=160, Height=60, BackgroundColor="#FF202830", FrameColor="#FFFFFFFF",
                Color="#FF40C0FF", FillColor="#6040C0FF", Type="LINE", Thickness=2, Step=4)
    base.update(p)
    return chart("GraphDisplayItem", sensor, x, y, **base)

def bar(sensor, x, y, **p):
    base = dict(Width=160, Height=24, BackgroundColor="#FF303840", FrameColor="#FFFFFFFF",
                Color="#FF40FF80", GradientColor="#FF104020")
    base.update(p)
    return chart("BarDisplayItem", sensor, x, y, **base)

def donut(sensor, x, y, **p):
    base = dict(Rotation=90, Width=90, Height=90, Frame="false", BackgroundColor="#FF404850",
                Color="#FFFF8040", FrameColor="#FFFFFFFF", Thickness=12, Span=360)
    base.update(p)
    return chart("DonutDisplayItem", sensor, x, y, **base)

def table(x, y, **p):
    base = dict(Name="table", X=x, Y=y, Font="Liberation Sans", FontStyle="Regular", FontSize=13,
                Color="#FFE0E0E0", PluginSensorId="drives")
    base.update(p)
    return item("TableSensorDisplayItem", base)

limits = dict(Threshold=50, Threshold2=80, ThresholdColor="#FFDD8800", Threshold2Color="#FFFF2020")
scenes = {
    "line": (340, 290, "#FF101418", 1, [
        graph("wave", 5, 5), graph("short", 175, 5),
        graph("wave", 5, 75, Step=7, Thickness=5, Fill="false", Frame="false", Background="false"),
        graph("signed", 175, 75, MinValue=-50, MaxValue=50),
        graph("wave", 5, 145, MinValue=20, MaxValue=60),
        graph("wave", 175, 145, AutoValue="true"),
        graph("short", 5, 215, FlipX="true"), graph("none", 175, 215),
    ]),
    "thresholds": (340, 290, "#FF101418", 1, [
        graph("ramp", 5, 5, Width=330, **limits),
        graph("wave", 5, 75, Threshold2=70, Threshold2Color="#FFFF2020", Fill="false", Thickness=3),
        graph("ramp", 175, 75, Type="HISTOGRAM", Thickness=5, Step=1, **limits),
        graph("wave", 5, 145, **limits), graph("low", 175, 145, **limits),
        bar("mid", 5, 215, **limits), bar("high", 175, 215, **limits),
        bar("third", 5, 245, Gradient="false", Threshold=30, ThresholdColor="#FFDD8800"),
        donut("high", 175, 195, **limits),
    ]),
    "histogram": (340, 290, "#FF101418", 1, [
        graph("wave", 5, 5, Type="HISTOGRAM", Thickness=6, Step=2),
        graph("wave", 175, 5, Type="HISTOGRAM", Thickness=2, Step=1),
        graph("ramp", 5, 75, Type="HISTOGRAM", Thickness=10, Step=4, Fill="false", Frame="false"),
        graph("short", 175, 75, Type="HISTOGRAM", Thickness=6),
        graph("wave", 5, 145, Type="HISTOGRAM", AutoValue="true", Thickness=4),
        graph("short", 175, 145, Type="HISTOGRAM", FlipX="true", Thickness=9),
        graph("signed", 5, 215, Type="HISTOGRAM", MinValue=20, MaxValue=60, Thickness=4),
        graph("zero", 175, 215, Type="HISTOGRAM", Thickness=12),
    ]),
    "bar": (340, 320, "#FF101418", 1, [
        bar("mid", 5, 5), bar("high", 175, 5, Gradient="false"),
        bar("mid", 5, 35, CornerRadius=12), bar("low", 175, 35, CornerRadius=20),
        bar("mid", 5, 65, Frame="false", CornerRadius=8), bar("third", 175, 65, Background="false"),
        bar("over", 5, 95, CornerRadius=6), bar("zero", 175, 95, CornerRadius=6),
        bar("none", 5, 125), bar("mid", 175, 125, AutoValue="true", MaxValue=60),
        bar("mid", 5, 155, Width=24, Height=150), bar("low", 35, 155, Width=40, Height=150, CornerRadius=20),
        bar("high", 85, 155, Width=30, Height=150, FlipX="true", Frame="false"),
        bar("mid", 125, 155, Width=60, Height=60), bar("mid", 195, 155, Width=2, Height=30),
        bar("high", 205, 165, Width=120, Height=20, Rotation=30, CornerRadius=4),
        bar("third", 205, 220, FlipX="true", Width=120),
        # See-through colors: with a gradient the alpha of the color counts twice.
        bar("high", 205, 255, Width=120, Color="#8040FF80", GradientColor="#C0104020", CornerRadius=6),
        bar("high", 205, 285, Width=120, Color="#8040FF80", Gradient="false"),
    ]),
    "donut": (400, 300, "#FF101418", 1, [
        donut("third", 5, 5), donut("full", 105, 5), donut("mid", 205, 5, Frame="true"),
        donut("full", 305, 5, Frame="true"),
        donut("mid", 5, 105, Span=270, Frame="true"), donut("full", 105, 105, Span=270, Rotation=135),
        donut("high", 205, 105, Span=180, Background="false", Rotation=180),
        donut("mid", 305, 105, Thickness=80),
        donut("third", 5, 205, Rotation=0), donut("mid", 105, 205, FlipX="true", Span=300),
        donut("zero", 205, 205, Span=90, Frame="true"),
        donut("high", 305, 205, Width=41, Height=20, Thickness=6), donut("none", 355, 250, Width=40, Height=40),
    ]),
    "table": (420, 320, "#FF101418", 1.33, [
        table(5, 5, TableFormat="0:60|1:50|2:60|3:50"),
        table(5, 100, TableFormat="0:80|1:60|2:70", RightAlign="true", MaxRows=2),
        table(260, 100, TableFormat="1:60|9:10|x|0:80|2", ShowHeader="false", Color="FFFFD040"),
        table(5, 170, TableFormat="0:50|1:60", Wrap="false", Ellipsis="false", Bold="true", FontStyle=""),
        table(160, 170, TableFormat="0:60|3:60", GlowEnabled="true", GlowColor="#FFFF4040", GlowRadius=3, Rotation=45),
    ]),
    "placed": (260, 200, "#FF101418", 1, [
        graph("wave", 11, 13, Width=201, Height=81, Rotation=20),
        bar("mid", 21, 201, Width=301, Height=31, CornerRadius=9),
        donut("third", 381, 27, Width=121, Height=121),
        table(21, 261, FontSize=27, TableFormat="0:60|1:70"),
    ]),
}
head = ('<?xml version="1.0" encoding="utf-8"?>\n<ArrayOfDisplayItem xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" '
        'xmlns:xsd="http://www.w3.org/2001/XMLSchema">\n')
index = "# name\twidth\theight\tbackground\tfontScale\tscale\n"
for name, (width, height, bg, font_scale, items) in scenes.items():
    w(f"{name}.xml", head + "".join(items) + "</ArrayOfDisplayItem>\n")
    scale = 0.5 if name == "placed" else 1
    index += f"{name}\t{width}\t{height}\t{bg}\t{font_scale}\t{scale}\n"
w("scenes.tsv", index)
