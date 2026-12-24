"""Writes the small pictures the image tests and the oracle share.

The GIF files are written byte by byte, so that the rectangle, the disposal and the delay
of every frame are exactly those listed. Run from the workspace root:
python3 tools/oracle/images/make_images.py
"""

import pathlib
import struct

from PIL import Image, ImageDraw

OUT = pathlib.Path("crates/ip-render/tests/data/images/assets/00000000-0000-0000-0000-000000000000")

PALETTE = [(0, 0, 0), (220, 30, 30), (30, 180, 60), (40, 60, 220), (240, 220, 40), (255, 255, 255), (128, 128, 128), (255, 0, 255)]


def lzw(indices):
    """LZW data whose codes never grow: a clear code comes before the table does."""
    clear, end, size = 8, 9, 4
    codes = [clear]
    for i, index in enumerate(indices):
        if i and i % 6 == 0:
            codes.append(clear)
        codes.append(index)
    codes.append(end)
    bits = count = 0
    data = bytearray()
    for code in codes:
        bits |= code << count
        count += size
        while count >= 8:
            data.append(bits & 255)
            bits >>= 8
            count -= 8
    if count:
        data.append(bits & 255)
    blocks = bytearray([3])
    for start in range(0, len(data), 255):
        chunk = data[start : start + 255]
        blocks.append(len(chunk))
        blocks += chunk
    return bytes(blocks) + b"\0"


def gif(name, size, frames):
    """frames: (x, y, rows of palette indices, disposal, delay in ms, transparent index)."""
    out = bytearray(b"GIF89a" + struct.pack("<HHBBB", size[0], size[1], 0xF2, 0, 0))
    out += bytes(channel for color in PALETTE for channel in color)
    out += b"!\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00"
    for x, y, rows, disposal, delay, clear in frames:
        packed = disposal << 2 | (0 if clear is None else 1)
        out += b"!\xf9\x04" + struct.pack("<BHB", packed, delay // 10, clear or 0) + b"\0"
        out += b"," + struct.pack("<HHHHB", x, y, len(rows[0]), len(rows), 0)
        out += lzw([index for row in rows for index in row])
    (OUT / name).write_bytes(bytes(out) + b";")


def block(width, height, index):
    return [[index] * width for _ in range(height)]


def checker(width, height, a, b):
    return [[a if (x // 4 + y // 4) % 2 else b for x in range(width)] for y in range(height)]


def gifs():
    keep = [
        (0, 0, checker(24, 16, 1, 6), 1, 100, None),
        (2, 2, block(8, 6, 2), 1, 0, None),
        (10, 6, block(9, 8, 3), 1, 250, None),
    ]
    gif("keep.gif", (24, 16), keep)
    dispose = [
        (0, 0, block(24, 16, 1), 1, 100, None),
        (2, 2, block(8, 6, 2), 2, 100, None),
        (12, 2, block(8, 6, 3), 3, 100, None),
        (2, 9, block(8, 6, 4), 1, 100, None),
        (14, 9, block(8, 6, 5), 1, 100, None),
    ]
    gif("dispose.gif", (24, 16), dispose)
    sprite = []
    for step in range(3):
        rows = block(24, 16, 0)
        for y in range(4, 12):
            rows[y][2 + 7 * step : 10 + 7 * step] = [4] * 8
        sprite.append((0, 0, rows, 2, 100, 0))
    gif("sprite.gif", (24, 16), sprite)
    # More frames than are kept resized.
    long = [(0, 0, block(24, 16, 1), 1, 100, None)]
    long += [(2 * step, 4, block(2, 8, 4), 1, 100, None) for step in range(9)]
    gif("long.gif", (24, 16), long)


def shape(size, color, kind):
    image = Image.new("RGBA", size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    w, h = size
    if kind == 0:
        draw.ellipse((1, 1, w - 2, h - 2), fill=color)
    elif kind == 1:
        draw.rectangle((w // 4, 2, w - w // 4, h - 3), fill=color)
    else:
        draw.polygon([(w // 2, 1), (w - 2, h - 2), (1, h - 2)], fill=color)
    return image


def rasters():
    alpha = Image.new("RGBA", (32, 24))
    alpha.putdata([(x * 8, y * 10, 200 - x * 3, (x + y) * 255 // 54) for y in range(24) for x in range(32)])
    ImageDraw.Draw(alpha).rectangle((4, 4, 12, 12), fill=(255, 255, 255, 255))
    alpha.save(OUT / "alpha.png")
    photo = Image.new("RGB", (48, 32))
    photo.putdata([(x * 5, y * 7, (x * y) % 256) for y in range(32) for x in range(48)])
    ImageDraw.Draw(photo).ellipse((8, 4, 40, 28), outline=(255, 255, 255), width=3)
    photo.save(OUT / "photo.jpg", quality=90)
    shape((30, 20), (20, 200, 230, 180), 0).save(OUT / "still.webp", lossless=True, exact=True)
    frames = [shape((24, 16), color, kind) for kind, color in enumerate([(230, 40, 40, 255), (40, 230, 40, 128), (40, 40, 230, 255)])]
    frames[0].save(OUT / "anim.webp", save_all=True, append_images=frames[1:], duration=[120, 0, 80], lossless=True, exact=True)
    for i, color in enumerate([(230, 40, 40, 255), (40, 200, 40, 200), (40, 40, 230, 160)]):
        shape((20, 20), color, i).save(OUT / f"g{i}.png")
    whole = (OUT / "alpha.png").read_bytes()
    (OUT / "broken.png").write_bytes(whole[: len(whole) // 2])


SVG = """<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" {size}viewBox="0 0 60 40">
  <!-- A picture with a gradient, curves, a stroke and a part that leaves the box: it has
       to be long enough for the program to take it for an SVG, which asks for 512 bytes
       in all. -->
  <defs>
    <linearGradient id="fade" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#ff8800"/>
      <stop offset="1" stop-color="#0044ff" stop-opacity="0.6"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="56" height="36" rx="6" fill="url(#fade)"/>
  <circle cx="18" cy="20" r="11" fill="#22aa44" stroke="#ffffff" stroke-width="2"/>
  <path d="M34 30 C40 4 52 4 56 30 Z" fill="#cc2255" fill-opacity="0.8"/>
  <rect x="52" y="-6" width="16" height="14" fill="#888888"/>
</svg>
"""


def svgs():
    (OUT / "shape.svg").write_text(SVG.format(size='width="60" height="40" '))
    (OUT / "viewbox.svg").write_text(SVG.format(size=""))
    (OUT / "short.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>')


NAMESPACES = 'xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"'
# The program takes for an SVG only a file of 512 bytes or more.
PADDING = "<!-- " + "Padding, for the program to take the file for a picture. " * 10 + "-->"
SIZED = 'width="40" height="30" viewBox="0 0 40 30"'
RED = '<rect width="30" height="20" fill="#dd2222"/>'
OFFSET = '<rect x="10" y="10" width="30" height="20" fill="#dd2222"/><rect x="45" y="35" width="5" height="5" fill="#2222dd"/>'
MARKER = (
    '<defs><marker id="m" markerWidth="4" markerHeight="4" refX="2" refY="2"><circle cx="2" cy="2" r="2" fill="#2222dd"/>'
    '</marker></defs><path d="M5 15 L30 15" stroke="#dd2222" stroke-width="3" marker-end="url(#m)"/>'
)
# What the SVG module of Skia does not do by itself: name, root attributes, content.
FEATURES = {
    "symbol": (SIZED, '<symbol id="s" viewBox="0 0 20 20"><rect width="20" height="20" fill="#dd2222"/></symbol><use xlink:href="#s" x="5" y="5" width="20" height="20"/>'),
    "use": (SIZED, '<defs><rect id="r" width="10" height="10" fill="#dd2222"/></defs><use xlink:href="#r" x="2" y="2"/><use href="#r" x="22" y="15"/>'),
    "entity": (SIZED, '<rect x="5" y="5" width="20" height="20" style="fill:&red;"/>'),
    "marker": (SIZED, MARKER),
    "style": (SIZED, '<style>.a{fill:#00ff00}</style><rect class="a" x="5" y="5" width="20" height="20"/>'),
    "nested": (SIZED, '<svg x="5" y="5" width="20" height="10" viewBox="0 0 2 2"><rect width="4" height="4" fill="#dd2222"/></svg>'),
    "data": (SIZED, '<image x="4" y="4" width="20" height="20" xlink:href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAFklEQVR4nGP4z8AARAwMDP//MzAwAAAf7gP9y5pJpwAAAABJRU5ErkJggg=="/>'),
    "words": (SIZED, '<text x="2" y="20" font-family="Liberation Sans" font-size="14" fill="#dddddd">Abg 1</text>'),
}
# The sizes `Svg.Skia` gives a document.
SIZES = {
    "nodims": ("", RED),
    "offset": ("", '<rect x="10" y="5" width="30" height="20" fill="#dd2222"/>'),
    "negative": ("", '<rect x="-10" y="-5" width="30" height="20" fill="#dd2222"/><circle cx="30.5" cy="12" r="6" fill="#2222dd"/>'),
    "stroked": ("", '<rect x="10" y="10" width="30" height="20" fill="none" stroke="#dd2222" stroke-width="8"/>'),
    "line": ("", '<line x1="5" y1="10" x2="35" y2="10" stroke="#dd2222" stroke-width="4"/>'),
    "unseen": ("", '<rect x="4" y="4" width="10" height="10" fill="#dd2222"/><rect width="50" height="40" fill="none"/><rect width="80" height="30" visibility="hidden"/><defs><rect id="d" width="90" height="90"/></defs>'),
    "moved": ("", '<g transform="translate(5 7) scale(2)"><rect width="10" height="6" fill="#dd2222"/></g>'),
    "relative": ("", '<rect width="50%" height="50%" fill="#dd2222"/><rect x="20" y="10" width="30" height="20" fill="#2222dd"/>'),
    "marked": ("", MARKER),
    "mm": ('width="20mm" height="10mm"', '<rect width="100%" height="100%" fill="#dd2222"/>'),
    "units": ('width="0.5in" height="24pt"', '<rect width="100%" height="100%" fill="#dd2222"/>'),
    "fraction": ('width="40.7" height="20.2px"', '<rect width="100%" height="100%" fill="#dd2222"/>'),
    "percent": ('width="100%" height="100%"', RED),
    "wide": ('width="80"', RED),
    "widebox": ('width="80" viewBox="10 10 40 30"', OFFSET),
    "boxoffset": ('viewBox="10 10 40 30"', OFFSET),
    "boxnegative": ('viewBox="-20 -15 40 30"', '<rect x="-20" y="-15" width="10" height="8" fill="#dd2222"/><rect x="10" y="7" width="10" height="8" fill="#2222dd"/>'),
    "boxpercent": ('width="50%" height="200%" viewBox="10 10 40 30"', OFFSET),
    "boxsized": ('width="80" height="60" viewBox="10 10 40 30"', OFFSET),
    "emptybox": ('viewBox="0 0 0 0"', RED),
}


SHOWN = 'width="40" height="30" viewBox="0 0 40 30"'
BOXED = 'viewBox="0 0 30 20"'
FILLED = '<rect width="30" height="20" fill="#dd2222"/>'
TILE = '<rect width="6" height="6" fill="#dd2222"/>'
LETTERS = '<text x="20" y="17" text-anchor="middle" font-family="Liberation Sans" font-size="14" fill="#dddddd"{}>Ag</text>'
SQUARE = '<rect x="10" y="8" width="16" height="16" fill="#dd2222" {}/>'


def tiled(attributes, body=TILE):
    return f'<pattern id="p" {attributes}>{body}</pattern><rect x="6" y="5" width="32" height="24" fill="url(#p)"/>'


# What must look as `Svg.Skia` draws it: patterns away from the corner, and the
# properties it does not read.
FAITHFUL = {
    "tiles": (SHOWN, tiled('width="0.25" height="0.25"')),
    "tilescontent": (SHOWN, tiled('width="0.25" height="0.25" patternContentUnits="objectBoundingBox"', '<rect width="0.125" height="0.125" fill="#dd2222"/>')),
    "tilesuser": (SHOWN, tiled('x="3" y="2" width="10" height="10" patternUnits="userSpaceOnUse"')),
    "tilesturned": (SHOWN, tiled('x="3" y="2" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(20) scale(1.5)"')),
    "middle": (SHOWN, LETTERS.format(' dominant-baseline="middle"')),
    "hanging": (SHOWN, '<style>text{dominant-baseline:hanging}</style>' + LETTERS.format('')),
    "aligned": (SHOWN, LETTERS.format(' style="alignment-baseline:middle"')),
    # This one it does read, on a span: it stays.
    "raised": (SHOWN, '<text x="8" y="20" font-family="Liberation Sans" font-size="14" fill="#dddddd">A<tspan baseline-shift="8">g</tspan></text>'),
    "origin": (SHOWN, SQUARE.format('transform="rotate(30)" transform-origin="18 16"')),
    "originsheet": (SHOWN, '<style>rect{transform-origin:18px 16px}</style>' + SQUARE.format('transform="rotate(30)"')),
    "originstyle": (SHOWN, SQUARE.format('transform="rotate(30)" style="transform-origin: 18px 16px"')),
}
# What the original leaves unread, and references to themselves.
FADED = (
    '<style>.s{stroke-opacity:50%}</style><rect x="2" y="3" width="10" height="10" fill="#dd2222" opacity="50%"/>'
    '<rect x="15" y="3" width="10" height="10" fill="#dd2222" style="fill-opacity: 50%"/>'
    '<rect class="s" x="29" y="4" width="8" height="8" fill="none" stroke="#dd2222" stroke-width="4"/>'
)
UNREAD = {
    "backdrop": (SHOWN + ' style="background-color:#22aa44"', SQUARE.format('')),
    "faded": (SHOWN, FADED),
    "nofilter": (SHOWN, SQUARE.format('filter="url(#nope)"')),
    "nofunction": (SHOWN, SQUARE.format('filter="blur(3px)"') + '<rect x="30" y="8" width="8" height="8" fill="#dd2222" style="filter:grayscale(1)"/>'),
    "selfuse": (SHOWN, '<g id="a"><use xlink:href="#a"/>' + SQUARE.format('') + '</g>'),
    "selfmask": (SHOWN, '<mask id="m"><rect width="40" height="30" fill="#ffffff" mask="url(#m)"/></mask><g mask="url(#m)">' + SQUARE.format('') + '</g>'),
}
# How the root says its size, when not with a plain number.
SAID = {
    "styled": (BOXED + ' style="width:60px;height:40px"', FILLED),
    "styledover": (BOXED + ' width="50" height="50" style="WIDTH:60px;Height:40px"', FILLED),
    "styledjunk": (BOXED + ' width="60" height="40" style="width:abc;height:auto"', FILLED),
    "styledpercent": (BOXED + ' style="width:50%;height:200%"', FILLED),
    "styledimportant": (BOXED + ' style="width:60px !important;height:40px"', FILLED),
    "auto": (BOXED + ' width="auto" height="auto"', FILLED),
    "quarter": (BOXED + ' width="40Q" height="40Q"', FILLED),
    "rems": (BOXED + ' width="4rem" height="4rem"', FILLED),
    "capitals": (BOXED + ' width="60PX" height="60PX"', FILLED),
    "half": (BOXED + ' width="24.5" height="15.5"', FILLED),
    "bezier": ("", '<path d="M0 0C0 40 40 40 40 0Z" fill="#dd2222"/>'),
}
# Sizes that leave nothing drawn.
BLANK = {
    "ems": (BOXED + ' width="4em" height="2em"', FILLED),
    "exes": (BOXED + ' width="4ex" height="2ex"', FILLED),
    "zero": (BOXED + ' width="0" height="0"', FILLED),
    "tiny": (BOXED + ' width="0.4" height="0.4"', FILLED),
}


def encoded():
    """Files that declare an encoding of their own and hold letters of it."""
    body = LETTERS.format('').replace(">Ag<", ">\u00e9\u00a9<")
    for name, encoding in [("latin", "ISO-8859-1"), ("ascii", "US-ASCII")]:
        text = f'<?xml version="1.0" encoding="{encoding}"?>\n<svg {NAMESPACES} {SHOWN}>\n{PADDING}\n<title>\u00e9 \u00e8</title>{body}\n</svg>\n'
        (OUT / f"{name}.svg").write_bytes(text.encode("latin-1"))


def cases():
    for name, (attributes, body) in {**FEATURES, **SIZES, **FAITHFUL, **UNREAD, **SAID, **BLANK}.items():
        head = '<!DOCTYPE svg [ <!ENTITY red "#dd2222"> ]>\n' if name == "entity" else ""
        (OUT / f"{name}.svg").write_text(f'<?xml version="1.0" encoding="UTF-8"?>\n{head}<svg {NAMESPACES} {attributes}>\n{PADDING}\n{body}\n</svg>\n')


OUT.mkdir(parents=True, exist_ok=True)
gifs()
rasters()
svgs()
cases()
encoded()


SCENES = pathlib.Path("crates/ip-render/tests/data/images")


def item(kind, **props):
    body = "".join(f"<{key}>{value}</{key}>" for key, value in props.items())
    return f'  <DisplayItem xsi:type="{kind}">\n    {body}\n  </DisplayItem>\n'


def picture(name, x, y, **props):
    path = {"FilePath": name, "RelativePath": "true"} if name else {}
    return item("ImageDisplayItem", Name=name or "empty", X=x, Y=y, **path, **props)


def gauge(x, y, names, **props):
    images = "".join(
        f"<ImageDisplayItem><Name>{name}</Name><FilePath>{name}</FilePath><RelativePath>true</RelativePath></ImageDisplayItem>"
        for name in names
    )
    return item("GaugeDisplayItem", Name="gauge", X=x, Y=y, SensorType="Plugin", PluginSensorId="full", **props, Images=images)


def layout(name, *items):
    head = '<?xml version="1.0" encoding="utf-8"?>\n<ArrayOfDisplayItem xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">\n'
    (SCENES / f"{name}.xml").write_text(head + "".join(items) + "</ArrayOfDisplayItem>\n")


def scenes():
    layout(
        "stills",
        picture("alpha.png", 4, 4),
        picture("alpha.png", 44, 4, Width=48, Height=36),
        picture("photo.jpg", 100, 4, Scale=150),
        picture("photo.jpg", 180, 4, Width=20, Height=13),
        picture("still.webp", 4, 70, Rotation=30),
        picture("alpha.png", 60, 70, Rotation=15, Layer="true", LayerColor="#77FF0000"),
        picture("still.webp", 120, 70, Width=61, Height=41, Rotation=90),
        picture("", 4, 120, Width=60, Height=40),
        picture("", 80, 120, Width=9, Height=7),
        picture("", 100, 120, Width=51, Height=33, Rotation=25),
        picture("absent.png", 170, 120, Width=40, Height=30, Layer="true"),
    )
    layout(
        "svg",
        picture("shape.svg", 4, 4),
        picture("viewbox.svg", 80, 4, Width=90, Height=60),
        picture("shape.svg", 20, 90, Width=81, Height=31, Rotation=30),
        picture("shape.svg", 140, 90, Layer="true", LayerColor="#4400FF00"),
        picture("short.svg", 190, 4, Width=20, Height=20),
    )
    layout("features", *(picture(f"{name}.svg", 4 + 48 * (i % 4), 4 + 40 * (i // 4)) for i, name in enumerate(FEATURES)))
    layout(
        "natural",
        picture("nodims.svg", 4, 4),
        picture("nodims.svg", 50, 4, Width=61, Height=47),
        picture("mm.svg", 120, 4),
        picture("boxoffset.svg", 200, 4),
        picture("negative.svg", 4, 60),
        picture("stroked.svg", 60, 60, Width=66, Height=51),
        picture("line.svg", 130, 60, Width=74, Height=36),
        picture("relative.svg", 210, 60),
    )
    names = [*FAITHFUL, "latin", "ascii", "styled", "half", "bezier", *BLANK, *UNREAD, "emptybox"]
    layout("faithful", *(picture(f"{name}.svg", 4 + 44 * (i % 5), 4 + 34 * (i // 5), Width=40, Height=30) for i, name in enumerate(names)))
    layout(
        "gauge",
        gauge(4, 4, ["g0.png", "g1.png", "g2.png"], AnimationSpeed=15),
        gauge(60, 20, ["g0.png", "g1.png", "g2.png"], Width=30, Height=43, Scale=150, FlipX="true", Rotation=20),
        gauge(130, 20, ["shape.svg", "shape.svg"], FlipX="true", Scale=90),
        gauge(20, 60, ["g1.png"], Scale=133),
    )
    layout(
        "frames",
        picture("keep.gif", 4, 4, Scale=200),
        picture("sprite.gif", 60, 4, Scale=200),
        picture("anim.webp", 4, 44),
        picture("anim.webp", 40, 44, Width=60, Height=40),
    )
    layout(
        "plugin",
        item("HttpImageDisplayItem", Name="natural", X=4, Y=4, SensorType="Plugin", PluginSensorId="camera"),
        item("HttpImageDisplayItem", Name="resized", X=40, Y=6, Rotation=10, Width=61, Height=33, SensorType="Plugin", PluginSensorId="camera"),
        item("HttpImageDisplayItem", Name="unknown", X=110, Y=4, Width=30, Height=20, SensorType="Plugin", PluginSensorId="ghost"),
    )
    rows = ["# name\tlayout\twidth\theight\tbackground\tscale\tmillis", "stills\tstills\t240\t170\t#FF101418\t1\t0", "halved\tstills\t120\t85\t#FF101418\t0.5\t0"]
    rows += ["svg\tsvg\t240\t140\t#FF101418\t1\t0", "gauge\tgauge\t200\t100\t#FF101418\t1\t100", "plugin\tplugin\t150\t60\t#FF101418\t1\t0"]
    rows += [f"frames{t}\tframes\t170\t90\t#FF101418\t1\t{t}" for t in (0, 100, 101, 200, 201, 300, 450, 500, 650)]
    rows += ["features\tfeatures\t200\t90\t#FF101418\t1\t0", "natural\tnatural\t270\t120\t#FF101418\t1\t0"]
    rows += ["faithful\tfaithful\t230\t210\t#FF101418\t1\t0"]
    (SCENES / "scenes.tsv").write_text("\n".join(rows) + "\n")


scenes()
