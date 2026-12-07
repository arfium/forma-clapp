"""The store banner, from Sculta's own drawings: `npm run banner`.

Two parts in assets/source/ (a gear and a flange) are drawn by Sculta (`sculta draw`, its
three-view blueprint). The TOP (X-Y) view of each is taken as it is, segment for segment,
and set in one light grey line on the icon's ground, on one dash-dot centre line, right of
the middle (the launcher writes the app's name over the left ~40%). Nothing is added but the
centre lines: no colour, no text, no other shapes.

    python3 -I scripts/banner.py [path/to/sculta]

The engine defaults to target/static-release/sculta (scripts/build-engine.sh). Needs
rsvg-convert. Writes assets/banner.png, 3440x512.
"""
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "static-release", "sculta")
OUT = os.path.join(ROOT, "assets", "banner.png")

W, H, MID = 3440, 512, 256
GROUND, LINE, CENTRE = "#111419", "#C9D0D9", "#4C5562"
DASH = 'stroke-dasharray="44 12 8 12"'
# (part, centre x, height of its plan view), left to right.
PARTS = [("gear", 2010, 392), ("flange", 2780, 196)]


def plan_view(part, work):
    """The TOP (X-Y) view's segments from `sculta draw`, and their bounding box."""
    svg = os.path.join(work, f"{part}.svg")
    src = os.path.join(ROOT, "assets", "source", f"{part}.sculta")
    subprocess.run([ENGINE, "draw", "--out", svg, src], check=True, stdout=subprocess.DEVNULL,
                   env={**os.environ, "HOME": work})
    text = open(svg).read()
    views = re.findall(r'<g stroke="#0f172a"[^>]*>(.*?)</g>', text, re.S)
    if len(views) != 4:
        sys.exit(f"sculta draw gave {len(views)} outline views for {part}, expected four (front, right, top, iso)")
    segs = [tuple(map(float, m)) for m in
            re.findall(r'x1="([-\d.]+)" y1="([-\d.]+)" x2="([-\d.]+)" y2="([-\d.]+)"', views[2])]
    xs = [s[0] for s in segs] + [s[2] for s in segs]
    ys = [s[1] for s in segs] + [s[3] for s in segs]
    return segs, (min(xs), min(ys), max(xs), max(ys))


def main():
    with tempfile.TemporaryDirectory() as work:
        body = [f'<line x1="1560" y1="{MID}" x2="3240" y2="{MID}" stroke="{CENTRE}" stroke-width="3" {DASH}/>']
        for part, cx, ht in PARTS:
            segs, (x0, y0, x1, y1) = plan_view(part, work)
            k = ht / (y1 - y0)
            mx, my = (x0 + x1) / 2, (y0 + y1) / 2
            d = " ".join(f"M{cx + (a - mx) * k:.1f} {MID + (b - my) * k:.1f}L{cx + (c - mx) * k:.1f} {MID + (e - my) * k:.1f}"
                         for a, b, c, e in segs)
            body.append(f'<path d="{d}" fill="none" stroke="{LINE}" stroke-width="4" stroke-linecap="round"/>')
            body.append(f'<line x1="{cx}" y1="{MID - ht / 2 - 34}" x2="{cx}" y2="{MID + ht / 2 + 34}" '
                        f'stroke="{CENTRE}" stroke-width="3" {DASH}/>')
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">'
               f'<rect width="{W}" height="{H}" fill="{GROUND}"/>' + "".join(body) + "</svg>")
        path = os.path.join(work, "banner.svg")
        open(path, "w").write(svg)
        subprocess.run(["rsvg-convert", "-w", str(W), "-h", str(H), path, "-o", OUT], check=True)
    print(OUT)


main()
