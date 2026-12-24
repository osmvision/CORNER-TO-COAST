"""Builds the cut-out people of the games: the noir pack's full figures, taken apart at the joints.

    python -I tools/cast/build_bodies.py <folder with all the pack's PSD files> <cast folder> [names]
Writes <cast folder>/body/<name>.webp (every part of one person), <cast folder>/body/parts.js (where each part is,
its joints) and, for the g-* people of the street, a portrait <cast folder>/<name>.webp like the others.
A person is a torso, a head and a set of arms and legs, each from any figure of the pack, recoloured.
Everybody is drawn facing right. The numbers in the tables are pixels of the pack's own pictures.
"""
import json
import os
import re
import sys
from functools import lru_cache

import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage as nd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(HERE)
sys.path.append('C:/Users/MSI/AppData/Roaming/Python/Python311/site-packages')
from build_cast import CAST, image, ink, near, paint, shape, smooth, solid, strokes

ZOOM = 0.42  # one pixel of the pack, in the atlas
PAD = 13  # room round each part: the page draws its outline there
UNIT = 104 / 1597  # one pixel of the pack in the games' units: a man is about 104 tall

# ── The pack ──


@lru_cache(None)
def figure(psd):
    """The picture layers of a file, bottom first."""
    from psd_tools import PSDImage

    path = next(p for p in (f"{SRC}/{psd}.psd", f"{SRC}/{psd.replace('&', '%26')}.psd") if os.path.exists(p))

    def leaves(group):
        for layer in group:
            if layer.is_group():
                yield from leaves(layer)
            else:
                yield layer

    return list(leaves(PSDImage.open(path)))


@lru_cache(None)
def layer(psd, i):
    """One layer as (colours, alpha, left, top)."""
    keep = f"{CACHE}/{psd.replace('&', '%26')}-{i}.png"
    if os.path.exists(keep):
        im = Image.open(keep)
        x, y = map(int, (im.info["x"], im.info["y"]))
    else:
        from PIL.PngImagePlugin import PngInfo

        found = figure(psd)[i]
        im, (x, y) = found.topil().convert("RGBA"), found.bbox[:2]
        note = PngInfo()
        note.add_text("x", str(x))
        note.add_text("y", str(y))
        im.save(keep, pnginfo=note)
    a = np.array(im.convert("RGBA")).astype(np.float32)
    return a[..., :3], a[..., 3], x, y


class Cel:
    """A piece of drawing that remembers where it sat in its picture."""

    def __init__(self, rgb, al, x, y):
        self.rgb, self.al, self.x, self.y = rgb, al, x, y

    @classmethod
    def of(cls, psd, layers):
        got = [layer(psd, i) for i in layers]
        x0, y0 = min(g[2] for g in got), min(g[3] for g in got)
        x1, y1 = max(g[2] + g[1].shape[1] for g in got), max(g[3] + g[1].shape[0] for g in got)
        out = Image.new("RGBA", (x1 - x0, y1 - y0))
        for rgb, al, x, y in got:
            out.alpha_composite(image(rgb, al), (x - x0, y - y0))
        a = np.array(out).astype(np.float32)
        return cls(a[..., :3], a[..., 3], x0, y0)

    def copy(self):
        return Cel(self.rgb.copy(), self.al.copy(), self.x, self.y)

    def outside(self, pts):
        """Rubs out a polygon."""
        im = Image.new("L", self.al.shape[::-1], 0)
        ImageDraw.Draw(im).polygon([(px - self.x, py - self.y) for px, py in pts], fill=255)
        self.al = self.al * (1 - np.array(im.filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255)
        return self


def rightward(psd, i):
    """Most of the pack looks left; these few look right."""
    return psd == "Larin" or i >= {"Katrin": 13, "Katrin2": 14, "DariaDaniel": 19}.get(psd, 999)


def cap(cel, low):
    """The middle of a limb's round end: where it turns."""
    a = cel.al > 128
    top = np.flatnonzero(a.any(1))[0]
    for r in range(low, 120):
        xs = np.flatnonzero(a[min(top + r, len(a) - 1)])
        if (xs[-1] - xs[0]) / 2 <= r:
            break
    return cel.x + (xs[0] + xs[-1]) / 2, cel.y + top + r


# Arms: upper, fore, [hand] for the near arm then the far one. `cut`: the drawn hand is taken off below this line.
ARMS = {
    "shirt": ("Timur", (15, 14), (4, 3)),
    "jacket": ("Kopatich", (16, 15), (4, 3)),
    "rib": ("Jakie", (11, 10), (3, 2)),
    "wool": ("Daniel", (11, 10), (3, 2)),
    "uniform": ("Zhdanov", (11, 10), (3, 2)),
    "loose": ("Durnov", (14, 13), (4, 3)),
    "larin": ("Larin", (20, 19), (6, 5)),
    "work": ("Rabbishman", (9, 8), (2, 1)),
    "short": ("Helen", (10, 9), (3, 2)),
    "print": ("Katrin", (24, 23), (19, 18)),
    "puff": ("Katrin2", (26, 25), (20, 19)),
}
CUT = {("Rabbishman", 8): 860, ("Rabbishman", 1): 868}
HANDS = {"man": ("Timur", (13, 12), (2, 1)), "woman": ("Katrin", (22, None), (17, None))}
# Thigh, shin, shoe for the near leg then the far one, and where the shoe turns.
LEGS = ("Timur", (10, 9, 8), (7, 6, 5), ((948, 1712), (838, 1690)))


# Torso: layers, the line the trousers start at, the shoulders (near, far) and hips (near, far) it was drawn with, the middle of the neck.
TORSO = {
    "jakie": dict(psd="Jakie", of=[8], belt=914, sh=((877, 536), (608, 548)), hip=((777, 996), (686, 1030)), neck=(700, 405)),
    "buzz": dict(psd="Jakie", of=[35], belt=897, sh=((850, 585), (580, 598)), hip=((757, 1030), (660, 1070)), neck=(660, 460)),
    "larin": dict(psd="Larin", of=[14], sh=((397, 480), (705, 474)), hip=((516, 928), (642, 936)), neck=(598, 345), specks=True),
    "journalist": dict(psd="Journalist", of=[10], sh=((798, 478), (516, 480)), hip=((689, 953), (584, 949)), neck=(645, 300)),
    "daniel": dict(psd="Daniel", of=[8], belt=778, sh=((900, 424), (655, 418)), hip=((812, 896), (695, 908)), neck=(762, 300)),
    "kyzma": dict(psd="Kyzma", of=[10], belt=747, sh=((1832, 437), (1562, 450)), hip=((1734, 887), (1634, 930)), neck=(1652, 310)),
    "durnov": dict(psd="Durnov", of=[11], belt=797, sh=((786, 480), (504, 482)), hip=((687, 953), (582, 949)), neck=(632, 310)),
    "zhdanov": dict(psd="Zhdanov", of=[8, 12], sh=((863, 471), (587, 482)), hip=((762, 987), (666, 1023)), neck=(704, 330)),
    "kopatich": dict(psd="Kopatich", of=[11, 12], belt=912, sh=((998, 597), (718, 611)), hip=((901, 1102), (793, 1145)), neck=(822, 475)),
    "timur": dict(psd="Timur", of=[11], sh=((1011, 578), (732, 592)), hip=((910, 1036), (806, 1079)), neck=(832, 455)),
    "egorov": dict(psd="Egorov&Savushkin", of=[7], belt=775, sh=((1276, 454), (980, 464)), hip=((1170, 919), (1060, 963)), neck=(1082, 320)),
    "savushkin": dict(psd="Egorov&Savushkin", of=[17], belt=842, sh=((658, 446), (382, 462)), hip=((548, 926), (439, 966)), neck=(478, 335),
                      cut=[[(600, 560), (597, 425), (622, 400), (800, 380), (800, 860), (560, 860), (585, 800), (617, 770), (626, 660), (615, 590)],
                           [(340, 400), (362, 432), (356, 520), (368, 640), (360, 815), (345, 850), (310, 850), (310, 400)]]),
    "savelich": dict(psd="Savelich", of=[8], belt=802, sh=((623, 413), (342, 413)), hip=((512, 970), (416, 987)), neck=(455, 285)),
    "worker": dict(psd="Rabbishman", of=[7], belt=777, sh=((2068, 460), (1777, 466)), hip=((1960, 917), (1856, 961)), neck=(1905, 330)),
    "braces": dict(psd="LarinVariant3", of=[10], belt=777, sh=((1278, 473), (970, 462)), hip=((1157, 949), (1036, 955)), neck=(1080, 335)),
    "helen": dict(psd="Helen", of=[4], sh=((712, 437), (496, 441)), hip=((610, 860), (530, 870)), neck=(570, 335), waist=712, slacks=(488, 640)),
    "katrin": dict(psd="Katrin", of=[5], sh=((1506, 438), (1322, 430)), hip=((1420, 850), (1338, 862)), neck=(1395, 310), waist=702, slacks=(1300, 1448),
                   cut=[[(1492, 392), (1478, 440), (1474, 505), (1500, 530), (1470, 640), (1448, 680), (1452, 740), (1800, 740), (1800, 340), (1545, 340)]]),
    "side": dict(psd="Katrin2", of=[21, 22], sh=((582, 430), (596, 432)), hip=((600, 860), (640, 868)), neck=(600, 310), side=True, waist=868, slacks=(548, 694)),
}
# Head: layers with the mouth shut, the open mouths, the shut eyes, the torso it was drawn on.
HEAD = {
    "jakie": dict(psd="Jakie", of=[12, 14], shut=15, mouths=[16, 17, 18], lids=13, on="jakie"),
    "newsboy": dict(psd="Jakie", of=[26], mouths=[28], lids=27, neck=(692, 390)),
    "buzz": dict(psd="Jakie", of=[38], mouths=[39], lids=40, on="buzz"),
    "larin": dict(psd="Larin", of=[22, 24], shut=25, mouths=[26, 27, 28], lids=23, on="larin"),
    "journalist": dict(psd="Journalist", of=[14], shut=17, mouths=[18, 19, 20], lids=16, on="journalist"),
    "daniel": dict(psd="Daniel", of=[12], shut=15, mouths=[16, 17, 18], lids=13, on="daniel"),
    "katrin": dict(psd="Katrin", of=[6], shut=9, mouths=[10, 11, 12], lids=7, on="katrin"),
    "katrin2": dict(psd="Katrin2", of=[7], shut=10, mouths=[11, 12, 13], lids=8, neck=(1350, 300)),
    "side": dict(psd="Katrin2", of=[23], mouths=[], on="side"),
    "helen": dict(psd="Helen", of=[5, 6], shut=13, mouths=[14, 15, 16], lids=11, on="helen"),
    "daria": dict(psd="DariaDaniel", of=[31], shut=34, mouths=[35, 36, 37], lids=33, neck=(612, 325)),
    "savushkin": dict(psd="Egorov&Savushkin", of=[18], shut=20, mouths=[21, 22, 23], lids=19, on="savushkin"),
    "egorov": dict(psd="Egorov&Savushkin", of=[8], shut=11, mouths=[12, 13, 14], on="egorov"),
    "kyzma": dict(psd="Kyzma", of=[13], shut=16, mouths=[17, 18, 19], lids=14, on="kyzma"),
    "lv3": dict(psd="LarinVariant3", of=[17, 20], shut=21, mouths=[22, 23, 24], lids=19, on="braces"),
    "durnov": dict(psd="Durnov", of=[15], shut=17, mouths=[18, 19, 20], lids=16, on="durnov"),
    "kopatich": dict(psd="Kopatich", of=[17], shut=20, mouths=[21, 22, 23], lids=18, on="kopatich"),
    "timur": dict(psd="Timur", of=[16], shut=19, mouths=[20, 21, 22], lids=17, on="timur"),
    "zhdanov": dict(psd="Zhdanov", of=[13, 14], shut=16, mouths=[17, 18, 19], lids=15, on="zhdanov"),
    "savelich": dict(psd="Savelich", of=[9], shut=12, mouths=[13, 14, 15], lids=10, on="savelich"),
    "worker": dict(psd="Rabbishman", of=[10], shut=12, mouths=[13, 14, 15], lids=11, on="worker"),
}

# ── The people ──
# skin; hair: (colour in the art, tolerance, new colour); top: the same, for the torso; sleeve, slacks, shoes: new colours.
# slim: how wide a man's part is on a woman. at: how far the head moves. No colour given: the pack's own.
RAW = dict(hair=[], top=[], sleeve=None, slacks=None, shoes=None, slim=1, at=(0, 0), hands="man", tall=1)
JEANS, CHARCOAL, BLACK, WHITE = (62, 80, 108), (52, 48, 47), (30, 27, 28), (224, 216, 200)
PEOPLE = {
    "you": dict(torso="jakie", head="jakie", arms="rib", skin=(155, 124, 96), top=[((16, 12, 14), 7, (44, 36, 42))], sleeve=(44, 36, 42), slacks=(58, 44, 38)),
    "p-larin": dict(torso="larin", head="larin", arms="larin", skin=(195, 165, 149), slacks=(37, 28, 30)),
    "p-glasses": dict(torso="journalist", head="journalist", arms="loose", skin=(210, 167, 130), sleeve=(176, 160, 134), slacks=(74, 78, 64), walkman=True),
    "p-daniel": dict(torso="daniel", head="daniel", arms="wool", skin=(216, 171, 133), slacks=(58, 60, 66)),
    "p-katrin": dict(torso="katrin", head="katrin", arms="print", hands="woman", skin=(205, 162, 140), hair=[((14, 9, 10), 9, (104, 26, 8))], slacks=(46, 30, 32), slim=0.8),
    "p-helen": dict(torso="helen", head="helen", arms="short", hands="woman", skin=(87, 65, 51), top=[((33, 31, 34), 12, (66, 24, 32)), ((22, 30, 40), 9, (92, 18, 30))], sleeve=(62, 22, 30), slacks=(40, 34, 38), slim=0.8),
    "p-daria": dict(torso="kopatich", head="daria", arms="jacket", hands="woman", skin=(209, 168, 133), hair=[((84, 76, 70), 30, (38, 18, 28))], top=[((21, 25, 24), 9, (32, 42, 68))], sleeve=(32, 42, 68), slacks=(44, 40, 46), slim=0.84),
    "p-dana": dict(torso="side", head="side", arms="puff", hands="woman", skin=(206, 163, 141), hair=[((14, 9, 10), 9, (128, 88, 30))], top=[((34, 45, 58), 14, (28, 70, 44)), ((92, 79, 86), 20, (70, 52, 40))], sleeve=(28, 70, 44), slacks=(42, 40, 38), slim=0.8),
    "deacon": dict(torso="savushkin", head="savushkin", arms="shirt", skin=(140, 119, 97), sleeve=(150, 138, 126), slacks=(58, 46, 40)),
    "lulu": dict(torso="kopatich", head="daria", arms="jacket", hands="woman", skin=(237, 192, 154), top=[((21, 25, 24), 9, (70, 52, 44))], sleeve=(70, 52, 44), slacks=(66, 52, 54), slim=0.84),
    "tommy": dict(torso="kyzma", head="kyzma", arms="work", skin=(234, 179, 134), sleeve=(98, 98, 98), slacks=(88, 88, 88)),
    "kim": dict(torso="durnov", head="lv3", arms="loose", skin=(227, 186, 144), hair=[((31, 27, 25), 9, (120, 116, 114))], top=[((48, 34, 36), 24, (52, 104, 84)), ((158, 143, 122), 26, (238, 230, 208))], sleeve=(232, 222, 198), slacks=(96, 86, 74), glasses=True),
    "dutch": dict(torso="durnov", head="durnov", arms="loose", skin=(198, 147, 104), slacks=(92, 80, 68)),
    "soldier": dict(torso="kopatich", head="kopatich", arms="jacket", skin=(217, 178, 155), top=[((21, 25, 24), 9, (34, 44, 42))], sleeve=(34, 44, 42), slacks=(50, 47, 45)),
    "brody": dict(torso="zhdanov", head="zhdanov", arms="uniform", skin=(246, 199, 151), top=[((23, 18, 21), 8, (46, 44, 58))], sleeve=(46, 44, 58), slacks=(40, 38, 48)),
    "pops": dict(torso="savelich", head="savelich", arms="loose", skin=(228, 181, 118), sleeve=(88, 107, 112), slacks=(70, 62, 60)),
    # The street.
    "g-1": dict(torso="jakie", head="newsboy", arms="rib", skin=(212, 160, 120), top=[((16, 12, 14), 7, (112, 66, 38)), ((52, 44, 46), 14, WHITE), ((36, 27, 24), 9, JEANS)], sleeve=(112, 66, 38), slacks=JEANS, shoes=WHITE),
    "g-2": dict(torso="buzz", head="buzz", arms="shirt", skin=(122, 82, 60), top=[((106, 106, 106), 24, (212, 176, 96)), ((34, 29, 25), 12, CHARCOAL)], sleeve=(212, 176, 96), slacks=CHARCOAL, shoes=WHITE, chain=True),
    "g-3": dict(torso="braces", head="egorov", arms="shirt", skin=(222, 172, 136), hair=[((84, 66, 56), 26, (150, 96, 50))], top=[((163, 166, 149), 24, (206, 214, 214))], sleeve=(206, 214, 214), slacks=(48, 36, 34)),
    "g-4": dict(torso="worker", head="worker", arms="work", skin=(218, 164, 126), hair=[((76, 76, 86), 26, (150, 38, 32))], top=[((74, 72, 81), 24, (78, 102, 134))], sleeve=(78, 102, 134), slacks=BLACK, shoes=WHITE),
    "g-5": dict(torso="kopatich", head="timur", arms="jacket", skin=(206, 158, 122), hair=[((100, 92, 84), 22, (40, 34, 36))], top=[((21, 25, 24), 9, (186, 148, 98)), ((27, 26, 25), 10, CHARCOAL)], sleeve=(186, 148, 98), slacks=CHARCOAL, shades=True),
    "g-6": dict(torso="jakie", head="katrin2", arms="rib", hands="woman", skin=(224, 176, 144), hair=[((14, 9, 10), 9, (196, 142, 66))], sleeve=(42, 36, 40), top=[((16, 12, 14), 7, (42, 36, 40)), ((52, 44, 46), 14, (176, 44, 40)), ((36, 27, 24), 9, JEANS)], slacks=JEANS, slim=0.8),
    "g-7": dict(torso="helen", head="helen", arms="short", hands="woman", skin=(178, 122, 86), hair=[((14, 9, 14), 8, (62, 34, 26))], top=[((33, 31, 34), 12, (222, 206, 176)), ((22, 30, 40), 9, (30, 108, 110))], sleeve=(222, 206, 176), slacks=(96, 44, 44), slim=0.8, hoop=True),
    "g-8": dict(torso="daniel", head="savelich", arms="wool", skin=(214, 160, 112), hair=[((70, 62, 54), 24, (34, 28, 28))], top=[((59, 41, 30), 15, (112, 34, 38))], sleeve=(112, 34, 38), slacks=BLACK),
}
# The last chapter: the same people, greyer.
PEOPLE["deacon_old"] = PEOPLE["deacon"] | dict(hair=[((40, 24, 24), 16, (150, 145, 145))])
PEOPLE["lulu_old"] = PEOPLE["lulu"] | dict(hair=[((84, 76, 70), 30, (212, 209, 203))])
# The other half of the patrol.
PEOPLE["officer"] = PEOPLE["brody"] | dict(skin=(128, 88, 66))
# The old man who watches the place at night.
PEOPLE["watchman"] = PEOPLE["pops"] | dict(skin=(222, 178, 146), hair=[((102, 86, 66), 30, (206, 202, 196))], top=[((78, 96, 100), 26, (122, 50, 44))], sleeve=(122, 50, 44), slacks=(74, 66, 60))
PEOPLE["tommy_old"] = PEOPLE["tommy"] | dict(hair=[((98, 62, 58), 38, (175, 171, 168))])


def lift(rgb):
    """The pack's drawing is dim: the lift and the stronger colour the portraits got."""
    rgb = ink(rgb)
    grey = rgb @ np.array([0.299, 0.587, 0.114], np.float32)
    return np.clip(grey[..., None] + (rgb - grey[..., None]) * 1.25, 0, 255)


def flesh(cel):
    """The colour of the skin in a piece of the raw art: the light one of its common warm tones."""
    on = cel.al > 200
    px = cel.rgb[on]
    r, g, b = px.T
    px = px[(r > g) & (g > b) & (r - b > 14) & (px.mean(-1) > 48)]
    if not len(px):
        return None
    keys, n = np.unique((px // 10).astype(int), axis=0, return_counts=True)
    keys = keys[n > n.max() * 0.3]
    return px[(px // 10 == keys[keys.sum(1).argmax()]).all(1)].mean(0)


def recolour(cel, spec, skin, tones, whole=None, under=9999):
    """Skin, then each cloth or hair colour, then what is left as the portraits have it."""
    src, on = cel.rgb, cel.al > 100
    out, flat = lift(src), smooth(src)
    taken = np.zeros(on.shape, bool)
    if skin is not None:
        m = solid(near(src, skin, 24) & on, 40)
        m[under:] = False
        paint(out, src, m, spec["skin"])
        taken |= m
    for sample, tol, colour in tones:
        m = solid(near(flat, sample, tol) & on & ~taken, 60)
        paint(out, src, m, colour)
        taken |= m
    if whole is not None:
        px = flat[on & ~taken]
        px = px[px.mean(-1) > 14]
        keys, n = np.unique((px // 8).astype(int), axis=0, return_counts=True)
        tone = px[(px // 8 == keys[n.argmax()]).all(1)].mean(0)
        paint(out, src, solid(near(flat, tone, 34 if tone.mean() > 50 else 12) & on & ~taken, 60), whole)
    cel.rgb = np.clip(out, 0, 255)
    return cel


def tidy(cel, low):
    """Loose strokes under the belt, that would float once the legs move."""
    m = cel.al > 128
    keep = nd.binary_dilation(solid(nd.binary_opening(m, iterations=5), 2000), iterations=3)
    row = low - cel.y
    cel.al[row:] = np.where(keep[row:], cel.al[row:], 0)
    lab, n = nd.label(cel.al > 40)
    if n > 1:
        size = nd.sum(cel.al > 40, lab, range(1, n + 1))
        cel.al = np.where(nd.binary_dilation(lab == 1 + size.argmax(), iterations=2), cel.al, 0)
    return cel


def slacks(x0, x1, y, spec):
    """High-waisted trousers for the women: a man's, narrow at the waist and round at the hip."""
    cel = Cel.of("Kopatich", [11])
    cel.al[: 862 - cel.y] = 0
    cel = tidy(cel, 1000)
    recolour(cel, spec, None, [((27, 26, 25), 9, spec["slacks"])])
    im = image(cel.rgb, cel.al).crop((0, 862 - cel.y, cel.al.shape[1], cel.al.shape[0]))
    ax, wide = 829 - cel.x, x1 - x0 + 10
    out = Image.new("RGBA", (im.width, im.height))
    for r in range(im.height):
        t = min(1, r / 130)
        k = wide / 234 * (1 - t) + t * max(0.84, wide / 234)
        # Column x of the new row comes from column ax + (x - ax) / k of the old one.
        row = im.crop((0, r, im.width, r + 1)).transform((im.width, 1), Image.AFFINE, (1 / k, 0, ax - ax / k, 0, 1, 0), Image.BILINEAR)
        out.paste(row, (0, r))
    a = np.array(out).astype(np.float32)
    return Cel(a[..., :3], a[..., 3], (x0 + x1) / 2 - ax, y)


def join(cels):
    """Several pieces, bottom first, as one."""
    x0, y0 = min(c.x for c in cels), min(c.y for c in cels)
    w = max(c.x + c.al.shape[1] for c in cels) - x0
    h = max(c.y + c.al.shape[0] for c in cels) - y0
    im = Image.new("RGBA", (int(w) + 2, int(h) + 2))
    for c in cels:
        im.alpha_composite(image(c.rgb, c.al), (round(c.x - x0), round(c.y - y0)))
    a = np.array(im).astype(np.float32)
    return Cel(a[..., :3], a[..., 3], x0, y0)


def mirror(cel, *points):
    """The piece the other way round, and its points with it."""
    w = cel.al.shape[1]
    out = Cel(cel.rgb[:, ::-1], cel.al[:, ::-1], -cel.x - w, cel.y)
    return out, [(-x, y) for x, y in points]


def stretch(cel, kx, ky, *points):
    im = image(cel.rgb, cel.al)
    im = im.resize((max(1, round(im.width * kx)), max(1, round(im.height * ky))), Image.LANCZOS)
    a = np.array(im).astype(np.float32)
    return Cel(a[..., :3], a[..., 3], cel.x * kx, cel.y * ky), [(x * kx, y * ky) for x, y in points]


def draw_on(cel, lines, colour=(16, 14, 14)):
    im = image(cel.rgb, cel.al)
    strokes(im, [(w, [(x - cel.x, y - cel.y) for x, y in pts]) for w, pts in lines], colour)
    a = np.array(im).astype(np.float32)
    cel.rgb, cel.al = a[..., :3], a[..., 3]


def patch(cel, pts, colour, smooth_=False):
    im = image(cel.rgb, cel.al)
    shape(im, [(x - cel.x, y - cel.y) for x, y in pts], colour, smooth_)
    a = np.array(im).astype(np.float32)
    cel.rgb, cel.al = a[..., :3], a[..., 3]


# ── One person ──


def head(spec):
    h = HEAD[spec["head"]]
    shut = [h["shut"]] if "shut" in h else []
    looks = {"h": h["of"] + shut} | {f"m{i + 1}": h["of"] + [m] for i, m in enumerate(h["mouths"])}
    if "lids" in h:
        looks["b"] = h["of"] + shut + [h["lids"]]
    out, base = {}, None
    neck = h.get("neck") or TORSO[h["on"]]["neck"]
    skin = flesh(Cel.of(h["psd"], h["of"]))
    for name, layers in looks.items():
        cel = Cel.of(h["psd"], layers)
        # Lash and lens smudges that hang outside the face.
        body = nd.binary_dilation(solid(nd.binary_opening(cel.al > 200, iterations=2), 900), iterations=3)
        cel.al = np.where(body, cel.al, 0)
        recolour(cel, spec, skin, spec["hair"])
        extras(cel, spec)
        if base is None:
            base = cel
        else:
            # Only what changes: a small patch to lay over the face.
            d = np.abs(cel.rgb - base.rgb).max(-1) > 6
            ys, xs = np.nonzero(solid(d, 6))
            if not len(ys):
                continue
            a, b, c, e = max(0, xs.min() - 2), max(0, ys.min() - 2), xs.max() + 3, ys.max() + 3
            cel = Cel(cel.rgb[b:e, a:c], cel.al[b:e, a:c], cel.x + a, cel.y + b)
        out[name] = cel
    return out, (neck[0] - spec["at"][0], neck[1] - spec["at"][1])


def extras(cel, spec):
    """What a face wears."""
    dark = (16, 14, 14)
    if spec.get("glasses"):
        # Mr. Kim's, and his years: drawn for his portrait, from that picture's own corner.
        kim = CAST["kim"]
        x0, y0 = 787, 79
        for x, y, rx, ry in kim["glasses"]:
            draw_on(cel, [(5, [(x0 + x + rx * np.cos(a), y0 + y + ry * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 13)])])
        (x, y, rx, _), (x2, y2, rx2, _) = kim["glasses"]
        arms = [(5, [(x2 + rx2, y2 - 6), ((x2 + rx2 + x - rx) / 2, y2 - 10), (x - rx, y - 4)]), (5, [(x + rx, y - 4), (x + rx + 24, y - 6), (324, 172)])]
        draw_on(cel, [(w, [(x0 + a, y0 + b) for a, b in pts]) for w, pts in arms + kim["lines"]])
    if spec.get("shades"):
        patch(cel, [(766, 354), (828, 348), (825, 380), (804, 396), (776, 388)], dark)
        patch(cel, [(748, 360), (764, 357), (764, 384), (754, 382)], dark)
        draw_on(cel, [(7, [(760, 358), (768, 356)]), (7, [(824, 356), (848, 354), (872, 358)])])
        draw_on(cel, [(5, [(782, 380), (796, 362)])], (150, 150, 158))
    if spec.get("hoop"):
        ring = [(614 + 11 * np.cos(a), 318 + 13 * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 13)]
        draw_on(cel, [(11, ring)])
        draw_on(cel, [(5, ring)], (226, 176, 70))
    if spec["head"] == "worker":
        patch(cel, [(1824, 174), (1842, 147), (1933, 163), (1921, 187)], (224, 214, 192))


def torso(spec):
    t = TORSO[spec["torso"]]
    cel = Cel.of(t["psd"], t["of"])
    for pts in t.get("cut", []):
        cel.outside(pts)
    if "waist" in t:
        cel.al[t["waist"] - cel.y :] = 0
    chin = int(t["neck"][1] - cel.y)
    skin = flesh(Cel(cel.rgb[: chin + 20], cel.al[: chin + 20], 0, 0))
    whole = cel.copy()
    recolour(cel, spec, skin, spec["top"], under=chin + 150)
    if "belt" in t and spec["slacks"]:
        # Under the belt it is the same cloth as the legs.
        row = t["belt"] - cel.y
        legs = Cel(whole.rgb[row:], whole.al[row:], 0, 0)
        cel.rgb[row:] = recolour(legs, spec, None, [], spec["slacks"]).rgb
    if spec.get("walkman"):
        # The figure is a press photographer: his camera becomes a cassette player.
        patch(cel, [(556, 634), (652, 640), (648, 692), (554, 686)], (70, 96, 128))
        patch(cel, [(570, 648), (636, 652), (633, 676), (568, 672)], (20, 18, 18))
        for x in (586, 618):
            patch(cel, [(x + 7 * np.cos(a), 662 + 7 * np.sin(a)) for a in np.linspace(0, 6, 10)], (214, 206, 190))
    if spec.get("chain"):
        links = [(628, 530), (640, 556), (660, 572), (678, 556), (690, 528)]
        draw_on(cel, [(11, links)])
        draw_on(cel, [(5, links)], (232, 184, 72))
    if "waist" in t:
        s = slacks(*t["slacks"], t["waist"] - (150 if t.get("side") else 14), spec)
        cel = join([s, cel] if t.get("side") else [cel, s])
    else:
        tidy(cel, t["hip"][0][1] - 30)
    pts = [t["neck"], *t["sh"], *t["hip"]]
    man = "waist" not in t
    if man and spec["slim"] != 1:
        cel, pts = stretch(cel, spec["slim"], 1, *pts)
    return cel, pts, t


def limb(psd, layers, spec, colour, low=34):
    """Two or three pieces of an arm or a leg, each with where it turns and where the next one does."""
    cels = []
    for i in layers:
        c = Cel.of(psd, [i])
        if (psd, i) in CUT:
            c.al[CUT[psd, i] - c.y :] = 0
        cels.append(c)
    return cels


def build(name):
    spec = RAW | PEOPLE[name]
    parts = {}  # name: (cel, pivot, end)
    top, (neck, shn, shf, hipn, hipf), t = torso(spec)
    mid = ((hipn[0] + hipf[0]) / 2, (hipn[1] + hipf[1]) / 2)
    parts["t"] = (top, mid, None)
    bones = dict(neck=neck, sn=shn, sf=shf, hn=hipn, hf=hipf)
    if not rightward(t["psd"], t["of"][0]):
        top, (at,) = mirror(top, mid)
        parts["t"] = (top, at, None)
        bones = {k: (-x, y) for k, (x, y) in bones.items()}
        mid = (-mid[0], mid[1])
    bones = {k: (x - mid[0], y - mid[1]) for k, (x, y) in bones.items()}

    faces, neck = head(spec)
    for k, cel in faces.items():
        p = neck
        if not rightward(HEAD[spec["head"]]["psd"], HEAD[spec["head"]]["of"][0]):
            cel, (p,) = mirror(cel, p)
        parts[k] = (cel, p, None)

    slim = spec["slim"]
    psd, *sides = ARMS[spec["arms"]]
    hpsd, *hands = HANDS[spec["hands"]]
    women = spec["hands"] == "woman"
    for s, layers, hand in zip("nf", sides, hands):
        up, fore = limb(psd, layers, spec, spec["sleeve"])
        a, b = cap(up, 44), cap(fore, 36)
        end = np.flatnonzero((fore.al > 128).any(1))[-1]
        xs = np.flatnonzero(fore.al[end - 14] > 128)
        c = (fore.x + (xs[0] + xs[-1]) / 2, fore.y + end - 10)
        bare = spec["arms"] in ("short", "puff")
        recolour(up, spec, None, [], spec["sleeve"])
        recolour(fore, spec, flesh(fore) if bare else None, [], None if bare else spec["sleeve"])
        own = spec["arms"] in ("short", "puff", "print")
        k = 1 if own else (0.86 if women else 1)
        for key, cel, p, q in ((f"{s}u", up, a, b), (f"{s}f", fore, b, c)):
            cel, (p, q) = stretch(cel, k, 1 if own or not women else 0.95, p, q)
            if not rightward(psd, layers[0]):
                cel, (p, q) = mirror(cel, p, q)
            parts[key] = (cel, p, q)
        for key, i, src in (("o", hand[0], hpsd), ("x", hand[1] or HANDS["man"][1 + "nf".index(s)][1], hpsd if hand[1] else "Timur")):
            cel = Cel.of(src, [i])
            p = cap(cel, 24)
            recolour(cel, spec, flesh(cel), [])
            k = 0.84 if women and src == "Timur" else 1
            cel, (p,) = stretch(cel, k, k, p)
            if not rightward(src, i):
                cel, (p,) = mirror(cel, p)
            parts[s + key] = (cel, p, None)

    psd, near_leg, far_leg, ankles = LEGS
    for s, layers, ankle in zip("nf", (near_leg, far_leg), ankles):
        thigh, shin, shoe = limb(psd, layers, spec, spec["slacks"])
        a, b = cap(thigh, 60), cap(shin, 44)
        recolour(thigh, spec, None, [], spec["slacks"])
        recolour(shin, spec, None, [], spec["slacks"])
        recolour(shoe, spec, None, [], spec["shoes"])
        kx, ky = (0.8, 0.97) if women else (1, 1)
        for key, cel, p, q in ((f"{s}t", thigh, a, b), (f"{s}s", shin, b, ankle), (f"{s}e", shoe, ankle, None)):
            pts = [p, q] if q else [p]
            cel, pts = stretch(cel, kx, ky, *pts)
            cel, pts = mirror(cel, *pts)
            parts[key] = (cel, pts[0], pts[1] if q else None)
    arm = parts["fu"][0]
    cloth = arm.rgb[arm.al > 200]
    save(name, parts, bones, skin=spec["skin"], sleeve=tuple(int(v) for v in np.percentile(cloth, 60, 0)))
    if name.startswith("g-"):
        portrait(name, parts, bones)


def pack(sizes):
    """Shelves, tallest first, about as wide as high."""
    order = sorted(sizes, key=lambda k: -sizes[k][1])
    wide = max(int((sum(w * h for w, h in sizes.values()) * 1.08) ** 0.5), max(w for w, _ in sizes.values()))
    at, x, y, row = {}, 0, 0, 0
    for k in order:
        w, h = sizes[k]
        if x + w > wide:
            x, y, row = 0, y + row, 0
        at[k] = (x, y)
        x, row = x + w, max(row, h)
    return at, (wide, y + row)


BOX = {}


def save(name, parts, bones, **tones):
    small = {}
    for k, (cel, p, q) in parts.items():
        im = image(cel.rgb, cel.al)
        box = im.getbbox()
        im = im.crop(box)
        w, h = max(1, round(im.width * ZOOM)), max(1, round(im.height * ZOOM))
        # Colour is averaged with its alpha, so that no dark rim comes from the empty pixels.
        im = im.resize((w, h), Image.LANCZOS)
        small[k] = (im, (p[0] - cel.x - box[0]) * ZOOM, (p[1] - cel.y - box[1]) * ZOOM, None if q is None else ((q[0] - p[0]) * ZOOM, (q[1] - p[1]) * ZOOM))
    at, size = pack({k: (v[0].width + 2 * PAD, v[0].height + 2 * PAD) for k, v in small.items()})
    atlas = Image.new("RGBA", size)
    out = {}
    for k, (im, px, py, q) in small.items():
        x, y = at[k][0] + PAD, at[k][1] + PAD
        atlas.paste(im, (x, y))
        out[k] = [x, y, im.width, im.height, round(px, 1), round(py, 1)] + ([round(v, 1) for v in q] if q else [])
    os.makedirs(f"{OUT}/body", exist_ok=True)
    atlas.save(f"{OUT}/body/{name}.webp", quality=84, method=6, alpha_quality=90)
    BOX[name] = dict(size=size, **tones, bones={k: [round(v * ZOOM, 1) for v in p] for k, p in bones.items()}, parts=out)
    print(name, size, os.path.getsize(f"{OUT}/body/{name}.webp") // 1024, "KB")


def portrait(name, parts, bones):
    """Head and shoulders, cut and outlined like the other portraits."""
    size, mx, my = 1400, 700, 1000
    im = Image.new("RGBA", (size, size))

    def lay(key, at):
        cel, p, _ = parts[key]
        im.alpha_composite(image(cel.rgb, cel.al), (round(mx + at[0] + cel.x - p[0]), round(my + at[1] + cel.y - p[1])))

    lay("fu", bones["sf"])
    lay("t", (0, 0))
    lay("h", bones["neck"])
    lay("nu", bones["sn"])
    cel, p, _ = parts["h"]
    h, w = cel.al.shape
    x0, y0 = mx + bones["neck"][0] + cel.x - p[0], my + bones["neck"][1] + cel.y - p[1]
    cw = max(w, h) * 1.75
    left, top = x0 + w / 2 - cw / 2, y0 - h * 0.1
    im = im.crop((round(left), round(top), round(left + cw), round(top + cw * 1.09)))
    im = im.resize((476, round(476 * im.height / im.width)), Image.LANCZOS)
    ring = im.getchannel("A").filter(ImageFilter.MaxFilter(11))
    out = Image.new("RGBA", im.size, (18, 17, 16, 0))
    out.putalpha(ring)
    out.alpha_composite(im)
    out.transpose(Image.FLIP_LEFT_RIGHT).save(f"{OUT}/{name}.webp", quality=86, method=6)


def big_hand():
    """The open hand in white, palm and fingers apart, for a counter seen from close: the page gives it its skin."""
    cel = Cel.of("Timur", [13])
    lum = cel.rgb.mean(-1)
    cel.rgb = np.repeat((255 * np.clip((lum - 10) / (np.median(lum[cel.al > 200]) - 14), 0, 1))[..., None], 3, 2)
    gaps = [[(957, 1058), (956, 1085), (951, 1097), (949, 1145)], [(978, 1068), (972, 1092), (966, 1118), (967, 1145)], [(996, 1077), (989, 1097), (985, 1110), (984, 1145)]]
    sides = [[(932, 1056), (930, 1084), (924, 1100), (924, 1145)], *gaps, [(1020, 1080), (1020, 1145)]]
    pieces = {"palm": [(900, 960), (1030, 960), (1020, 1080), (996, 1077), (978, 1068), (957, 1058), (936, 1056), (934, 1086), (900, 1086)]}
    for i, (a, b) in enumerate(zip(sides, sides[1:])):
        up = [(b[0][0] - 1, b[0][1] - 14), (a[0][0] + 1, a[0][1] - 14)]
        pieces[f"f{i}"] = [*a, *b[::-1], *up]
    turns = {"palm": (975, 990), "f0": (942, 1056), "f1": (967, 1062), "f2": (987, 1072), "f3": (1003, 1080)}
    small, x, high = {}, 0, 0
    for k, pts in pieces.items():
        im = Image.new("L", cel.al.shape[::-1], 0)
        ImageDraw.Draw(im).polygon([(px - cel.x, py - cel.y) for px, py in pts], fill=255)
        al = np.minimum(cel.al, np.array(im, np.float32))
        im = image(cel.rgb, np.where(nd.binary_dilation(solid(al > 128, 400), iterations=2), al, 0))
        box = im.getbbox()
        small[k] = (im.crop(box), turns[k][0] - cel.x - box[0], turns[k][1] - cel.y - box[1])
        high = max(high, box[3] - box[1])
    out = {}
    sheet = Image.new("RGBA", (sum(v[0].width + 2 * PAD for v in small.values()), high + 2 * PAD))
    for k, (im, px, py) in small.items():
        sheet.paste(im, (x + PAD, PAD))
        out[k] = [x + PAD, PAD, im.width, im.height, px, py]
        x += im.width + 2 * PAD
    sheet.save(f"{OUT}/body/hand.webp", quality=88, method=6)
    # Where each finger turns, seen from the wrist.
    return {k: v + [turns[k][0] - turns["palm"][0], turns[k][1] - turns["palm"][1]] for k, v in out.items()}


def write_boxes(hand):
    path = f"{OUT}/body/parts.js"
    old = {}
    if os.path.exists(path):
        old = json.loads(re.search(r"export default (\{.*?\n\});", open(path, encoding="utf-8").read(), re.S)[1])
    old |= BOX
    rows = ",\n".join(f'"{k}":{json.dumps(old[k], separators=(",", ":"))}' for k in PEOPLE if k in old)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("// Written by tools/cast/build_bodies.py. Each part: x, y, width, height in the picture, where it turns, and where the next one hangs.\n")
        f.write(f"export default {{\n{rows}\n}};\n")
        f.write(f"export const HAND = {json.dumps(hand, separators=(',', ':'))};\n")


if __name__ == "__main__":
    SRC, OUT = sys.argv[1], sys.argv[2]
    CACHE = os.path.join(SRC, "..", "layers")
    os.makedirs(CACHE, exist_ok=True)
    for who in PEOPLE if len(sys.argv) < 4 else [n for n in sys.argv[3:] if n in PEOPLE]:
        build(who)
    write_boxes(big_hand())
