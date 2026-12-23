"""Cuts and tones the story backdrops from the noir background pack (MIT, see public/scenes/LICENSE.txt).

    python build_scenes.py <folder of the pack's PSD files> <output folder> [names]
Uses the merged picture saved in each PSD, one file at a time: they are large. Needs psd-tools, numpy, pillow.
"""
import gc
import io
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

W, H = 1100, 594
LIMIT = 68_000
INK, PAPER = np.array([18, 17, 16], np.float32), np.array([240, 226, 192], np.float32)

# name: (file, left, top, width: shares of the picture; the height follows). The crops leave out
# signs the story can't have, screens from another decade, and people who would pass for the player.
SCENES = {
    "room": ("BasicRoom", 0.0, 0.0, 0.8),
    "kitchen": ("KitchenPlace", 0.17, 0.14, 0.83),
    "bathroom": ("Bathroom", 0.0, 0.08, 0.9),
    "stairwell": ("HeroHouseHall", 0.17, 0.1, 0.46),
    "car": ("HeroHouseOutside", 0.36, 0.3, 0.64),
    "corridor": ("InstituteNewspaperHall", 0.0, 0.0, 1.0),
    "newsroom": ("InstituteNewspaperRoom", 0.44, 0.22, 0.56),
    "burned": ("InstituteOutside3", 0.0, 0.0, 0.63),
    "precinct": ("InstituteSecurityRoom", 0.0, 0.1, 0.67),
    "lobby": ("InstituteVestibul", 0.0, 0.0, 0.85),
    "civic": ("InstituteOutside2", 0.28, 0.16, 0.455),
    "street": ("OfficeMain", 0.08, 0.14, 0.7),
    "office": ("OfficeManagerRoom", 0.0, 0.0, 1.0),
    "warehouse": ("OfficeSecretArea", 0.34, 0.0, 0.6),
    "alley": ("Street01", 0.0, 0.0, 0.58),
    "backstreet": ("Street01", 0.42, 0.0, 0.58),
    "taxi": ("TaxiCover", 0.4, 0.0, 0.6),
}
# Lettering too small to read but in the wrong alphabet, smudged: boxes in the finished picture.
SMUDGE = {
    "lobby": (812, 158, 942, 196),
    "backstreet": (388, 160, 466, 202),
    "office": (850, 114, 975, 150),
}


def tone(im):
    """Printed on warm newsprint: most of the colour goes, the shadows stay ink."""
    a = np.asarray(im.convert("RGB"), np.float32)
    lum = a @ np.array([0.3, 0.59, 0.11], np.float32)
    lo, hi = np.percentile(lum, (1, 99.3))
    v = np.clip((lum - lo) / (hi - lo), 0, 1) ** 0.82
    duo = INK + (PAPER - INK) * (v[..., None] * 0.82)
    tint = np.clip(a * (duo.mean(-1) / np.maximum(lum, 1))[..., None], 0, 255)
    out = duo * 0.68 + tint * 0.32
    grain = np.random.default_rng(7).normal(0, 3.2, lum.shape)
    return Image.fromarray(np.clip(out + grain[..., None], 0, 255).astype(np.uint8))


def build(src, out, name, file, left, top, width):
    from psd_tools import PSDImage

    im = PSDImage.open(os.path.join(src, file + ".psd")).topil().convert("RGB")
    w = im.width * width
    h = w * H / W
    if h > im.height:
        w, h = im.height * W / H, im.height
    x, y = left * im.width, min(top * im.height, im.height - h)
    x = min(x, im.width - w)
    im = im.crop((round(x), round(y), round(x + w), round(y + h))).resize((W, H), Image.LANCZOS)
    if box := SMUDGE.get(name):
        im.paste(im.crop(box).filter(ImageFilter.MedianFilter(9)).filter(ImageFilter.GaussianBlur(3)), box)
    im = tone(im.filter(ImageFilter.GaussianBlur(0.4)))
    for q in range(74, 30, -4):
        b = io.BytesIO()
        im.save(b, "WEBP", quality=q, method=6)
        if b.tell() < LIMIT:
            break
    with open(os.path.join(out, name + ".webp"), "wb") as f:
        f.write(b.getvalue())
    print(name, q, b.tell())


if __name__ == "__main__":
    for name, spec in SCENES.items():
        if len(sys.argv) < 4 or name in sys.argv[3:]:
            build(sys.argv[1], sys.argv[2], name, *spec)
            gc.collect()
