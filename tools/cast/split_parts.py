"""Splits every figure of the noir pack into a head and a body, cropped to the bust, and lays them out.

    python split_parts.py <folder of the pack's PSD files> <parts folder>
Both pictures of a figure share one box, so build_cast.py can swap heads.
"""
import os, sys, json
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from psd_tools import PSDImage
from PIL import Image, ImageDraw

SRC, OUT = sys.argv[1], sys.argv[2]
FACE = ("голова", "глаза", "брови", "очки", "1", "2", "3", "4")

# figure: (psd, x range)
FIG = {
    "larin": ("Larin", (40, 930)), "lv3": ("LarinVariant3", None),
    "daniel": ("Daniel", None), "daniel2": ("DariaDaniel", (1050, 1560)), "daria": ("DariaDaniel", (350, 900)),
    "durnov": ("Durnov", None), "helen": ("Helen", None), "jakie": ("Jakie", None),
    "journalist": ("Journalist", None), "journalist2": ("Journalist2", None),
    "katrin": ("Katrin", (1150, 1700)), "katrin_side": ("Katrin", (330, 900)),
    "katrin2": ("Katrin2", (1080, 1650)), "katrin2_side": ("Katrin2", (280, 940)),
    "kopatich": ("Kopatich", None), "kopatich_side": ("Kopatich", None),
    "kyzma": ("Kyzma", None), "savelich": ("Savelich", None), "timur": ("Timur", None), "zhdanov": ("Zhdanov", None),
}
SPLIT = {"lv3": 1, "kopatich_side": 0, "kopatich": 1}


def leaves(g):
    for l in g:
        if l.is_group():
            yield from leaves(l)
        else:
            yield l


def one(name):
    psd_name, xr = FIG[name]
    psd = PSDImage.open(f"{SRC}/{psd_name}.psd")
    ls = list(leaves(psd))
    for l in ls:
        if l.name.strip() == "Фон":
            l.visible = False
    # Leaves keep their own state; hidden groups stay hidden.
    state = {id(l): l.visible for l in ls}
    if name in SPLIT:
        mid = psd.width / 2
        xr = (0, int(mid)) if SPLIT[name] == 0 else (int(mid), psd.width)
    is_face = lambda l: l.name.strip().lower().startswith(FACE)
    names = [(l.name.strip(), state[id(l)], l.bbox) for l in ls if is_face(l)]
    for l in ls:
        l.visible = state[id(l)] and is_face(l)
    head = psd.composite(force=True).convert("RGBA")
    for l in ls:
        l.visible = state[id(l)] and not is_face(l)
    body = psd.composite(force=True).convert("RGBA")
    if xr:
        for im in (head, body):
            a = np.array(im); a[:, :xr[0]] = 0; a[:, xr[1]:] = 0
            im.paste(Image.fromarray(a))
    hb = head.getbbox()
    if not hb:
        return name, None, names
    w = int(max(hb[2] - hb[0], hb[3] - hb[1]) * 2.1)
    cx = (hb[0] + hb[2]) // 2
    box = (cx - w // 2, hb[1] - 40, cx - w // 2 + w, hb[1] - 40 + int(w * 1.15))
    head.crop(box).save(f"{OUT}/{name}_head.png")
    body.crop(box).save(f"{OUT}/{name}_body.png")
    return name, (hb[0] - box[0], hb[1] - box[1], hb[2] - box[0], hb[3] - box[1], w), names


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    os.makedirs(OUT, exist_ok=True)
    with ProcessPoolExecutor(2) as ex:
        res = list(ex.map(one, FIG))
    json.dump({n: b for n, b, _ in res}, open(OUT + "/boxes.json", "w"))
    sheet = Image.new("RGB", (11 * 170, 4 * 210), (150, 160, 150))
    d = ImageDraw.Draw(sheet)
    for i, (n, b, _) in enumerate(res):
        if not b:
            print("no head", n); continue
        for k, part in enumerate(("head", "body")):
            im = Image.open(f"{OUT}/{n}_{part}.png"); im.thumbnail((168, 190))
            x, y = i % 11 * 170, (i // 11 * 2 + k) * 210
            sheet.paste(im, (x, y), im); d.text((x + 4, y + 194), f"{n} {part}", fill=(0, 0, 0))
    sheet.save(OUT + "/sheet.png")
    print({n: b for n, b, _ in res})
