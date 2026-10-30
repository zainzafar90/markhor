#!/usr/bin/env python3
"""Traces the goat art into a filled outline and a dither mark.

Usage: trace-logo.py <art.png> <out-dir> [field-goat-art.ts]
The art is one goat on black, about 386 px square.
"""
import sys
from collections import deque
from pathlib import Path

from PIL import Image, ImageFilter

from goat_grid import goat_module, goat_rows

MASK_LEVEL = 44
CLOSE_SIZE = 13
DITHER_COLS = 132
GOAT_COLS = 60
DITHER_GAMMA = 0.95
DITHER_FLOOR = 0.1
SIMPLIFY = 1.8
ROUND_RADIUS = 3
BAYER = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
]


def solid(gray):
    """Closes dark facets, so only the real background stays outside."""
    bright = gray.point(lambda v: 255 if v >= MASK_LEVEL else 0)
    closed = bright.filter(ImageFilter.MaxFilter(CLOSE_SIZE))
    w, h = closed.size
    px = closed.load()
    outside = Image.new("L", closed.size, 0)
    out = outside.load()
    queue = deque((x, y) for x in range(w) for y in (0, h - 1))
    queue.extend((x, y) for y in range(h) for x in (0, w - 1))

    while queue:
        x, y = queue.popleft()
        if not (0 <= x < w and 0 <= y < h) or out[x, y] or px[x, y]:
            continue
        out[x, y] = 255
        queue.extend(((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))

    shape = outside.point(lambda v: 0 if v else 255).filter(ImageFilter.MinFilter(CLOSE_SIZE))
    shape = shape.filter(ImageFilter.GaussianBlur(ROUND_RADIUS)).point(lambda v: 255 if v > 127 else 0)
    held = shape.load()

    return [[held[x, y] > 0 for x in range(w)] for y in range(h)]


def largest(mask):
    """Drops stray specks of glow."""
    h, w = len(mask), len(mask[0])
    seen = set()
    best = set()

    for sy in range(h):
        for sx in range(w):
            if not mask[sy][sx] or (sx, sy) in seen:
                continue
            part, stack = set(), [(sx, sy)]
            while stack:
                x, y = stack.pop()
                if (x, y) in part or not (0 <= x < w and 0 <= y < h) or not mask[y][x]:
                    continue
                part.add((x, y))
                stack.extend(((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))
            seen |= part
            best = part if len(part) > len(best) else best

    return best


def outline(part):
    """Walks the outer edge of the shape, clockwise."""
    edges = {}
    for x, y in part:
        for here, there, side in (
            ((x, y), (x + 1, y), (x, y - 1)),
            ((x + 1, y), (x + 1, y + 1), (x + 1, y)),
            ((x + 1, y + 1), (x, y + 1), (x, y + 1)),
            ((x, y + 1), (x, y), (x - 1, y)),
        ):
            if side not in part:
                edges.setdefault(here, []).append(there)

    start = min(edges)
    path, point = [start], edges[start].pop()
    while point != start:
        path.append(point)
        point = edges[point].pop()

    return path


def simplify(points, tolerance):
    """Douglas-Peucker; facets stay straight."""
    if len(points) < 3:
        return points
    (ax, ay), (bx, by) = points[0], points[-1]
    length = max(((bx - ax) ** 2 + (by - ay) ** 2) ** 0.5, 1e-9)
    far, index = 0.0, 0

    for i, (px, py) in enumerate(points[1:-1], 1):
        gap = abs((bx - ax) * (ay - py) - (ax - px) * (by - ay)) / length
        if gap > far:
            far, index = gap, i

    if far <= tolerance:
        return [points[0], points[-1]]

    return simplify(points[: index + 1], tolerance)[:-1] + simplify(points[index:], tolerance)


def outline_svg(path, box):
    x0, y0, x1, y1 = box
    side = max(x1 - x0, y1 - y0)
    ox, oy = (side - (x1 - x0)) / 2 - x0, (side - (y1 - y0)) / 2 - y0
    head, *rest = [f"{x + ox:.1f} {y + oy:.1f}" for x, y in path]
    d = f"M{head}L" + " ".join(rest) + "Z"

    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}"><path fill="currentColor" d="{d}"/></svg>\n'


def shade(value, lo, hi):
    level = (value - lo) / max(hi - lo, 1)

    return DITHER_FLOOR + (1 - DITHER_FLOOR) * level**DITHER_GAMMA


def dither_svg(gray, part, box):
    x0, y0, x1, y1 = box
    side = max(x1 - x0, y1 - y0)
    cell = side / DITHER_COLS
    ox, oy = x0 - (side - (x1 - x0)) / 2, y0 - (side - (y1 - y0)) / 2
    runs, px = [], gray.load()
    lo, hi = gray.getextrema()

    for row in range(DITHER_COLS):
        start = None
        for col in range(DITHER_COLS + 1):
            x, y = int(ox + (col + 0.5) * cell), int(oy + (row + 0.5) * cell)
            inside = col < DITHER_COLS and (x, y) in part
            value = shade(px[x, y], lo, hi) if inside else 0
            on = value > (BAYER[row % 8][col % 8] + 0.5) / 64
            if on and start is None:
                start = col
            if not on and start is not None:
                runs.append(f"M{start} {row}h{col - start}v1h-{col - start}z")
                start = None

    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {DITHER_COLS} {DITHER_COLS}" '
        f'shape-rendering="crispEdges"><path fill="currentColor" d="{"".join(runs)}"/></svg>\n'
    )


def main():
    art, out = Path(sys.argv[1]), Path(sys.argv[2])
    gray = Image.open(art).convert("L")
    part = largest(solid(gray))
    xs, ys = [x for x, _ in part], [y for _, y in part]
    box = (min(xs), min(ys), max(xs) + 1, max(ys) + 1)
    path = simplify(outline(part), SIMPLIFY)

    (out / "markhor-outline.svg").write_text(outline_svg(path, box))
    (out / "markhor-dither.svg").write_text(dither_svg(gray, part, box))
    if len(sys.argv) > 3:
        Path(sys.argv[3]).write_text(goat_module(goat_rows(gray, part, box, GOAT_COLS)))
    print(f"box {box}, {len(path)} outline points")


if __name__ == "__main__":
    sys.setrecursionlimit(20000)
    main()
