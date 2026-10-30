"""Regenerates every Markhor icon. Run from the repo root: python3 tools/brand/make-icons.py"""

import re
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
BRAND = ROOT / "tools/brand"
INK, TEAL = (11, 10, 11), (92, 224, 192)
SS = 4


def horn_polygons():
    svg = (BRAND / "markhor-horns.svg").read_text()
    d = re.search(r' d="([^"]+)"', svg).group(1)
    polys = []
    for sub in d.split("M")[1:]:
        nums = [float(n) for n in re.findall(r"-?\d+\.?\d*", sub)]
        polys.append(list(zip(nums[0::2], nums[1::2])))
    return polys


def horn_mask(size, height, cx, cy):
    """horn alpha at size px, drawn at 4x; height is the mark's height in px"""
    big, scale = size * SS, height * SS / 64
    mask = Image.new("L", (big, big), 0)
    draw = ImageDraw.Draw(mask)
    for poly in horn_polygons():
        draw.polygon([((x - 32) * scale + cx * SS, (y - 32) * scale + cy * SS) for x, y in poly], fill=255)
    return mask


def down(img, size):
    return img.resize((size, size), Image.LANCZOS)


def rounded_alpha(size, radius_frac):
    big = size * SS
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, big - 1, big - 1), int(big * radius_frac), fill=255)
    return down(mask, size)


def horn_icon(size, mark_frac=0.62):
    base = Image.new("RGB", (size, size), INK)
    ink = down(horn_mask(size, size * mark_frac, size / 2, size / 2), size)
    base.paste(Image.new("RGB", (size, size), TEAL), mask=ink)
    return base


GOAT_BOX = (480, 60, 1400, 960)


def goat_layer(size, frac):
    """the goat on #0B0A0B; its near-black backdrop is keyed out"""
    goat = Image.open(BRAND / "goat-hero.png").convert("RGB").crop(GOAT_BOX)
    side = int(size * frac)
    goat = goat.resize((side, round(side * goat.height / goat.width)), Image.LANCZOS)
    peak = ImageChops.lighter(ImageChops.lighter(*goat.split()[:2]), goat.split()[2])
    key = peak.point(lambda v: max(0, min(255, (v - 26) * 8)))
    base = Image.new("RGB", (size, size), INK)
    base.paste(goat, ((size - goat.width) // 2, (size - goat.height) // 2), key)
    return base


def app_icon(size, shape="square", frac=0.86):
    """<=64 px: horn mark; larger: goat. shape square is full bleed"""
    base = horn_icon(size) if size <= 64 else goat_layer(size, frac)
    if shape == "square":
        return base
    out = base.convert("RGBA")
    out.putalpha(rounded_alpha(size, 0.225))
    return out


def template(name, size=44):
    """black on clear for the macOS menu bar; state is the extra shape"""
    big, plain = size * SS, name == "plain"
    cx, cy = (22, 22) if plain else (18, 26)
    mark = horn_mask(size, 36 if plain else 32, cx, cy)
    draw = ImageDraw.Draw(mark)
    if name == "needs-you":
        draw.ellipse([(35 - 8) * SS, (9 - 8) * SS, (35 + 8) * SS, (9 + 8) * SS], fill=0)
        draw.ellipse([(35 - 5.5) * SS, (9 - 5.5) * SS, (35 + 5.5) * SS, (9 + 5.5) * SS], fill=255)
    if name == "offline":
        draw.line([(7 * SS, 39 * SS), (37 * SS, 5 * SS)], fill=0, width=7 * SS)
        draw.line([(7 * SS, 39 * SS), (37 * SS, 5 * SS)], fill=255, width=3 * SS)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.putalpha(down(mark, size))
    return out


def svg_text(attention):
    d = re.search(r' d="([^"]+)"', (BRAND / "markhor-horns.svg").read_text()).group(1)
    dot = ""
    if attention:
        dot = '<circle cx="50" cy="14" r="13" fill="#f2b04a" stroke="#0b0a0b" stroke-width="4"/>'
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
        '<rect width="64" height="64" rx="14" fill="#0b0a0b"/>'
        f'<path transform="translate(11.2 11.2) scale(.65)" fill="#5ce0c0" d="{d}"/>{dot}</svg>\n'
    )


def android_foreground():
    scale, shift = 0.85, 54 - 32 * 0.85
    paths = []
    for poly in horn_polygons():
        pts = " L".join(f"{x:.2f},{y:.2f}" for x, y in poly)
        paths.append(f"M{pts} Z")
    data = " ".join(paths)
    return (
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="108dp" android:height="108dp"\n'
        '    android:viewportWidth="108" android:viewportHeight="108">\n'
        f'    <group android:scaleX="{scale}" android:scaleY="{scale}"\n'
        f'        android:translateX="{shift:.2f}" android:translateY="{shift:.2f}">\n'
        f'        <path android:fillColor="#5CE0C0" android:pathData="{data}" />\n'
        "    </group>\n</vector>\n"
    )


ADAPTIVE = (
    '<?xml version="1.0" encoding="utf-8"?>\n'
    '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
    '    <background android:drawable="@color/ic_launcher_background" />\n'
    '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
    "</adaptive-icon>\n"
)


def write_android():
    res = ROOT / "apps/android/app/src/main/res"
    (res / "mipmap-anydpi-v26").mkdir(parents=True, exist_ok=True)
    (res / "drawable/ic_launcher_foreground.xml").write_text(android_foreground())
    for name in ("ic_launcher", "ic_launcher_round"):
        (res / f"mipmap-anydpi-v26/{name}.xml").write_text(ADAPTIVE)


def write_ios():
    sets = ROOT / "apps/ios/Markhor/Design/AppIcon.xcassets/AppIcon.appiconset"
    sets.mkdir(parents=True, exist_ok=True)
    app_icon(1024).save(sets / "icon-1024.png")
    (sets / "Contents.json").write_text(
        '{\n  "images": [{ "filename": "icon-1024.png", "idiom": "universal", '
        '"platform": "ios", "size": "1024x1024" }],\n  "info": { "author": "xcode", "version": 1 }\n}\n'
    )
    (sets.parent / "Contents.json").write_text('{"info": {"author": "xcode", "version": 1}}\n')


def main():
    web, desk = ROOT / "apps/web/public", ROOT / "apps/desktop/src-tauri/icons"
    (web / "favicon.svg").write_text(svg_text(False))
    (web / "favicon-attention.svg").write_text(svg_text(True))
    app_icon(180).save(web / "apple-touch-icon.png")
    app_icon(192, "round").save(web / "icon-192.png")
    app_icon(512, "round").save(web / "icon-512.png")
    app_icon(512, "square", 0.76).save(web / "icon-maskable-512.png")
    app_icon(512, "round").save(desk / "icon.png")
    for name in ("plain", "offline", "needs-you"):
        template(name).save(desk / f"tray-{name}.png")
    write_ios()
    write_android()


if __name__ == "__main__":
    main()
