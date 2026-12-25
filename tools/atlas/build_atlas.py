"""Builds the world atlas assets served from public/atlas/.

    relief.webp     2048x1024 equirectangular elevation, 8-bit grey (0 = sea level or below,
                    1..255 = sqrt-scaled up to 6500 m). Source: Copernicus DEM GLO-90.
    countries.json  simplified country outlines with English and French names and a label point.
                    Source: Natural Earth 1:50m admin-0 countries (public domain).
    rivers.json     the major rivers as simplified lines.
    us-relief.webp  the lower 48's hillshade and elevation in the American board's projection.
                    Source: Natural Earth 1:50m rivers and lake centerlines (public domain).

Only the smallest overview (300x300) of each 1-degree Copernicus tile is read, over HTTP, so a
full run downloads roughly 3-5 GB once. Each tile's result is cached, so a stopped run resumes.

Needs: rasterio, numpy, pillow, shapely. Run it from a virtualenv, for example:

    uv venv .geo && uv pip install --python .geo rasterio numpy pillow shapely
    .geo/Scripts/python tools/atlas/build_atlas.py --ne ne_50m_admin_0_countries.geojson \
        --cache .atlas-cache --out public/atlas

Pass --box SOUTH NORTH WEST EAST to try the relief on a small region first.
"""

import argparse
import json
import os
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed

import numpy as np

BUCKET = "https://copernicus-dem-90m.s3.amazonaws.com"
CELL = 16  # samples per degree before the final resize
W, H = 2048, 1024
TOP_M = 6500.0


def tile_box(name):
    """Copernicus_DSM_COG_30_N45_00_E006_00_DEM -> (south, west): the tile spans one degree up and right."""
    parts = name.split("_")
    lat = int(parts[4][1:]) * (1 if parts[4][0] == "N" else -1)
    lon = int(parts[6][1:]) * (1 if parts[6][0] == "E" else -1)
    return lat, lon


def read_tile(name, cache):
    path = os.path.join(cache, name + ".npy")
    if os.path.exists(path):
        return name, np.load(path)
    import rasterio
    from rasterio.enums import Resampling

    url = f"/vsicurl/{BUCKET}/{name}/{name}.tif"
    env = dict(
        GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR",
        CPL_VSIL_CURL_ALLOWED_EXTENSIONS=".tif",
        GDAL_HTTP_MAX_RETRY="4",
        GDAL_HTTP_RETRY_DELAY="2",
        VSI_CACHE="FALSE",
    )
    for attempt in range(4):
        try:
            with rasterio.Env(**env), rasterio.open(url) as ds:
                a = ds.read(1, out_shape=(CELL, CELL), resampling=Resampling.average, masked=True)
                a = np.ma.filled(a.astype(np.float32), 0.0)
            break
        except Exception as e:  # network hiccup: retry, then give up on this tile
            if attempt == 3:
                print("skip", name, e, file=sys.stderr)
                return name, None
            time.sleep(2 + attempt * 3)
    np.save(path, a.astype(np.float16))
    return name, a


def build_relief(tiles, cache, out, workers):
    os.makedirs(cache, exist_ok=True)
    grid = np.zeros((180 * CELL, 360 * CELL), dtype=np.float32)
    done = 0
    start = time.time()
    with ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(read_tile, t, cache) for t in tiles]
        for f in as_completed(futures):
            name, a = f.result()
            done += 1
            if a is not None:
                lat, lon = tile_box(name)
                r = (90 - (lat + 1)) * CELL
                c = (lon + 180) * CELL
                grid[r : r + CELL, c : c + CELL] = a
            if done % 250 == 0 or done == len(tiles):
                rate = done / max(time.time() - start, 1e-3)
                left = (len(tiles) - done) / max(rate, 1e-3)
                print(f"{done}/{len(tiles)} tiles, about {left / 60:.0f} min left", flush=True)

    from PIL import Image

    small = np.asarray(Image.fromarray(grid, mode="F").resize((W, H), Image.BOX))
    v = np.where(small > 0, 1 + 254 * np.sqrt(np.clip(small, 0, TOP_M) / TOP_M), 0)
    Image.fromarray(v.round().astype(np.uint8), mode="L").convert("RGB").save(os.path.join(out, "relief.webp"), quality=88, method=6)
    print("wrote", os.path.join(out, "relief.webp"))


# The American board's projection: us-atlas "states-albers-10m", that is d3.geoAlbersUsa()
# scaled 1300 and translated to [487.5, 305]. Its lower-48 part is a conic equal-area
# projection, parallels 29.5 and 45.5, rotated 96 degrees, centred on (-0.6, 38.7).
US_W, US_H = 975, 610
US_SCALE = 1.5  # the turf canvas in public/js/turf.js is the board at 1.5 pixels per unit
US_K, US_TX, US_TY = 1300.0, 487.5, 305.0


def albers_usa_invert(x, y):
    """Board coordinates -> (lon, lat) in degrees, for the lower 48 states."""
    p0, p1 = np.radians(29.5), np.radians(45.5)
    n = (np.sin(p0) + np.sin(p1)) / 2
    c = 1 + np.sin(p0) * (2 * n - np.sin(p0))
    r0 = np.sqrt(c) / n

    def fwd(lam, phi):
        r = np.sqrt(c - 2 * n * np.sin(phi)) / n
        return r * np.sin(lam * n), r0 - r * np.cos(lam * n)

    cx, cy = fwd(np.radians(-0.6), np.radians(38.7))
    px = (x - US_TX) / US_K + cx
    py = -(y - US_TY) / US_K + cy
    r0y = r0 - py
    lam = np.arctan2(px, np.abs(r0y)) * np.sign(r0y)
    phi = np.arcsin(np.clip((c - (px * px + r0y * r0y) * n * n) / (2 * n), -1, 1))
    return np.degrees(lam / n) - 96.0, np.degrees(phi)


def build_us_relief(cache, out):
    """public/atlas/us-relief.webp: the lower 48's relief drawn in the board's own projection,
    pixel for pixel with the turf canvas. Red = hillshade (128 is flat ground lit from the
    north-west), green = elevation (sqrt-scaled to 4400 m). Reads only cached tiles."""
    from PIL import Image

    south, north, west, east = 22, 52, -128, -64
    grid = np.zeros(((north - south) * CELL, (east - west) * CELL), dtype=np.float32)
    found = 0
    for lat in range(south, north):
        for lon in range(west, east):
            name = "Copernicus_DSM_COG_30_{}{:02d}_00_{}{:03d}_00_DEM".format(
                "N" if lat >= 0 else "S", abs(lat), "E" if lon >= 0 else "W", abs(lon)
            )
            path = os.path.join(cache, name + ".npy")
            if not os.path.exists(path):
                continue
            r = (north - (lat + 1)) * CELL
            c = (lon - west) * CELL
            grid[r : r + CELL, c : c + CELL] = np.load(path).astype(np.float32)
            found += 1
    print(found, "cached tiles over the United States")

    w, h = int(US_W * US_SCALE + 0.5), int(US_H * US_SCALE + 0.5)  # as Math.round in turf.js
    ys, xs = np.mgrid[0:h, 0:w].astype(np.float64)
    lon, lat = albers_usa_invert((xs + 0.5) / US_SCALE, (ys + 0.5) / US_SCALE)
    # Bilinear sample of the degree grid.
    gx = np.clip((lon - west) * CELL - 0.5, 0, grid.shape[1] - 1.001)
    gy = np.clip((north - lat) * CELL - 0.5, 0, grid.shape[0] - 1.001)
    x0, y0 = gx.astype(int), gy.astype(int)
    fx, fy = gx - x0, gy - y0
    z = (
        grid[y0, x0] * (1 - fx) * (1 - fy)
        + grid[y0, x0 + 1] * fx * (1 - fy)
        + grid[y0 + 1, x0] * (1 - fx) * fy
        + grid[y0 + 1, x0 + 1] * fx * fy
    )
    z = np.maximum(z, 0)
    # Hillshade: one board pixel is about 6371 km / 1300 / 1.5 across; relief exaggerated.
    px_m = 6371000.0 / US_K / US_SCALE
    dzdy, dzdx = np.gradient(z * 9.0, px_m)
    slope = np.arctan(np.hypot(dzdx, dzdy))
    aspect = np.arctan2(-dzdx, dzdy)
    az, alt = np.radians(315.0), np.radians(42.0)
    shade = np.sin(alt) * np.cos(slope) + np.cos(alt) * np.sin(slope) * np.cos(az - aspect - np.pi / 2)
    flat = np.sin(alt)
    red = np.clip(128 + (shade - flat) * 260, 0, 255)
    green = 255 * np.sqrt(np.clip(z, 0, 4400) / 4400)
    rgb = np.stack([red, green, np.zeros_like(red)], axis=-1).round().astype(np.uint8)
    path = os.path.join(out, "us-relief.webp")
    Image.fromarray(rgb, mode="RGB").save(path, quality=88, method=6)
    print("wrote", path, f"{w}x{h}")


def build_countries(ne_path, out):
    from shapely.geometry import shape

    with open(ne_path, encoding="utf-8") as f:
        fc = json.load(f)
    rows = []
    for feat in fc["features"]:
        p = feat["properties"]
        geom = shape(feat["geometry"]).simplify(0.06, preserve_topology=True)
        if geom.is_empty:
            continue
        polys = []
        for poly in getattr(geom, "geoms", [geom]):
            if poly.area < 0.02:  # drop specks smaller than a pixel at world scale
                continue
            rings = [poly.exterior, *poly.interiors]
            polys.append([[round(v, 2) for xy in r.coords for v in xy] for r in rings])
        if not polys:
            continue
        minx, miny, maxx, maxy = geom.bounds
        # Where the name goes: inside the biggest landmass, and how important the name is.
        big = max(getattr(geom, "geoms", [geom]), key=lambda g: g.area)
        spot = big.representative_point()
        rows.append(
            {
                "id": p.get("ADM0_A3") or p.get("ISO_A3"),
                "en": p.get("NAME_EN") or p.get("NAME"),
                "fr": p.get("NAME_FR") or p.get("NAME"),
                "box": [round(minx, 2), round(miny, 2), round(maxx, 2), round(maxy, 2)],
                "label": [round(spot.x, 2), round(spot.y, 2)],
                "rank": int(p.get("LABELRANK") or 9),
                "polys": polys,
            }
        )
    rows.sort(key=lambda r: r["id"])
    path = os.path.join(out, "countries.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(rows, f, ensure_ascii=False, separators=(",", ":"))
    print("wrote", path, len(rows), "countries", os.path.getsize(path) // 1024, "KB")


def build_rivers(path, out):
    from shapely.geometry import shape

    with open(path, encoding="utf-8") as f:
        fc = json.load(f)
    lines = []
    for feat in fc["features"]:
        p = feat["properties"]
        rank = int(p.get("scalerank") or 9)
        if rank > 5 or p.get("featurecla") == "Lake Centerline":
            continue
        geom = shape(feat["geometry"]).simplify(0.05)
        for g in getattr(geom, "geoms", [geom]):
            pts = [round(v, 2) for xy in g.coords for v in xy]
            if len(pts) >= 4:
                lines.append({"rank": rank, "pts": pts})
    path_out = os.path.join(out, "rivers.json")
    with open(path_out, "w", encoding="utf-8") as f:
        json.dump(lines, f, separators=(",", ":"))
    print("wrote", path_out, len(lines), "lines", os.path.getsize(path_out) // 1024, "KB")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ne", help="Natural Earth ne_50m_admin_0_countries.geojson")
    ap.add_argument("--rivers", help="Natural Earth ne_50m_rivers_lake_centerlines.geojson")
    ap.add_argument("--cache", default=".atlas-cache")
    ap.add_argument("--out", default="public/atlas")
    ap.add_argument("--workers", type=int, default=24)
    ap.add_argument("--box", type=float, nargs=4, metavar=("SOUTH", "NORTH", "WEST", "EAST"))
    ap.add_argument("--skip-relief", action="store_true")
    ap.add_argument("--us-relief", action="store_true", help="build us-relief.webp from the cache")
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    if args.us_relief:
        build_us_relief(args.cache, args.out)
    if args.ne:
        build_countries(args.ne, args.out)
    if args.rivers:
        build_rivers(args.rivers, args.out)
    if args.skip_relief:
        return
    with urllib.request.urlopen(f"{BUCKET}/tileList.txt") as r:
        tiles = [t.strip() for t in r.read().decode().splitlines() if t.strip()]
    if args.box:
        s, n, w, e = args.box
        tiles = [t for t in tiles if s <= tile_box(t)[0] < n and w <= tile_box(t)[1] < e]
    print(len(tiles), "tiles")
    build_relief(tiles, args.cache, args.out, args.workers)


if __name__ == "__main__":
    main()
