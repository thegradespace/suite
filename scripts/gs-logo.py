#!/usr/bin/env python3
"""Write the Gradespace Suite header logo and the app icon's source SVG.

  python3 scripts/gs-logo.py        (needs fontTools: pip install fonttools)

Outputs, all committed so builds need none of these tools:

- assets/logo-parts/a.svg               the Gradespace mark alone (ring and bar), white, for tinting
- assets/logo-parts/wordmark-a.svg      the mark, in the wordmark's view box
- assets/logo-parts/wordmark-letters.svg  "Gradespace Suite" in Figtree Bold, as outlines, same view box
- assets/app-icon/artcraft-launcher.svg the app icon: the ring on Gradespace blue, with the four apps'
                                        colours inside it (file name kept for the build scripts)

Then run scripts/gs-icons.py to render the PNG, ICO and ICNS files from the icon SVG. The view-box
width over height of the wordmark is printed; it must match `icons::LOGO_ASPECT`.
"""
import pathlib

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEXT = "Gradespace Suite"

# The family's ring (an open C) and bar, on a 512 grid, as in the other Gradespace apps' icons.
RING = '<path d="M374.6 156 A154 154 0 1 0 374.6 356" fill="none" stroke="{c}" stroke-width="64"/>'
BAR = '<rect x="330" y="286" width="72" height="28" rx="14" fill="{c}"/>'
# The mark's own box on that grid: the ring's outer edge and the bar's right end.
MARK_BOX = (64.0, 64.0, 384.0)  # x, y, side


def mark(colour, bar=None):
    return RING.format(c=colour) + BAR.format(c=bar or colour)


def write(path, text):
    path.write_text(text, encoding="utf-8")
    print("wrote", path.relative_to(ROOT))


def letters():
    font = TTFont(ROOT / "assets" / "fonts" / "Figtree-Variable.ttf")
    font = instantiateVariableFont(font, {"wght": 700})
    glyphs = font.getGlyphSet()
    cmap = font.getBestCmap()
    hmtx = font["hmtx"]
    pen = SVGPathPen(glyphs)
    bounds = BoundsPen(glyphs)
    x = 0
    for ch in TEXT:
        name = cmap[ord(ch)]
        # Font units have y up; SVG has y down.
        glyphs[name].draw(TransformPen(pen, (1, 0, 0, -1, x, 0)))
        glyphs[name].draw(TransformPen(bounds, (1, 0, 0, -1, x, 0)))
        x += hmtx[name][0]
    cap = font["OS/2"].sCapHeight
    return pen.getCommands(), bounds.bounds, cap


def main():
    path, (x0, y0, x1, y1), cap = letters()
    # The mark stands a little taller than the capitals, centred on them; the letters follow
    # after a gap of a third of the mark.
    side = cap * 1.45
    top = -cap / 2 - side / 2
    gap = side * 0.33
    pad = side * 0.04
    vx, vy = -pad, min(top, y0) - pad
    width = side + gap + (x1 - x0) + 2 * pad
    height = max(top + side, y1) - vy + pad
    box = f"{vx:.2f} {vy:.2f} {width:.2f} {height:.2f}"
    mx, my, ms = MARK_BOX
    s = side / ms
    placed = f'<g transform="translate(0 {top:.2f}) scale({s:.5f}) translate({-mx} {-my})">{mark("#ffffff")}</g>'
    head = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}" role="img" aria-label="Gradespace Suite">\n  <title>Gradespace Suite</title>\n  '
    parts = ROOT / "assets" / "logo-parts"
    write(parts / "wordmark-a.svg", head + placed + "\n</svg>\n")
    shift = side + gap - x0
    write(parts / "wordmark-letters.svg", head + f'<path fill="#ffffff" transform="translate({shift:.2f} 0)" d="{path}"/>\n</svg>\n')
    write(
        parts / "a.svg",
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{mx} {my} {ms} {ms}" role="img" aria-label="Gradespace">\n'
        f'  <title>Gradespace</title>\n  {mark("#ffffff")}\n</svg>\n',
    )
    # The app icon: Gradespace blue, the white ring, and Write, Sheets, Slides and PDF as four tiles.
    tiles = []
    colours = ["#A9A4FF", "#5FD39A", "#F0A15A", "#F08A7A"]
    for i, c in enumerate(colours):
        tx, ty = 204 + (i % 2) * 56, 204 + (i // 2) * 56
        tiles.append(f'<rect x="{tx}" y="{ty}" width="48" height="48" rx="12" fill="{c}"/>')
    write(
        ROOT / "assets" / "app-icon" / "artcraft-launcher.svg",
        '<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">\n'
        "  <!-- Gradespace Suite: the Gradespace ring on Gradespace blue, with the four apps inside it. -->\n"
        '  <defs>\n    <linearGradient id="n" x1="0" y1="0" x2="1" y2="1">\n'
        '      <stop offset="0" stop-color="#2D22E0"/>\n      <stop offset="1" stop-color="#140E7A"/>\n'
        "    </linearGradient>\n  </defs>\n"
        '  <rect x="0" y="0" width="512" height="512" rx="112" fill="url(#n)"/>\n'
        f"  {mark('#FFFFFF', '#C9C6FF')}\n  " + "\n  ".join(tiles) + "\n</svg>\n",
    )
    print(f"wordmark aspect (width / height): {width / height:.4f}")


main()
