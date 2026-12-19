#!/usr/bin/env python3
"""Render Gradespace Suite's icons from their SVG sources.

  python3 scripts/gs-icons.py          (needs Pillow, Google Chrome and cargo, for `cargo xtask icns`)

Sources: assets/app-icon/artcraft-launcher.svg (the app icon) and assets/logo-parts/a.svg (the
Gradespace mark), both written by scripts/gs-logo.py. The outputs are committed, so builds need
none of these tools. File names keep upstream's (artcraft-launcher.*) where build scripts and
packaging look for them; the Linux icon theme files are named by our app id, com.gradespace.suite.

Outputs:
- assets/app-icon/artcraft-launcher-1024.png, .ico, .icns, and hicolor/<size>/apps/com.gradespace.suite.png
- assets/brand/gradespace-mark-64.png         the tray icon on Windows and Linux (blue mark)
- assets/brand/gradespace-mark-black-44.png   the macOS menu-bar template image (black mark)
- assets/brand/gradespace-mark.svg            the blue mark, for dialogs
- assets/brand/gradespace-suite-wordmark-white.png  the white wordmark, 108 px high, for the Windows installer's art
"""
import re
import os, pathlib, shutil, subprocess, sys, tempfile
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
ICON = ROOT / "assets" / "app-icon"
BRAND = ROOT / "assets" / "brand"
ID = "com.gradespace.suite"
CHROME = os.environ.get("CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")


def render(svg, out, size, height=None):
    """`svg` drawn to fill a transparent `size` × `height` PNG (square unless `height` is given)."""
    height = height or size
    with tempfile.TemporaryDirectory() as tmp:
        page = pathlib.Path(tmp) / "icon.html"
        svg = svg.replace("<svg ", f'<svg style="display:block;width:{size}px;height:{height}px" ', 1)
        page.write_text(f"<!doctype html><html><body style='margin:0;background:transparent'>{svg}</body></html>")
        subprocess.run(
            [CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
             "--default-background-color=00000000", f"--window-size={size},{height}", f"--screenshot={out}", page.as_uri()],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
    return Image.open(out).convert("RGBA")


def main():
    svg = (ICON / "artcraft-launcher.svg").read_text()
    # macOS icons sit on Apple's grid: an 824/1024 body with a transparent margin.
    mac_svg = svg.replace('viewBox="0 0 512 512"', 'viewBox="-62.136 -62.136 636.272 636.272"')
    assert mac_svg != svg
    mark = (ROOT / "assets" / "logo-parts" / "a.svg").read_text()
    BRAND.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        tile = render(svg, tmp / "tile.png", 1024)
        mac = render(mac_svg, tmp / "mac.png", 1024)
        size = lambda im, s: im.resize((s, s), Image.LANCZOS)
        tile.save(ICON / "artcraft-launcher-1024.png", optimize=True)
        old = list((ICON / "hicolor").glob("*/apps/*"))
        for f in old:
            f.unlink()
        for s in (16, 24, 32, 48, 64, 128, 256, 512):
            d = ICON / "hicolor" / f"{s}x{s}" / "apps"
            d.mkdir(parents=True, exist_ok=True)
            size(tile, s).save(d / f"{ID}.png", optimize=True)
        (ICON / "hicolor" / "scalable" / "apps").mkdir(parents=True, exist_ok=True)
        shutil.copy(ICON / "artcraft-launcher.svg", ICON / "hicolor" / "scalable" / "apps" / f"{ID}.svg")
        tile.save(ICON / "artcraft-launcher.ico", sizes=[(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
        # The repo's own packer writes the legacy 16 and 32 px masks macOS still reads (xtask/src/icns.rs).
        pngs = []
        for s in (16, 32, 64, 128, 256, 512, 1024):
            out = tmp / f"mac-{s}.png"
            size(mac, s).save(out)
            pngs.append(str(out))
        subprocess.run(["cargo", "xtask", "icns", str(ICON / "artcraft-launcher.icns"), *pngs], check=True, cwd=ROOT)
        blue = mark.replace("#ffffff", "#241AD0")
        (BRAND / "gradespace-mark.svg").write_text(blue)
        size(render(blue, tmp / "blue.png", 512), 64).save(BRAND / "gradespace-mark-64.png", optimize=True)
        size(render(mark.replace("#ffffff", "#000000"), tmp / "black.png", 512), 44).save(BRAND / "gradespace-mark-black-44.png", optimize=True)
        # The wordmark: the mark and the letters share one view box, so one SVG holds both.
        parts = ROOT / "assets" / "logo-parts"
        letters = (parts / "wordmark-letters.svg").read_text()
        mark_part = re.search(r"<g .*</g>", (parts / "wordmark-a.svg").read_text(), re.S).group(0)
        _, _, w, h = map(float, re.search(r'viewBox="([^"]+)"', letters).group(1).split())
        wordmark = letters.replace("</svg>", mark_part + "</svg>")
        width = round(108 * w / h)
        render(wordmark, BRAND / "gradespace-suite-wordmark-white.png", width, 108)
    print("icons written to", ICON, "and", BRAND)


if __name__ == "__main__":
    sys.exit(main())
