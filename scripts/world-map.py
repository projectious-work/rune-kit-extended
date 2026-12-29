#!/usr/bin/env python3
"""Makes the world map of the feature `maps`: src/model/map/world.bin and src/model/map/countries.rs.

usage: python3 -I scripts/world-map.py <ne_50m_admin_0_countries.zip>

The source is Natural Earth 5.1.1, "Admin 0 - Countries" at 1:50m, which is in the public domain:
https://naturalearth.s3.amazonaws.com/50m_cultural/ne_50m_admin_0_countries.zip

The borders are those of Natural Earth, which draws who controls a place. This script changes no
border. It leaves out islands too small to see, unless a country has nothing else, and points that
lie closer than TOLERANCE to the line between their neighbours. Two neighbours keep sharing their
border, because each shared line is found first and made simpler once.

Format of world.bin, all numbers as LEB128, signed ones zigzag:
  lines: count, then for each its number of points and the steps between them, in 1/100 degree;
  countries, in the order of countries.rs: number of polygons, for each its number of rings, for
  each its number of lines, for each 2 * line, plus 1 where it runs backwards.
"""
import math
import struct
import sys
import zipfile
from pathlib import Path

# In degrees, as wide as at the equator.
TOLERANCE = 0.05
LEAST_AREA = 0.02
GRID = 100

# Places without a code of their own in ISO 3166-1. XK is in common use for Kosovo; the identities of the
# others say their names.
UNNUMBERED = {
    "Kosovo": ("XK", "XKX"),
    "Somaliland": ("x-somaliland", ""),
    "N. Cyprus": ("x-northern-cyprus", ""),
    "Siachen Glacier": ("x-siachen-glacier", ""),
    "Indian Ocean Ter.": ("x-indian-ocean-territories", ""),
    "Ashmore and Cartier Is.": ("x-ashmore-and-cartier", ""),
}
# Shorter or more usual names than those of the source, in English and in German.
NAMES = {
    "CN": ("China", "China"), "US": ("United States", None), "BS": ("Bahamas", None),
    "GM": ("Gambia", None), "CZ": ("Czechia", None), "CD": ("DR Congo", "DR Kongo"),
    "FM": ("Micronesia", "Mikronesien"), "TL": ("Timor-Leste", None),
    "x-northern-cyprus": ("Northern Cyprus", "Nordzypern"),
}


def table(data):
    """The rows of a dBASE file."""
    count, start, width = struct.unpack("<IHH", data[4:12])
    fields, at, place = [], 32, 1
    while data[at] != 13:
        name = data[at : at + 11].split(b"\0")[0].decode()
        fields.append((name, place, data[at + 16]))
        place += data[at + 16]
        at += 32
    for i in range(count):
        row = data[start + i * width : start + (i + 1) * width]
        yield {n: row[p : p + w].decode("utf-8").strip(" \0") for n, p, w in fields}


def shapes(data):
    """The rings of each record of a shapefile, without the repeated last point."""
    at = 100
    while at < len(data):
        size = struct.unpack(">i", data[at + 4 : at + 8])[0] * 2
        body = data[at + 8 : at + 8 + size]
        parts, points = struct.unpack("<ii", body[36:44])
        starts = [*struct.unpack(f"<{parts}i", body[44 : 44 + 4 * parts]), points]
        flat = struct.unpack(f"<{2 * points}d", body[44 + 4 * parts : 44 + 4 * parts + 16 * points])
        # Neighbours differ in the last digits here and there.
        all_points = [(round(x, 6), round(y, 6)) for x, y in zip(flat[::2], flat[1::2])]
        yield [all_points[a : b - 1] for a, b in zip(starts, starts[1:])]
        at += 8 + size


def turn(ring):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))


def inside(ring, point):
    x, y = point
    odd = False
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax:
            odd = not odd
    return odd


def grouped(rings):
    """Polygons, each an outer ring, which runs clockwise, and its holes."""
    polygons = [[r] for r in rings if turn(r) < 0]
    for hole in (r for r in rings if turn(r) >= 0):
        home = [p for p in polygons if inside(p[0], hole[0]) or inside(p[0], hole[len(hole) // 2])]
        min(home, key=lambda p: abs(turn(p[0]))).append(hole)
    return polygons


def shared_lines(rings):
    """Cuts rings where lines meet. Returns the lines and, for each ring, their numbers; `~n` is line `n`
    backwards."""
    beside, meets = {}, set()
    for ring in rings:
        for before, point, after in zip(ring[-1:] + ring[:-1], ring, ring[1:] + ring[:1]):
            both = frozenset((before, after))
            if beside.setdefault(point, both) != both:
                meets.add(point)
    lines, numbers, out = [], {}, []
    for ring in rings:
        cuts = [i for i, p in enumerate(ring) if p in meets]
        # A ring that meets no other begins at the same point in both countries that share it.
        first = cuts[0] if cuts else ring.index(min(ring))
        ring = ring[first:] + ring[:first]
        cuts = [i - first for i in cuts] or [0]
        found = []
        for a, b in zip(cuts, cuts[1:] + [len(ring)]):
            line = tuple((ring + ring[:1])[a : b + 1])
            if line in numbers:
                found.append(numbers[line])
            elif line[::-1] in numbers:
                found.append(~numbers[line[::-1]])
            else:
                numbers[line] = len(lines)
                found.append(len(lines))
                lines.append(list(line))
        out.append(found)
    return lines, out


def simpler(points):
    """Douglas and Peucker, without recursion; the ends stay."""
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    todo = [(0, len(points) - 1)]
    while todo:
        a, b = todo.pop()
        if b - a < 2:
            continue
        (ax, ay), (bx, by) = points[a], points[b]
        flat = math.cos(math.radians((ay + by) / 2)) ** 0.5
        dx, dy = (bx - ax) * flat, by - ay
        length = math.hypot(dx, dy)
        far, at = 0.0, a
        for i in range(a + 1, b):
            px, py = (points[i][0] - ax) * flat, points[i][1] - ay
            gap = math.hypot(px, py) if length == 0 else abs(px * dy - py * dx) / length
            if gap > far:
                far, at = gap, i
        if far > TOLERANCE:
            keep[at] = True
            todo += [(a, at), (at, b)]
    return [p for p, k in zip(points, keep) if k]


def area(ring):
    turned = ring[1:] + ring[:1]
    flat = math.cos(math.radians(sum(p[1] for p in ring) / len(ring)))
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, turned))) / 2 * flat


def number(out, value):
    while True:
        byte = value & 0x7F
        value >>= 7
        out.append(byte | (0x80 if value else 0))
        if not value:
            return


def signed(out, value):
    number(out, value << 1 if value >= 0 else (-value << 1) - 1)


def text(value):
    return value.replace("\\", "\\\\").replace('"', '\\"')


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    with zipfile.ZipFile(sys.argv[1]) as source:
        rows = list(table(source.read("ne_50m_admin_0_countries.dbf")))
        polygons = [grouped(r) for r in shapes(source.read("ne_50m_admin_0_countries.shp"))]
    lines, found = shared_lines([r for country in polygons for p in country for r in p])
    found = iter(found)
    cut = [[[next(found) for _ in p] for p in country] for country in polygons]
    simple = []
    for points in lines:
        short = simpler(points)
        if points[0] == points[-1] and len(short) < 5:
            # A small island stays an area.
            short = points[:-1][:: max(1, (len(points) - 1) // 6)] + [points[-1]]
        simple.append(short)

    def ring(numbers, source):
        out = []
        for a in numbers:
            line = source[a] if a >= 0 else source[~a][::-1]
            out += line[:-1]
        return out

    countries = []
    for row, shape in zip(rows, cut, strict=True):
        name = row["NAME"]
        if name in UNNUMBERED:
            (two, three), code = UNNUMBERED[name], ""
        else:
            two, three, code = (row[k] for k in ("ISO_A2_EH", "ISO_A3_EH", "ISO_N3_EH"))
            assert len(two) == 2 and len(three) == 3 and len(code) == 3, name
        english, german = NAMES.get(two, (None, None))
        titles = (english or row["NAME_EN"], german or row["NAME_DE"])
        sized = sorted(((area(ring(p[0], lines)), p) for p in shape), key=lambda s: -s[0])
        kept = [p for i, (size, p) in enumerate(sized) if i == 0 or size >= LEAST_AREA]
        for numbers in (r for p in kept for r in p):
            if len(ring(numbers, simple)) < 4:
                # A country as small as a town keeps its lines as they are.
                for a in numbers:
                    at = a if a >= 0 else ~a
                    simple[at] = lines[at]
        countries.append((two, three, code, *titles, kept))
    countries.sort(key=lambda c: (c[0].startswith("x-"), c[0]))
    assert len({c[0] for c in countries}) == len(countries)

    used = sorted({a if a >= 0 else ~a for c in countries for p in c[-1] for r in p for a in r})
    place = {a: i for i, a in enumerate(used)}
    out = bytearray()
    number(out, len(used))
    total = 0
    for a in used:
        cells = []
        for lon, lat in simple[a]:
            cell = (round(lon * GRID), round(lat * GRID))
            if not cells or cells[-1] != cell or len(simple[a]) < 5:
                cells.append(cell)
        total += len(cells)
        number(out, len(cells))
        x = y = 0
        for cx, cy in cells:
            signed(out, cx - x)
            signed(out, cy - y)
            x, y = cx, cy
    for *_, shape in countries:
        number(out, len(shape))
        for polygon in shape:
            number(out, len(polygon))
            for numbers in polygon:
                number(out, len(numbers))
                for a in numbers:
                    number(out, 2 * place[a] if a >= 0 else 2 * place[~a] + 1)
    folder = Path(__file__).resolve().parent.parent / "src/model/map"
    (folder / "world.bin").write_bytes(out)
    rows = "".join(
        "    [" + ", ".join(f'"{text(word)}"' for word in country[:-1]) + "],\n" for country in countries
    )
    (folder / "countries.rs").write_text(
        "//! The countries of `world.bin` in its order. Made by `scripts/world-map.py`; do not edit.\n\n"
        "/// ISO 3166-1 codes of two and three letters and of three digits, empty where there is none,\n"
        "/// and the names in English and German.\n"
        "pub(super) const COUNTRIES: &[[&str; 5]] = &[\n" + rows + "];\n",
        encoding="utf-8",
    )
    print(f"{len(countries)} countries, {len(used)} lines, {total} points, {len(out)} bytes")


main()
