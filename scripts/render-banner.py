#!/usr/bin/env python3
"""Draw the family's banners: 3440x512, the 215:32 the format fixes.

Colour, type, icon — and nothing else. An earlier pass drew a geometric motif per app and
they read as decoration: flat vector diagrams have no material and no depth, so at the
128px the library actually renders they look like placeholder art next to a real product
shot. This is the plainer thing that works: the app's own mark at a size that reads, its
own colour as a field rather than a flat fill, and one line saying what it is for.

The line is NOT the app's name. The launcher already prints that over the scrim on the
left, and the same word twice in one strip at two sizes reads as an accident. What the
banner adds is the sentence the name cannot carry.

Apps whose banner is a photograph or supplied artwork are not in here — see BESPOKE.
"""
import pathlib, subprocess, sys
from PIL import Image, ImageDraw, ImageFont, ImageFilter

W, H = 3440, 512
SCRIM = 1376                      # the launcher's, and the app name's
RIGHT_EDGE = 3300                 # everything stays inside this
FONT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "fonts"

# ground, accent, and the one line. Grounds and accents are sampled from each app's own
# mark so the banner and the icon read as one thing on a shelf.
APPS = {
    "clappfather": ("#0A0A0A", "#E1FF00", "publish a clapp"),
    "clock":       ("#141416", "#F5F5F8", "alarms your agent sets"),
    "digikey":     ("#240406", "#E11B22", "the catalogue, rationed"),
    "instagram":   ("#15080F", "#DA2E7C", "posts, behind a gate"),
    "mail":        ("#0D1826", "#3B82D6", "mail that wakes your agent"),
    "maps":        ("#00301F", "#14C08A", "one map, both of you"),
    "newcore":     ("#0B0B0B", "#F2F2F2", "agents author"),
    "roadway":     ("#0A0A0A", "#FF6B1A", "whose turn it is"),
    "template":    ("#0A0A0A", "#C1E515", "fork this into a clapp"),
    "tracker":     ("#0A0A0A", "#86EFAC", "one board, both of you"),
}

# These carry a photograph or artwork instead, composed by hand. Listed so nobody
# regenerates over one by running this with no arguments.
BESPOKE = {"jlcpcb", "github", "whatsapp", "maps", "higgsfield", "telegram", "chess"}


def render(name, root):
    ground, accent, line = APPS[name]
    c = Image.new("RGB", (W, H), ground)

    # The colour, as a field with somewhere to look rather than a flat fill: a wide, very
    # soft lift of the accent behind the mark.
    lift = Image.new("RGB", (W, H), ground)
    ImageDraw.Draw(lift).ellipse([1820, -460, 3560, 970], fill=accent)
    c = Image.blend(c, lift.filter(ImageFilter.GaussianBlur(280)), 0.20)

    icon = Image.open(root / "assets" / "icon.png").convert("RGBA")
    s = 296 / icon.size[1]
    icon = icon.resize((int(icon.size[0] * s), 296), Image.LANCZOS)
    ix, iy = 1900, (H - 296) // 2
    c.paste(icon, (ix, iy), icon)

    # One line, set once. At 128px tall this is ~16px on screen, which is why it is short
    # and why it is set at 500 rather than a weight that fills in at that size.
    d = ImageDraw.Draw(c)
    f = ImageFont.truetype(str(FONT / "PlusJakartaSans-500.ttf"), 66)
    tx = ix + icon.size[0] + 110
    left, top, right, bottom = d.textbbox((0, 0), line, font=f)
    # The line must FIT. A banner whose type runs off the right edge is not a long line,
    # it is a broken picture — and it only shows at render size, where nobody is looking.
    room = RIGHT_EDGE - tx
    assert right - left <= room, (
        f"{name}: \"{line}\" is {right - left}px wide, {room}px of room. Shorten it."
    )
    d.text((tx, (H - (bottom - top)) // 2 - top), line, font=f, fill="#FFFFFF")

    out = root / "assets" / "banner.png"
    c.save(out, optimize=True)
    kb = out.stat().st_size // 1024
    assert kb <= 2048, f"{name}: {kb} KiB over 2 MiB"
    return f"{name:12} {W}x{H}  {W/H:.2f}:1  {kb} KiB"


if __name__ == "__main__":
    base = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    for name in (sys.argv[2:] or sorted(APPS)):
        if name in BESPOKE:
            print(f"  {name:12} skipped — its banner is artwork, not generated")
            continue
        print(" ", render(name, base / f"{name}-clapp"))
