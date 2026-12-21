"""Builds the story characters' portraits from the noir character pack (MIT, see public/cast/LICENSE.txt).

Each one is a head and a bust from the pack, joined at the neck and recoloured.
    python build_cast.py <parts folder> <output folder> [names]
The parts folder holds <figure>_head.png and <figure>_body.png, both cropped to the same box:
the pack's PSD figures with the background hidden, split by layer (head, eyes, brows, glasses / the rest).
"""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage as nd

PARTS, OUT = sys.argv[1], sys.argv[2]
INK = np.array([16, 14, 14], np.float32)

# skin, hair: final colours. *_of: (colour in the art, tolerance). clothes: (colour in the art, tolerance, final colour).
# at: how far the head moves from the bust's own head, in art pixels. wide: the bust's width.
CAST = {
    "mom": dict(head="daria", body="savelich", at=(-4, 4), wide=0.9, rested=True, skin=(226, 176, 142), skin_of=[(182, 146, 122), 34],
                neck_of=[(170, 142, 100), 34], hair=(124, 84, 60), hair_of=[(84, 76, 70), 24],
                clothes=[((78, 92, 94), 34, (176, 122, 124)), ((114, 80, 68), 28, (236, 222, 190))]),
    "robin": dict(head="daniel", body="timur", at=(6, 2), grow=1.06, skin=(226, 178, 140), skin_of=[(174, 144, 120), 34],
                  neck_of=[(156, 132, 122), 30], hair=(74, 50, 38), hair_of=[(66, 56, 44), 18],
                  clothes=[((88, 88, 88), 34, (228, 214, 182)), ((42, 32, 32), 17, (150, 40, 34))]),
    "grace": dict(head="katrin2_side", body="helen", flip=True, at=(4, 6), skin=(238, 200, 168), skin_of=[(164, 140, 130), 34],
                  neck_of=[(80, 66, 58), 22], hair=None,
                  clothes=[((20, 28, 38), 9, (40, 66, 118)), ((33, 32, 34), 14, (224, 216, 200))]),
    "sol": dict(head="journalist2", body="kyzma", at=(0, 2), skin=(196, 138, 98), skin_of=[(180, 146, 120), 34],
                neck_of=[(172, 134, 108), 34], hair=(40, 32, 32), hair_of=[(84, 76, 72), 16],
                cap=[(82, 62, 48), 30, (58, 82, 112)],
                clothes=[((86, 86, 86), 40, (72, 104, 138)), ((170, 146, 108), 30, (232, 214, 170))]),
    "marcus": dict(head="timur", body="kopatich", at=(6, 2), skin=(134, 92, 68), skin_of=[(154, 132, 120), 26],
                   neck_of=[(158, 138, 128), 30], hair=(188, 184, 180), hair_of=[(100, 92, 84), 16],
                   clothes=[((22, 28, 28), 15, (92, 38, 42))]),
    "junie": dict(head="kyzma", body="daniel", at=(2, 2), wide=0.88, skin=(146, 100, 74), skin_of=[(172, 134, 108), 34],
                  neck_of=[(178, 148, 126), 34], hair=(38, 32, 34), hair_of=[(98, 62, 58), 38],
                  clothes=[((62, 44, 30), 24, (186, 138, 52))]),
    "shaw": dict(head="journalist", body="jakie", at=(2, 0), skin=(222, 182, 152), skin_of=[(180, 146, 118), 34],
                 neck_of=[(110, 96, 78), 26], hair=(166, 164, 160), hair_of=[(36, 28, 28), 12], tape=True, bare_neck=True,
                 clothes=[((22, 18, 22), 12, (112, 98, 72)), ((45, 37, 40), 12, (196, 190, 176))]),
    "marsh": dict(head="daniel2", body="daniel2", at=(0, 0), skin=(232, 184, 150), skin_of=[(144, 122, 100), 28],
                  neck_of=[(144, 122, 104), 28], hair=(86, 66, 52), hair_of=[(92, 84, 76), 14], temples=(196, 194, 190), silver_from=0.02,
                  clothes=[((38, 28, 30), 16, (46, 58, 84)), ((86, 59, 38), 18, (170, 40, 36)), ((92, 85, 77), 32, (236, 230, 216))]),
}


def near(rgb, sample, tol):
    return np.abs(rgb - np.array(sample, np.float32)).max(-1) < tol


def smooth(rgb):
    """The flat colours without the paper grain, to tell the areas apart."""
    return np.dstack([nd.median_filter(rgb[..., i], 7) for i in range(3)])


def solid(mask, least, holes=False):
    """Drops specks, and fills what the shape encloses if asked."""
    lab, n = nd.label(mask)
    if n:
        size = nd.sum(mask, lab, range(1, n + 1))
        mask = np.isin(lab, 1 + np.flatnonzero(size >= least))
    return nd.binary_fill_holes(mask) if holes else mask


def paint(out, src, mask, target, reach=2):
    """Gives a flat area its new colour, keeping the paper grain and the soft edge into the ink."""
    if not mask.any():
        print("   nothing to paint for", target)
        return
    lum = src.mean(-1)
    mid = np.median(lum[mask])
    edge = nd.binary_dilation(mask, iterations=reach) & (lum <= mid * 1.05)
    m = mask | edge
    # Dark cloth has as much grain as its own brightness: calm it down.
    k = lum[m] / mid
    k = np.where(k > 1, 1 + (k - 1) * min(1, mid / 80), k)
    k = np.where(mask[m], 1 + (k - 1) * min(1, 0.35 + mid / 130), k)
    out[m] = INK + (np.array(target, np.float32) - INK) * np.clip(k, 0, 1.25)[:, None]


def load(name):
    a = np.array(Image.open(f"{PARTS}/{name}.png").convert("RGBA")).astype(np.float32)
    return a[..., :3], a[..., 3]


def ink(rgb):
    """The pack's drawing is dim: the same lift the first portraits got."""
    return np.clip((rgb - 12) * 1.3, 0, 255)


def image(rgb, alpha):
    return Image.fromarray(np.dstack([np.clip(rgb, 0, 255), alpha]).astype(np.uint8), "RGBA")


def head_of(c):
    src, al = load(c["head"] + "_head")
    on = al > 128
    out = ink(src)
    flat = smooth(src)
    skin = solid(near(src, *c["skin_of"]) & on, 60)
    face = solid(skin, 60, holes=True)
    paint(out, src, skin, c["skin"])
    if c.get("rested"):
        # The pack's face has smudged eyes: keep the drawing, wash off the grey.
        lum = src.mean(-1)
        grey = face & ~skin & (lum > 48) & (lum < np.median(lum[skin])) & (nd.minimum_filter(lum, 3) > 34)
        out[grey] = out[grey] * 0.15 + np.array(c["skin"], np.float32) * 0.85
    if c.get("cap"):
        sample, tol, colour = c["cap"]
        # The cap is above the face.
        rows = np.flatnonzero(face.any(1))
        cap = near(flat, sample, tol) & on & ~face & (flat[..., 0] - flat[..., 2] > 20)
        cap[rows[0] + 60:] = False
        cap = solid(nd.binary_closing(cap, iterations=2), 150) & (src.mean(-1) > 30)
        paint(out, src, cap, colour)
    else:
        cap = np.zeros_like(on)
    if c.get("hair"):
        hair = solid(near(src, *c["hair_of"]) & on & ~face & ~cap, 40)
        paint(out, src, hair, c["hair"])
        if c.get("temples"):
            # Silver round the ear: the locks, between two ink lines, that lie beside it.
            ys, xs = np.nonzero(face)
            y0, y1, x1 = ys.min(), ys.max(), xs.max()
            lab, n = nd.label(nd.binary_erosion(hair, iterations=2))
            side = np.zeros_like(hair)
            for i in range(1, n + 1):
                yy, xx = np.nonzero(lab == i)
                if xx.mean() > x1 - 45 and yy.min() > y0 + c["silver_from"] * (y1 - y0):
                    side |= lab == i
            side = nd.binary_dilation(side, iterations=3) & hair
            paint(out, src, side, c["temples"])
    im = image(out, al)
    if c.get("tape"):
        # White tape round the hinge of the glasses.
        d = ImageDraw.Draw(im)
        x, y = c.get("hinge", (266, 166))
        d.polygon([(x - 10, y - 8), (x + 9, y - 11), (x + 11, y + 6), (x - 8, y + 9)], fill=(240, 236, 224, 255), outline=(16, 14, 14, 255), width=3)
    return im.transpose(Image.FLIP_LEFT_RIGHT) if c.get("flip") else im


def body_of(c):
    src, al = load(c["body"] + "_body")
    # Loose strokes that belonged to the bust's own head.
    keep = solid(al > 60, 900)
    al = np.where(nd.binary_dilation(keep, iterations=2), al, 0)
    on = al > 128
    out = ink(src)
    taken = np.zeros_like(on)
    flat = smooth(src)
    chin = Image.open(f"{PARTS}/{c['body']}_head.png").getbbox()[3]
    lab, _ = nd.label(solid(near(src, *c["neck_of"]) & on, 120))
    # The neck, and whatever touches it: not a stray patch of cloth further down.
    skin = np.isin(lab, np.setdiff1d(np.unique(lab[: chin + (150 if c.get("bare_neck") else 12)]), [0]))
    if c.get("bare_neck"):
        skin = nd.binary_closing(skin, iterations=9) & on
    for sample, tol, colour in c["clothes"]:
        m = solid(near(flat, sample, tol) & on & ~taken & ~skin, 60) & (src.mean(-1) > c.get("ink", 0))
        paint(out, src, m, colour)
        taken |= m
    if c.get("bare_neck"):
        out[skin] = c["skin"]
    else:
        paint(out, src, skin, c["skin"])
    return image(out, al)


def place(im, size, x, y, w, h):
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    layer.alpha_composite(im.resize((round(w), round(h)), Image.LANCZOS), (max(0, round(x)), max(0, round(y))), (max(0, -round(x)), max(0, -round(y))))
    return layer


def build(name, c):
    head, body = head_of(c), body_of(c)
    own = Image.open(f"{PARTS}/{c['body']}_head.png").getbbox()
    size, pad = (1000, 1000), 200
    wide = c.get("wide", 1)
    mid = (own[0] + own[2]) / 2
    canvas = place(body, size, pad + mid - mid * wide, pad, body.width * wide, body.height)
    hb = head.getbbox()
    grow = c.get("grow", 1)
    # The new head's chin line sits where the old one was.
    x = pad + mid - grow * (hb[0] + hb[2]) / 2 + c["at"][0]
    y = pad + own[3] - grow * hb[3] + c["at"][1]
    canvas.alpha_composite(place(head, size, x, y, head.width * grow, head.height * grow))
    # Head and shoulders, cut like the other portraits.
    x0, y0 = x + grow * hb[0], y + grow * hb[1]
    w, h = grow * (hb[2] - hb[0]), grow * (hb[3] - hb[1])
    cw = max(w, h) * 1.75
    left, top = x0 + w / 2 - cw / 2, y0 - h * 0.12
    im = canvas.crop((round(left), round(top), round(left + cw), round(min(top + cw * 1.09, pad + body.height))))
    im = im.resize((476, round(476 * im.height / im.width)), Image.LANCZOS)
    ring = im.getchannel("A").filter(ImageFilter.MaxFilter(11))
    out = Image.new("RGBA", im.size, (18, 17, 16, 0))
    out.putalpha(ring)
    out.alpha_composite(im)
    out.save(f"{OUT}/{name}.webp", quality=86, method=6)
    print(name, out.size)


for name, c in CAST.items():
    if len(sys.argv) < 4 or name in sys.argv[3:]:
        build(name, c)
