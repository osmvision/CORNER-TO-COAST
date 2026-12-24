"""Draws the gang emblems. python tools/logos/build_logos.py [output folder]

One family: a die-cut badge (paper edge, ink line, the gang's own colour and map pattern) with a
single big symbol in paper white, a printed shadow, and at most one spot colour. Every gang has its
own outline, so they can be told apart at 24 px on the map counters. All paths are drawn here.
"""
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAPER, INK, RED, GOLD = "#f6f1e3", "#121110", "#c8201a", "#e0ab2c"


def pt(cx, cy, r, deg):
    a = math.radians(deg)
    return f"{cx + r * math.cos(a):.1f} {cy + r * math.sin(a):.1f}"


def poly(points):
    return "M" + " L".join(points) + " Z"


def star(cx, cy, big, small, n):
    return poly([pt(cx, cy, big if i % 2 == 0 else small, -90 + i * 180 / n) for i in range(2 * n)])


def scallop(r, n, bump):
    step = 360 / n
    d = f"M{pt(60, 60, r, -90 - step / 2)}"
    for i in range(n):
        d += f" A{bump} {bump} 0 0 1 {pt(60, 60, r, -90 + step * (i + 0.5))}"
    return d + " Z"


def saw(r, n, tooth):
    d = []
    for i in range(n):
        a = i * 360 / n
        d += [pt(60, 60, r + tooth, a), pt(60, 60, r, a + 7)]
    return poly(d)


CIRCLE = "M60 9 A51 51 0 1 1 59.9 9 Z"


def fill(d, color=PAPER, w=4.5):
    """A shape with its printed shadow and ink line."""
    return (f'<path d="{d}" fill="{INK}" stroke="{INK}" stroke-width="{w}" transform="translate(2.5 3)"/>'
            f'<path d="{d}" fill="{color}" stroke="{INK}" stroke-width="{w}"/>')


def line(d, w, color=PAPER, edge=4.5):
    """A thick stroke with an ink line round it."""
    a = f'<path d="{d}" fill="none" stroke-linecap="round"'
    return (f'{a} stroke="{INK}" stroke-width="{w + 2 * edge}" transform="translate(1.5 2)"/>'
            f'{a} stroke="{color}" stroke-width="{w}"/>')


def ink(d, w=4):
    return f'<path d="{d}" fill="none" stroke="{INK}" stroke-width="{w}" stroke-linecap="round"/>'


def solid(d, color=INK):
    return f'<path d="{d}" fill="{color}"/>'


def dot(x, y, r, color=INK):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{color}"/>'


def turn(deg, x, y, body):
    return f'<g transform="rotate({deg} {x} {y})">{body}</g>'


WRENCH = "M50 13 C36 18 32 34 40 44 C44 48 52 50 52 55 V96 A8 8 0 0 0 68 96 V55 C68 50 76 48 80 44 C88 34 84 18 70 13 V31 L60 37 L50 31 Z"

EMBLEMS = {
    # The empty chair at the head of the table.
    "table": (CIRCLE,
        fill("M33 78 H45 V104 H37 Z M87 78 H75 V104 H83 Z")
        + fill("M36 72 V34 Q36 23 47 23 Q54 22 60 13 Q66 22 73 23 Q84 23 84 34 V72 Z")
        + solid("M46 66 V39 Q46 33 52 33 H68 Q74 33 74 39 V66 Z", RED)
        + fill("M21 54 H36 V74 H25 V63 H21 Z M99 54 H84 V74 H95 V63 H99 Z", GOLD, 4)
        + fill("M25 69 H95 L91 83 H29 Z")),
    # An anchor that wears the crown, on a cargo placard.
    "harbor": ("M60 8 L112 60 L60 112 L8 60 Z",
        line("M60 40 V88 M45 51 H75 M33 65 Q36 88 60 90 Q84 88 87 65", 9)
        + fill("M24 70 L33 55 L43 69 Z M96 70 L87 55 L77 69 Z", PAPER, 3)
        + fill("M44 38 L40 19 L51 27 L60 14 L69 27 L80 19 L76 38 Z", GOLD)),
    # A watchman's lantern.
    "common": ("M39 9 H81 L111 39 V81 L81 111 H39 L9 81 V39 Z",
        line("M48 27 A12 12 0 0 1 72 27", 5, PAPER, 4)
        + fill("M30 46 L50 26 H70 L90 46 Z")
        + fill("M36 46 H84 V86 H36 Z")
        + solid("M60 49 C75 64 73 82 60 83 C47 82 45 64 60 49 Z", RED)
        + fill("M30 86 H90 V98 H30 Z")),
    # Crossed wrenches under a halo, on a nut.
    "saints": ("M34 13 H86 L113 60 L86 107 H34 L7 60 Z",
        '<g transform="translate(60 66) scale(.86) translate(-60 -60)">'
        + turn(-45, 60, 58, fill(WRENCH)) + turn(45, 60, 58, fill(WRENCH)) + "</g>"
        + '<g fill="none"><ellipse cx="60" cy="29" rx="19" ry="7" stroke="' + INK + '" stroke-width="13"/>'
        + '<ellipse cx="60" cy="29" rx="19" ry="7" stroke="' + GOLD + '" stroke-width="5.5"/></g>'),
    # The ballot goes in already marked; the lake runs along the box.
    "lakeshore": ("M24 9 H96 A15 15 0 0 0 111 24 V96 A15 15 0 0 0 96 111 H24 A15 15 0 0 0 9 96 V24 A15 15 0 0 0 24 9 Z",
        turn(-7, 60, 40, fill("M40 14 H80 V70 H40 Z") + f'<path d="M50 24 L70 46 M70 24 L50 46" stroke="{RED}" stroke-width="8" stroke-linecap="round"/>')
        + fill("M26 66 H94 V101 H26 Z") + fill("M20 57 H100 V69 H20 Z")
        + ink("M31 85 Q38 77 45 85 T60 85 T75 85 T89 85", 5)),
    # A flamingo at the door of a deco nightclub.
    "coral": ("M14 110 V47 H25 V33 H38 V21 H49 V10 H71 V21 H82 V33 H95 V47 H106 V110 Z",
        line("M65 80 V106 M65 92 L77 99", 4.5, PAPER, 3.5)
        + fill("M44 70 C46 54 74 50 98 74 C88 92 48 94 44 70 Z")
        + line("M50 72 C38 56 66 50 60 34 C57 25 45 25 43 35", 9)
        + fill("M39 33 L27 45 L33 51 L46 42 Z", RED, 3.5)
        + ink("M66 74 Q78 72 86 76", 4) + dot(48, 32, 2.6)),
    # A second-line parasol, caught mid-dance.
    "second": (scallop(46, 12, 13),
        turn(-16, 60, 60,
            line("M60 56 V92 Q60 101 68 100 Q75 99 74 91", 6)
            + fill("M16 62 A44 44 0 0 1 104 62 Q97 53 89.500 62 Q82 53 74.500 62 Q67.500 53 60 62 Q52.500 53 45.500 62 Q38 53 30.500 62 Q23 53 16 62 Z".replace("00 ", " "))
            + solid("M60 19 C38 24 31 42 30.500 60 Q38 53 45.500 60 C46 42 50 28 60 19 Z", GOLD)
            + solid("M60 19 C82 24 89 42 89.500 60 Q82 53 74.500 60 C74 42 70 28 60 19 Z", GOLD)
            + ink("M60 18 C38 24 31 42 30.500 60 M60 18 C50 28 46 42 45.500 60 M60 18 C70 28 74 42 74.500 60 M60 18 C82 24 89 42 89.500 60", 3)
            + line("M60 16 V10", 4, RED, 3))),
    # A crown over a spinning record, on a highway shield.
    "crown": ("M22 11 Q41 21 60 10 Q79 21 98 11 Q118 40 106 68 Q96 97 60 112 Q24 97 14 68 Q2 40 22 11 Z",
        f'<circle cx="60" cy="74" r="28" fill="{INK}" stroke="{PAPER}" stroke-width="3"/>'
        + "".join(f'<circle cx="60" cy="77" r="{r}" fill="none" stroke="{PAPER}" stroke-opacity=".55" stroke-width="1.6"/>' for r in (16, 21))
        + dot(60, 77, 11, PAPER) + dot(60, 77, 3)
        + fill("M31 58 L23 27 L42 40 L60 17 L78 40 L97 27 L89 58 Z")
        + ink("M34 50 H86", 3.5) + dot(60, 38, 4, RED)),
    # The jug in the hollow between two ridges.
    "hollow": ("M8 111 V62 L27 31 L40 43 L60 9 L80 43 L93 31 L112 62 V111 Z",
        line("M72 60 C94 52 98 78 80 82", 6)
        + fill("M50 40 H70 V56 C88 62 90 86 82 101 H38 C30 86 32 62 50 56 Z")
        + fill("M53 29 H67 V41 H53 Z", GOLD)
        + f'<path d="M40 73 L49 84 M49 73 L40 84 M55.500 73 L64.500 84 M64.500 73 L55.500 84 M71 73 L80 84 M80 73 L71 84" stroke="{RED}" stroke-width="5" stroke-linecap="round"/>'),
    # Oil inside the star.
    "lonestar": (star(60, 63.5, 55, 29, 5),
        f'<path d="M60 31 C74 51 82 62 82 75 A22 22 0 0 1 38 75 C38 62 46 51 60 31 Z" fill="{INK}" stroke="{PAPER}" stroke-width="5"/>'
        + f'<path d="M48 76 A12 12 0 0 0 59 87" fill="none" stroke="{PAPER}" stroke-width="5" stroke-linecap="round"/>'),
    # A saguaro against the sun, in the middle of a casino chip.
    "desert": (CIRCLE,
        "".join(turn(30 + i * 60, 60, 60, f'<path d="M49 9.500 H71 V23 H49 Z" fill="{INK}"/>') for i in range(6))
        + f'<circle cx="60" cy="60" r="37" fill="{PAPER}" stroke="{INK}" stroke-width="4.500"/>'
        + dot(60, 54, 23, RED)
        + f'<path d="M60 92 V36 M60 74 H43 V56 M60 66 H77 V48" fill="none" stroke="{INK}" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/>'
        + solid("M34 86 H86 Q76 97 60 97 Q44 97 34 86 Z")),
    # A low car under a big sun, on a licence plate.
    "sunset": ("M18 19 H102 A10 10 0 0 1 112 29 V91 A10 10 0 0 1 102 101 H18 A10 10 0 0 1 8 91 V29 A10 10 0 0 1 18 19 Z",
        f'<circle cx="60" cy="58" r="33" fill="{GOLD}" stroke="{INK}" stroke-width="4.500"/>'
        + ink("M31 46 H89 M29 56 H91", 3.5)
        + f'<path d="M13 84 V76 Q15 69 30 67 L42 54 Q45 51 51 51 H70 Q77 51 82 55 L95 67 Q107 69 107 77 V84 Z" fill="{INK}" stroke="{PAPER}" stroke-width="4" stroke-linejoin="round"/>'
        + solid("M41 66 L48 57 H57 V66 Z M62 66 V57 H71 Q75 57 78 60 L84 66 Z", PAPER)
        + "".join(f'<circle cx="{x}" cy="84" r="9.500" fill="{PAPER}" stroke="{INK}" stroke-width="5"/>' for x in (34, 85))),
    # The light over the fog bank.
    "fog": ("M60 7 C88 7 103 32 103 60 C103 88 88 113 60 113 C32 113 17 88 17 60 C17 32 32 7 60 7 Z",
        f'<path d="M58 35 L23 25 L20.500 48 Z M62 35 L97 25 L99.500 48 Z" fill="{PAPER}" fill-opacity=".85" clip-path="url(#c)"/>'
        + fill("M49 46 H71 L77 98 H43 Z")
        + solid("M47.500 60 H72.500 L74 72 H46 Z") + solid("M45 84 H75 L76.500 95 H43.500 Z")
        + fill("M50 29 H70 V44 H50 Z", RED) + fill("M44 29 L60 14 L76 29 Z") + fill("M43 42 H77 V49 H43 Z")
        + f'<path d="M24 92 Q30 82 41 88 Q48 80 58 88 Q68 80 77 88 Q90 82 96 92 Q86 111 60 111 Q34 111 24 92 Z" fill="{PAPER}" stroke="{INK}" stroke-width="4"/>'),
    # A fir in the saw's teeth.
    "timber": (saw(43.5, 14, 9),
        fill("M52 84 H68 V100 H52 Z", RED)
        + fill("M60 14 L81 44 H72 L88 65 H78 L95 87 H25 L42 65 H32 L48 44 H39 Z")
        + solid("M60 18 L78 42.500 H68 L84 63 H74 L90 85 H60 Z M60 18".split(" M60 18")[0], "#cfc8b4")),
    # An iron horse's head in a horseshoe.
    "horse": ("M31 111 C10 88 2 52 20 29 C31 14 46 8 60 8 C74 8 89 14 100 29 C118 52 110 88 89 111 Z",
        "".join(dot(x, y, 3, PAPER) for x, y in ((17, 62), (19, 45), (28, 30), (103, 62), (101, 45), (92, 30)))
        + fill("M40 101 C41 87 53 80 53 69 C46 75 41 74 34 78 C27 80 23 73 26 66 L41 43 C44 33 51 29 58 27 L59 14 L70 25 C86 32 93 50 91 70 C90 82 87 91 89 101 Z")
        + ink("M72 34 L82 28 M80 46 L91 42 M83 60 L94 59 M82 75 L92 77", 5)
        + dot(54, 45, 4.5, RED) + dot(32, 70, 2.4) + ink("M55 72 Q66 70 68 58", 4)),
    # A barge going through under the arch.
    "gateway": ("M12 111 V60 A48 48 0 0 1 108 60 V111 Z",
        line("M27 103 C30 48 44 25 60 25 C76 25 90 48 93 103", 11)
        + fill("M46 66 H74 V80 H46 Z", RED)
        + fill("M31 79 H89 L82 95 H38 Z")
        + f'<path d="M12 101 Q20 93 28 101 T44 101 T60 101 T76 101 T92 101 T108 101 V111 H12 Z" fill="{INK}"/>'
        + f'<path d="M14 105 Q20 98 28 105 T44 105 T60 105 T76 105 T92 105 T107 105" fill="none" stroke="{PAPER}" stroke-width="2.500"/>'),
}


def pattern(kind, shape):
    lines = {
        "Lines": "".join(f"M0 {y} H120 " for y in range(6, 120, 9)),
        "Cross": "".join(f"M{x} 0 L{x + 120} 120 M{x + 120} 0 L{x} 120 " for x in range(-108, 120, 18)),
    }.get(kind)
    if lines:
        return f'<path d="{lines.strip()}" stroke="{INK}" stroke-opacity=".2" stroke-width="2" clip-path="url(#c)"/>'
    if kind == "Dots":
        return ('<path d="' + "".join(f"M{x + (y // 9 % 2) * 4.5:g} {y} h.01 " for y in range(6, 120, 9) for x in range(4, 120, 9)).strip()
                + f'" stroke="{INK}" stroke-opacity=".2" stroke-width="3.5" stroke-linecap="round" clip-path="url(#c)"/>')
    return ""


def badge(name, color, kind, shape, symbol):
    body = pattern(kind, shape)
    clip = f'<clipPath id="c"><path d="{shape}"/></clipPath>' if body else ""
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120" role="img" aria-label="{name}"><title>{name}</title>{clip}'
           f'<g stroke-linejoin="round"><path d="{shape}" fill="{PAPER}" stroke="{PAPER}" stroke-width="14"/>'
           f'<path d="{shape}" fill="{color}" stroke="{INK}" stroke-width="7"/>{body}{symbol}</g></svg>\n')
    return re.sub(r"(\.\d)00\b", r"\1", svg)


# The player's own: the stoop where it started, a door, and one star.
YOU = ("M12 12 H108 V84 L60 112 L12 84 Z",
       fill("M43 38 H77 V72 H43 Z") + solid("M53 46 H67 V72 H53 Z", INK) + dot(63.5, 60, 2, GOLD)
       + fill("M36 70 H84 V79 H36 Z M29 79 H91 V88 H29 Z", PAPER, 4)
       + fill(star(60, 25, 11, 4.6, 5), GOLD, 3.5))


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "public/logos"
    out.mkdir(parents=True, exist_ok=True)
    text = (ROOT / "data/factions.ron").read_text(encoding="utf-8")
    gangs = re.findall(r'id: "(\w+)", name: \(en: "([^"]+)".*?ink: "(#\w+)", pattern: (\w+)', text, re.S)
    assert {g[0] for g in gangs} == set(EMBLEMS), "every gang has one emblem"
    for gid, name, color, kind in gangs:
        (out / f"{gid}.svg").write_text(badge(name, color, kind, *EMBLEMS[gid]), encoding="utf-8", newline="\n")
    (out / "you.svg").write_text(badge("Your crew", RED, "Solid", *YOU), encoding="utf-8", newline="\n")
    print(len(gangs) + 1, "emblems")


if __name__ == "__main__":
    main()
