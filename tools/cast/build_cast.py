"""Builds the story characters' portraits from the noir character pack (MIT, see public/cast/LICENSE.txt).

Each one is a head and a bust from the pack, joined at the neck and recoloured.
    python build_cast.py <parts folder> <output folder> [names]
A child (`child`) keeps the drawn hair and gets a new, rounder face. `lines` are wrinkles, in the head's own pixels.
The AGED ones are built from a finished portrait in the output folder: grey hair and a few lines.
The parts folder holds <figure>_head.png and <figure>_body.png, both cropped to the same box:
the pack's PSD figures with the background hidden, split by layer (head, eyes, brows, glasses / the rest).
"""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage as nd

PARTS, OUT = (sys.argv + ["", ""])[1:3]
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
    # Mr. Kim, behind his counter.
    "kim": dict(head="lv3", body="durnov", at=(2, 0), skin=(228, 186, 142), skin_of=[(164, 140, 132), 22],
                neck_of=[(176, 144, 116), 15], hair=(120, 116, 114), hair_of=[(31, 27, 25), 9], glasses=[(252, 182, 25, 21), (205, 184, 15, 20)],
                clothes=[((150, 143, 126), 26, (238, 230, 208)), ((48, 34, 36), 24, (52, 104, 84))],
                lines=[(4, [(236, 224), (247, 234), (250, 246)]), (3, [(238, 124), (262, 120), (284, 124)]), (3, [(246, 136), (266, 133), (284, 136)]),
                       (3, [(292, 180), (301, 176)]), (3, [(292, 187), (302, 188)])]),
    # Robin at nine: the same hair, the same red vest.
    "robin_kid": dict(head="daniel", body="timur", child=True, at=(16, 8), grow=1.42, skin=(232, 184, 146), skin_of=[(174, 144, 120), 34],
                      neck_of=[(156, 132, 122), 30], hair=(84, 56, 42), hair_of=[(66, 56, 44), 18],
                      clothes=[((88, 88, 88), 34, (228, 214, 182)), ((42, 32, 32), 24, (164, 44, 36))], ink=15),
}
# The last chapter, from 2005 on: the same people, greyer.
CAST["robin_old"] = CAST["robin"] | dict(hair=(150, 138, 126), clothes=[((88, 88, 88), 34, (228, 220, 200)), ((42, 32, 32), 17, (112, 44, 44))],
    lines=[(3, [(201, 208), (208, 216), (209, 226)]), (3, [(227, 183), (238, 186), (250, 182)]), (3, [(262, 168), (270, 164)]), (3, [(262, 174), (271, 175)])])
CAST["junie_old"] = CAST["junie"] | dict(hair=(150, 146, 142), clothes=[((62, 44, 30), 24, (150, 108, 52))],
    lines=[(3, [(188, 210), (196, 218), (197, 229)]), (3, [(198, 180), (210, 182), (222, 177)]), (3, [(234, 164), (244, 161)]), (3, [(234, 171), (245, 173)])])
CAST["grace_old"] = CAST["grace"] | dict(hair=(186, 182, 178), hair_of=[(14, 9, 10), 4],
    lines=[(3, [(330, 214), (323, 221), (322, 231)]), (3, [(308, 187), (318, 191), (330, 189)]), (3, [(300, 166), (292, 162)]), (3, [(300, 173), (291, 175)])])
CAST["hale_old"] = dict(clean=True, head="katrin2", body="katrin2", at=(0, 0), skin=(240, 200, 184), skin_of=[(164, 140, 128), 24],
    neck_of=[(164, 140, 128), 24], hair=(206, 202, 198), hair_of=[(14, 9, 10), 4], clothes=[((38, 50, 62), 18, (66, 82, 112))],
    lines=[(3, [(258, 207), (270, 216), (274, 229)]), (3, [(250, 184), (264, 188), (278, 183)]), (3, [(290, 168), (300, 164)]), (3, [(290, 175), (301, 177)]), (3, [(216, 128), (232, 125), (250, 128)])])
CAST["reporter_old"] = dict(head="helen", body="helen", at=(0, 0), skin=(116, 80, 62), skin_of=[(76, 62, 53), 12],
    neck_of=[(76, 62, 53), 12], hair=(184, 180, 178), hair_of=[(11, 6, 12), 4], clean=True, clothes=[((20, 28, 38), 9, (178, 140, 72)), ((33, 32, 34), 14, (84, 44, 60))],
    lines=[(3, [(258, 214), (268, 222), (270, 234)]), (3, [(252, 124), (266, 120), (280, 124)])])
CAST["mom_old"] = CAST["mom"] | dict(hair=(192, 186, 180),
    lines=[(3, [(287, 205), (281, 214), (280, 224)]), (3, [(292, 128), (311, 124), (332, 128)]), (3, [(277, 162), (268, 158)]), (3, [(277, 169), (267, 171)])])
CAST["marsh_old"] = CAST["marsh"] | dict(hair=(200, 196, 192), temples=None,
    lines=[(3, [(234, 213), (243, 224), (245, 236)]), (3, [(213, 125), (231, 122), (252, 126)]), (3, [(277, 165), (286, 161)]), (3, [(277, 172), (287, 174)])])
# portrait it comes from, colour of its hair and tolerance, new hair, box the hair is in, lines (in the portrait's pixels).
AGED = {
    "lark": ("p-glasses", (28, 18, 16), 14, (206, 202, 196), (100, 24, 372, 265),
             [(4, [(168, 218), (156, 234), (158, 250)]), (4, [(172, 142), (190, 137), (210, 140)]), (4, [(272, 188), (284, 184)]), (4, [(272, 196), (285, 198)])], 10),
    "tommy_old": ("tommy", (115, 55, 48), 26, (176, 172, 168), (120, 20, 345, 215),
                  [(4, [(196, 196), (208, 206), (209, 220)]), (4, [(204, 156), (218, 158), (232, 152)]), (4, [(238, 140), (248, 136)]), (4, [(190, 100), (206, 111), (226, 108)])]),
    "deacon_old": ("deacon", (45, 17, 19), 22, (150, 146, 144), (110, 20, 345, 215),
                   [(4, [(206, 190), (222, 204), (226, 220)]), (4, [(206, 172), (218, 176), (230, 172)]), (4, [(236, 152), (248, 148)]), (4, [(236, 160), (249, 162)])]),
    "lulu_old": ("lulu", (100, 88, 78), 22, (214, 210, 204), (80, 20, 350, 245),
                 [(4, [(268, 194), (258, 204), (256, 216)]), (4, [(262, 116), (278, 112), (296, 116)])]),
    "dutch_old": ("dutch", (83, 44, 37), 22, (178, 174, 170), (255, 90, 370, 225),
                  [(4, [(212, 196), (223, 208), (224, 222)]), (4, [(196, 176), (212, 180), (228, 174)]), (4, [(240, 164), (250, 160)]), (4, [(240, 172), (251, 174)])]),
    "brody_old": ("brody", (52, 30, 32), 16, (186, 182, 178), (225, 128, 305, 212),
                  [(4, [(184, 176), (198, 181), (212, 176)]), (4, [(224, 164), (234, 160)]), (4, [(224, 172), (235, 174)])]),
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


def strokes(im, lines, colour=(16, 14, 14)):
    """Ink lines with a round nib, thinner at both ends."""
    k = 4
    big = Image.new("L", (im.width * k, im.height * k), 0)
    d = ImageDraw.Draw(big)
    for w, pts in lines:
        for i, (x, y) in enumerate(curve(pts, 400)):
            t = i / 400
            r = w * k / 2 * min(1, 0.45 + 2.2 * min(t, 1 - t))
            d.ellipse([x * k - r, y * k - r, x * k + r, y * k + r], fill=255)
    im.paste(Image.new("RGBA", im.size, (*colour, 255)), (0, 0), big.resize(im.size, Image.LANCZOS))


def curve(pts, n=60, closed=False):
    """A smooth line through the points."""
    p = np.array(pts, float)
    p = np.vstack([p[-1], p, p[:2]]) if closed else np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for t in np.linspace(0, len(p) - 3, n + 1):
        i = min(int(t), len(p) - 4)
        t -= i
        a, b, c, e = p[i : i + 4]
        out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - e) * t**2 + (3 * b - a - 3 * c + e) * t**3)))
    return out


def shape(im, pts, colour, smooth_=True):
    k = 4
    m = Image.new("L", (im.width * k, im.height * k), 0)
    ImageDraw.Draw(m).polygon([(x * k, y * k) for x, y in (curve(pts, 120, True) if smooth_ else pts)], fill=255)
    im.paste(Image.new("RGBA", im.size, (*colour, 255)), (0, 0), m.resize(im.size, Image.LANCZOS))


def child_face(c, out, al, hair):
    """The drawn hair over a child's face: round cheek, small chin, big open eyes, a thin brow."""
    ink_ = (16, 14, 14)
    lock = nd.binary_dilation(hair, iterations=9) & (al > 40) & (hair | (out.mean(-1) < 60))
    # Not the old brows, nor the old jaw behind the hair.
    lock[143:160, 164:190] = False
    lock[150:, 163:252] = False
    lock[205:, 250:283] = False
    top = image(out, np.where(nd.binary_dilation(lock, iterations=1), al, 0))
    im = Image.new("RGBA", top.size, (0, 0, 0, 0))
    face = [(166, 120), (160, 150), (163, 172), (158, 192), (163, 212), (180, 228), (204, 235), (232, 231), (262, 217), (284, 196), (292, 160), (270, 110), (215, 90)]
    shape(im, face, tuple(c["skin"]))
    # A little warmth on the cheek.
    blush = Image.new("L", im.size, 0)
    ImageDraw.Draw(blush).ellipse([226, 190, 258, 210], fill=70)
    im.paste(Image.new("RGBA", im.size, (222, 120, 96, 255)), (0, 0), blush.filter(ImageFilter.GaussianBlur(6)))
    strokes(im, [(7, face[1:10])])
    for cx, cy, rx, ry in ((237, 176, 14, 14), (180, 177, 9, 13)):
        ring = [(cx + rx * np.cos(a), cy + ry * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 40)]
        shape(im, ring, (244, 240, 230), False)
        ix = cx - rx * 0.18
        shape(im, [(ix + rx * 0.62 * np.cos(a), cy + 1 + ry * 0.78 * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 40)], (74, 46, 32), False)
        shape(im, [(ix + rx * 0.36 * np.cos(a), cy + 1 + ry * 0.46 * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 40)], ink_, False)
        shape(im, [(ix + rx * 0.3 + 3.2 * np.cos(a), cy - 6 + 3.6 * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 20)], (250, 248, 240), False)
        strokes(im, [(6, [(cx - rx - 1, cy - 4), (cx - rx * 0.4, cy - ry - 1), (cx + rx * 0.5, cy - ry), (cx + rx + 2, cy - 5)]), (3, [(cx - rx * 0.6, cy + ry), (cx, cy + ry + 1), (cx + rx * 0.7, cy + ry - 3)])])
    strokes(im, [(5, [(220, 152), (238, 147), (257, 153)]), (5, [(171, 154), (180, 150), (189, 153)]),
                 (4, [(196, 192), (191, 199), (199, 202)]), (5, [(181, 214), (196, 219), (213, 212)])])
    im.alpha_composite(top)
    strokes(im, [(5, [(165, 142), (161, 152), (161, 172), (158, 192)])])
    return im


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
    if c.get("clean"):
        # Lash and lens smudges that hang outside the face.
        al = np.where(nd.binary_dilation(nd.binary_opening(al > 200, iterations=3), iterations=2), al, 0)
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
    im = child_face(c, out, al, hair) if c.get("child") else image(out, al)
    if c.get("glasses"):
        (x, y, rx, ry), (x2, y2, rx2, _) = c["glasses"]
        for gx, gy, gr, gh in c["glasses"]:
            strokes(im, [(5, [(gx + gr * np.cos(a), gy + gh * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 13)])] * 1)
        strokes(im, [(5, [(x2 + rx2, y2 - 6), ((x2 + rx2 + x - rx) / 2, y2 - 10), (x - rx, y - 4)]), (5, [(x + rx, y - 4), (x + rx + 24, y - 6), (324, 172)])])
    strokes(im, c.get("lines", []))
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


def age(name, of, sample, tol, hair, box, lines, rim=0):
    a = np.array(Image.open(f"{OUT}/{of}.webp").convert("RGBA")).astype(np.float32)
    src, al = a[..., :3], a[..., 3]
    inside = np.zeros(al.shape, bool)
    inside[box[1] : box[3], box[0] : box[2]] = True
    if rim:  # hair as dark as the ink: the outline around the figure stays black
        inside &= nd.binary_erosion(al > 128, iterations=rim)
    out = src.copy()
    paint(out, src, solid(near(smooth(src), sample, tol) & (al > 128) & inside, 60), hair)
    im = image(out, al)
    strokes(im, lines)
    im.save(f"{OUT}/{name}.webp", quality=86, method=6)
    print(name, im.size)


if __name__ == "__main__":
    for name, c in CAST.items():
        if len(sys.argv) < 4 or name in sys.argv[3:]:
            build(name, c)
    for name, c in AGED.items():
        if len(sys.argv) < 4 or name in sys.argv[3:]:
            age(name, *c)
