#!/usr/bin/env python3
"""Writes the items and the data of the scenes of the profile oracle.

Usage, from the workspace root:
python3 -I tools/oracle/profile/scenes.py crates/ip-render/tests/data/profile
"""
import math
import sys
from pathlib import Path

FONT = {"Font": "Liberation Sans", "FontStyle": "Regular"}
STILL = {"GradientAnimationSpeed": 0}
SHAPES = ["Rectangle", "Capsule", "Trapezoid", "Parallelogram", "Ellipse", "Triangle",
          "Pentagon", "Hexagon", "Octagon", "Star", "Plus", "Arrow"]
GRADIENTS = ["Linear", "Sweep", "Radial", "Diamond", "Reflected", "Spiral"]


def element(tag, value):
    if isinstance(value, bool):
        value = "true" if value else "false"
    return f"<{tag}>{value}</{tag}>"


def item(kind, name, x, y, **properties):
    body = element("Name", name) + element("X", x) + element("Y", y)
    body += "".join(element(key, value) for key, value in properties.items())
    return f'  <DisplayItem xsi:type="{kind}">{body}</DisplayItem>'


def group(name, x, y, children):
    body = element("Name", name) + element("X", x) + element("Y", y)
    inner = "\n".join(children)
    return f'  <DisplayItem xsi:type="GroupDisplayItem">{body}<DisplayItems>\n{inner}\n  </DisplayItems></DisplayItem>'


def document(items):
    head = ('<?xml version="1.0" encoding="utf-8"?>\n<ArrayOfDisplayItem '
            'xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" '
            'xmlns:xsd="http://www.w3.org/2001/XMLSchema">\n')
    return head + "\n".join(items) + "\n</ArrayOfDisplayItem>\n"


def shape(name, x, y, width, height, kind="Rectangle", **properties):
    return item("ShapeDisplayItem", name, x, y, Type=kind, Width=width, Height=height,
                **{**STILL, **properties})


def picture(kind, name, x, y, file=None, **properties):
    if file:
        properties = {"FilePath": file, "RelativePath": True, **properties}
    return item(kind, name, x, y, **properties)


def gauge(name, x, y):
    images = "".join(
        f"<ImageDisplayItem><Name>g{i}.png</Name><FilePath>g{i}.png</FilePath>"
        "<RelativePath>true</RelativePath></ImageDisplayItem>" for i in range(3))
    body = element("Name", name) + element("X", x) + element("Y", y)
    body += element("SensorType", "Plugin") + element("PluginSensorId", "mid")
    return f'  <DisplayItem xsi:type="GaugeDisplayItem">{body}<Images>{images}</Images></DisplayItem>'


def chart(kind, name, x, y, sensor, **properties):
    return item(kind, name, x, y, SensorType="Plugin", PluginSensorId=sensor,
                BackgroundColor="#FF202830", FrameColor="#FF8090A0", **properties)


def everything():
    text = lambda name, x, y, size, **p: item(
        "TextDisplayItem", name, x, y, **FONT, FontSize=size, Color=p.pop("Color", "#FFE0E0E0"), **p)
    dated = lambda kind, name, x, y, size, format: item(
        kind, name, x, y, **FONT, FontSize=size, Color="#FFFFD040", Format=format)
    inner = group("inner", 5, 5, [chart("BarDisplayItem", "inner bar", 240, 286, "high",
                                        Width=120, Height=14, Color="#FFFF6040"),
                                  # A picture without any size still stretches the group to its place.
                                  picture("ImageDisplayItem", "no size", 600, 340, "absent.png")])
    return [
        shape("backdrop", 0, 0, 640, 360, ShowFrame=False, FillColor="#FF18202C",
              GradientColor="#FF2A3C5C", GradientColor2="#FF101418", GradientAngle=30),
        text("InfoPanel", 10, 8, 28, Color="#FFFFFFFF", GlowEnabled=True,
             GlowColor="#FF4080FF", GlowRadius=6),
        text("right end", 630, 10, 14, RightAlign=True),
        text("a long title that has to scroll by", 240, 14, 16, Marquee=True, Width=160),
        item("SensorDisplayItem", "cpu temp", 10, 60, **FONT, FontSize=24, Color="#FF60FFA0",
             SensorType="Plugin", PluginSensorId="cpu", OverrideUnit=True, Unit="C"),
        dated("ClockDisplayItem", "clock", 100, 60, 24, "HH:mm"),
        dated("CalendarDisplayItem", "calendar", 200, 66, 16, "dd/MM/yyyy"),
        item("TableSensorDisplayItem", "drives", 10, 98, **FONT, FontSize=13, Color="#FFE0E0E0",
             PluginSensorId="drives", TableFormat="0:60|1:50|2:60", MaxRows=3),
        picture("ImageDisplayItem", "picture", 230, 100, "alpha.png", Width=48, Height=36),
        picture("SensorImageDisplayItem", "shown", 290, 100, "photo.jpg", SensorType="Plugin",
                PluginSensorId="cpu", Threshold1=0, Threshold2=100),
        picture("HttpImageDisplayItem", "web", 370, 100, SensorType="Plugin",
                PluginSensorId="address", Width=40, Height=30),
        gauge("needle", 420, 100),
        chart("GraphDisplayItem", "wave", 10, 190, "wave", Width=200, Height=60,
              Color="#FF40C0FF", FillColor="#6040C0FF", Type="LINE", Thickness=2, Step=4),
        chart("BarDisplayItem", "load", 230, 196, "mid", Width=200, Height=20,
              Color="#FF40FF80", GradientColor="#FF104020", CornerRadius=6),
        chart("DonutDisplayItem", "ring", 450, 180, "third", Rotation=90, Width=80, Height=80,
              Color="#FFFF8040", Thickness=12, Span=360),
        shape("star", 560, 190, 60, 60, "Star", Rotation=15, FrameThickness=3,
              GradientType="Spiral"),
        item("GuideDisplayItem", "guide h", 320, 268, Length=400),
        item("GuideDisplayItem", "guide v", 222, 220, Length=150, Rotation=90, Color="#FFFF00FF"),
        group("cluster", 999, 999, [
            text("in a group", 20, 284, 18),
            shape("pill", 130, 280, 90, 28, "Capsule", CornerRadius=12, FrameThickness=2,
                  FillColor="#FF8040C0", ShowGradient=False, FrameColor="#FFFFFFFF"),
            inner,
        ]),
        text("ghost", 20, 320, 30, Hidden=True),
        picture("ImageDisplayItem", "tinted", 500, 280, "alpha.png", Width=64, Height=48,
                Rotation=20, Layer=True, LayerColor="#77FF0000"),
        shape("edge", -20, 320, 60, 60, Rotation=30, FrameThickness=2),
        shape("outside", 700, 20, 40, 40),
    ]


def shapes():
    out = []
    for i, kind in enumerate(SHAPES):
        x, y = 10 + (i % 6) * 105, 10 + (i // 6) * 95
        out.append(shape(f"s{i}", x, y, 81, 75, kind, FrameThickness=1 + i % 4,
                         FrameColor="#FFFFFFFF", FillColor="#FFFF3030",
                         ShowGradient=i % 2 == 0, GradientType=GRADIENTS[(i // 2) % 6],
                         CornerRadius=18, GradientAngle=20 * i))
    for row, angle in enumerate([0, 30, -45]):
        for i, gradient in enumerate(GRADIENTS):
            out.append(shape(f"g{row}-{i}", 10 + i * 105, 200 + row * 55, 93, 45,
                             ShowFrame=False, GradientType=gradient, GradientAngle=angle))
    last = 370
    out += [
        shape("translucent", 10, last, 60, 40, "Ellipse", FillColor="#80FFFFFF",
              FrameColor="#80FFFFFF", GradientAngle=90),
        shape("no fill", 80, last, 60, 40, ShowFill=False, FrameThickness=6),
        shape("bad fill", 150, last, 60, 40, FillColor="nope", FrameColor="#FF00FFFF",
              ShowGradient=False),
        shape("bad gradient", 220, last, 60, 40, GradientColor="nope", FillColor="#FF406080"),
        shape("turned", 300, last, 61, 31, "Capsule", Rotation=45, CornerRadius=40),
        shape("no corner", 370, last, 60, 40, "Capsule", CornerRadius=-3),
        shape("hairline", 440, last, 60, 40, FrameThickness=0, FrameColor="#FFFFFFFF",
              ShowFill=False, ShowGradient=False),
        shape("odd plus", 510, last, 41, 57, "Plus", Rotation=-30),
        shape("forward", 10, 430, 90, 60, GradientAnimationSpeed=300, ShowFrame=False),
        shape("backward", 120, 430, 90, 60, GradientAnimationSpeed=300, GradientAngle=-1,
              GradientType="Sweep", ShowFrame=False),
        shape("slow radial", 230, 430, 90, 60, GradientAnimationSpeed=77,
              GradientType="Radial", ShowFrame=False),
        shape("animated frame", 340, 430, 90, 60, "Hexagon", GradientAnimationSpeed=-190,
              GradientType="Linear", ShowFill=False, FrameThickness=8),
        item("GuideDisplayItem", "slanted", 540, 460, Length=121, Rotation=33, Color="#FFFFFF00"),
        item("GuideDisplayItem", "no color", 540, 460, Length=121, Rotation=-33, Color="nope"),
    ]
    return out


def samples():
    return ",".join(f"{50 + 40 * math.sin(i / 7):.2f}" for i in range(60))


def main():
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    write = lambda name, text: (folder / name).write_text(text, encoding="utf-8")
    write("everything.xml", document(everything()))
    write("shapes.xml", document(shapes()))
    last = samples().rsplit(",", 1)[1]
    write("sensors.tsv", "# id\tnow\tsamples, oldest first\n"
          f"wave\t{last}\t{samples()}\ncpu\t42\t42\nmid\t55\t55\nhigh\t92\t92\nthird\t33.9\t33.9\n")
    write("tables.tsv", "# table\trow of cells; the first row of a table names its columns\n"
          "drives\tDrive|Used|Free\ndrives\tC:|81.5%|120.0GB\n"
          "drives\tD: a very long volume name|7.0%|1.8TB\ndrives\tE:|100%|0.0B\ndrives\tF:|0%|500.0GB\n")
    write("texts.tsv", "# name of the item\twhat it writes\n"
          "cpu temp\t42C\nclock\t14:05\ncalendar\t24/12/2026\n")
    write("web.tsv", "# plugin sensor\taddress it says\tfile served there\n"
          "address\thttp://pictures.test/now\tstill.webp\n")
    picked = "InfoPanel,right end,drives,picture,shown,web,needle,wave,star,guide h,guide v,in a group,pill,edge,outside,cluster,ghost"
    scenes = [
        ("everything", "everything", 640, 360, "#FF101418", "1.33", 2000, "-", "-", "-", 1),
        ("selection-on", "everything", 640, 360, "#FF101418", "1.33", 2100, picked, "cluster", 20, 1),
        ("selection-off", "everything", 640, 360, "#FF101418", "1.33", 2700, picked, "cluster", 20, 1),
        ("hover-inner", "everything", 640, 360, "#00000000", "1", 2100, "-", "inner", 20, 1),
        ("shapes", "shapes", 640, 500, "#FF202830", "1", 0, "-", "-", "-", 1),
        ("shapes-later", "shapes", 640, 500, "#FF202830", "1", 1234, "-", "-", "-", 1),
        ("shapes-half", "shapes", 320, 250, "#FF202830", "1", 0, "-", "-", "-", 0.5),
    ]
    head = "# name\titems\twidth\theight\tbackground\tfont scale\tmillis\tselected\thover\tgrid\tscale\n"
    write("scenes.tsv", head + "".join("\t".join(map(str, row)) + "\n" for row in scenes))


if __name__ == "__main__":
    main()
