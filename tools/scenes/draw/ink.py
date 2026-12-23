"""Turns the photographs from render.mjs into printed drawings in the look of the other scenes.

    python ink.py <folder of photographs> <output folder> [names]
"""
import io
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from build_scenes import H, LIMIT, W, tone  # noqa: E402


def load(src, name, kind):
    return np.asarray(Image.open(os.path.join(src, f"{name}-{kind}.png")).convert("RGB"), np.float32)


def lines(ids, normals):
    """Ink wherever two objects meet or a surface turns a corner."""
    e = np.zeros(ids.shape[:2], bool)
    for ax in (0, 1):
        d = np.abs(np.diff(ids, axis=ax)).sum(-1) > 1
        n = np.abs(np.diff(normals, axis=ax)).sum(-1) > 70
        hit = d | n
        e |= np.pad(hit, ((0, 1), (0, 0)) if ax == 0 else ((0, 0), (0, 1)))
    im = Image.fromarray((e * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(3))
    return np.asarray(im.filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255


def cloud(shape, cell, seed):
    """Soft blotches, like old plaster under a thin wash."""
    r = np.random.default_rng(seed).normal(0, 1, (shape[0] // cell + 2, shape[1] // cell + 2)).astype(np.float32)
    im = Image.fromarray(r).resize((shape[1], shape[0]), Image.BICUBIC)
    return np.asarray(im)


def ink(src, out, name):
    lit = load(src, name, "lit")
    wash = 1 + 0.035 * cloud(lit.shape, 150, 3) + 0.022 * cloud(lit.shape, 34, 4)
    a = lit * wash[..., None]
    a *= (1 - 0.86 * lines(load(src, name, "id"), load(src, name, "normal")))[..., None]
    im = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).resize((W, H), Image.LANCZOS)
    im = tone(im)
    for q in range(74, 30, -4):
        b = io.BytesIO()
        im.save(b, "WEBP", quality=q, method=6)
        if b.tell() < LIMIT:
            break
    with open(os.path.join(out, name + ".webp"), "wb") as f:
        f.write(b.getvalue())
    print(name, q, b.tell())


if __name__ == "__main__":
    src, out = sys.argv[1], sys.argv[2]
    names = sys.argv[3:] or sorted({f.rsplit("-", 1)[0] for f in os.listdir(src) if f.endswith("-lit.png")})
    for n in names:
        ink(src, out, n)
