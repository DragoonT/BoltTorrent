"""Writes the two download buttons of the README, one for Windows and one for macOS.

    py -3.12 -I -X utf8 tools/brand/buttons.py            docs/media/readme/btn-windows.svg, btn-macos.svg

Built like the badges of the app stores, which everyone reads as "download": the system's mark, a small caption above
and the system's name big below it, since the name is what the eye looks for. Flat like the rest of BoltTorrent's
pictures, with a lip at the bottom instead of a gloss: Windows lemon on a darker lemon, the Mac ink with a lemon rim and
lip. The words are outlines of Inter (the program's own typeface, SIL OFL 1.1), shaped with HarfBuzz, so GitHub shows
them the same everywhere without a font. Needs fontTools and uharfbuzz.
They have one small life: once in the README's round of 12 s the arrow falls out of its round sign and the next one comes in
from above, Windows first, macOS after it, while the picture under them stands still.
"""
import re
import sys
from pathlib import Path

import uharfbuzz as hb
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `-I` leaves the script's folder out
import bolt  # noqa: E402

ROOT = HERE.parent.parent
FONTS = ROOT / "crates/bolttorrent_desktop/assets/fonts"

H, LIP, R = 72, 4, 16          # the whole height with the lip under the face
BODY = H - LIP
PAD, MARK, GAP = 20, 28, 14    # the mark at the left, then the words
TEXT_X = PAD + MARK + GAP
CAPTION, TRACK, CAPTION_Y = 11.5, .08, 26   # small capitals, spaced
NAME, NAME_Y = 26, 51
DOT = 16                       # the round download sign at the right

BUTTONS = {"windows": ("Download for", "Windows"), "macos": ("Download for", "macOS")}
ROUND, FALLS = 12, {"windows": 11.0, "macos": 11.24}   # seconds

# The systems' own marks, 24 x 24, from Simple Icons 16.41.0 (CC0 1.0). They are trademarks of Microsoft and Apple
# and name the system the file is for, nothing more.
MARKS = {
    "windows": "M0,0H11.377V11.372H0ZM12.623,0H24V11.372H12.623ZM0,12.623H11.377V24H0Zm12.623,0H24V24H12.623",
    "macos": "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701",
}

# Each system its own button, both in the colours of the icon: Windows lemon, the Mac the other way round.
# `accent` is the mark and the round sign, `on` the arrow in it; the lemon lip is tools/release-art/kit.css's line.
LOOKS = {
    "windows": {"face": bolt.LEMON, "lip": "#B4BF10", "rim": None, "accent": bolt.INK, "on": bolt.LEMON,
                "name": bolt.INK, "caption": "#4A4F00", "lift": 0},
    "macos": {"face": bolt.INK, "lip": bolt.LEMON, "rim": bolt.LEMON, "accent": bolt.LEMON, "on": bolt.INK,
              "name": bolt.CHALK, "caption": "#A1A1A8", "lift": 1.5},
}


class Face:
    def __init__(self, name):
        data = (FONTS / name).read_bytes()
        self.font = TTFont(FONTS / name)
        self.glyphs = self.font.getGlyphSet()
        self.order = self.font.getGlyphOrder()
        self.upem = self.font["head"].unitsPerEm
        self.hb = hb.Font(hb.Face(data))

    def outline(self, text, size, x, baseline, track=0.0):
        """The text as the `d` of a path, its left edge at x, `track` ems between letters; returns (d, width)."""
        buf = hb.Buffer()
        buf.add_str(text)
        buf.guess_segment_properties()
        hb.shape(self.hb, buf, {"kern": True, "liga": True})
        k = size / self.upem
        pen = SVGPathPen(self.glyphs, ntos=lambda v: f"{v:.2f}".rstrip("0").rstrip("."))
        at, extra = 0, track * self.upem
        infos = list(zip(buf.glyph_infos, buf.glyph_positions))
        for i, (info, pos) in enumerate(infos):
            gx = x + (at + pos.x_offset) * k
            gy = baseline - pos.y_offset * k
            self.glyphs[self.order[info.codepoint]].draw(TransformPen(pen, (k, 0, 0, -k, gx, gy)))
            at += pos.x_advance + (extra if i < len(infos) - 1 else 0)
        return pen.getCommands(), at * k


def button(name, caption, title, faces, W):
    look = LOOKS[name]
    small, big = faces
    cap, _ = small.outline(caption.upper(), CAPTION, TEXT_X, CAPTION_Y, TRACK)
    word, _ = big.outline(title, NAME, TEXT_X, NAME_Y)
    mid = BODY / 2
    k = MARK / 24
    mark = (f'<path transform="translate({PAD} {mid - MARK / 2 - look["lift"]:g}) scale({k:.4f})" '
            f'd="{MARKS[name]}" fill="{look["accent"]}"/>')
    cx = W - PAD - DOT
    sign = (f'<circle cx="{cx}" cy="{mid}" r="{DOT}" fill="{look["accent"]}"/>'
            f'<path d="M{cx} {mid - 7.5}V{mid + 6}M{cx - 5.5} {mid + .5}L{cx} {mid + 6}L{cx + 5.5} {mid + .5}" '
            f'fill="none" stroke="{look["on"]}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>')
    rim = ""
    if look["rim"]:
        rim = (f'<rect x=".75" y=".75" width="{W - 1.5}" height="{BODY - 1.5}" rx="{R - .75}" fill="none" '
               f'stroke="{look["rim"]}" stroke-width="1.5"/>\n')
    label = f"{caption} {title}"
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" '
            f'aria-label="{label}">\n'
            f'<title>{label}</title>\n'
            f'<rect y="{LIP}" width="{W}" height="{BODY}" rx="{R}" fill="{look["lip"]}"/>\n'
            f'<rect width="{W}" height="{BODY}" rx="{R}" fill="{look["face"]}"/>\n'
            f'{rim}'
            f'{mark}\n'
            f'<path d="{cap}" fill="{look["caption"]}"/>\n'
            f'<path d="{word}" fill="{look["name"]}"/>\n'
            f'{sign}\n'
            f'</svg>\n')


def alive(name, x):
    """The arrow of the round sign falls out and comes in again, once in a round."""
    m = re.search(r'(<circle cx="([\d.]+)" cy="([\d.]+)" r="([\d.]+)"[^>]*/>)(<path d="M\2 [^>]*/>)', x)
    assert m, name
    t, at = FALLS[name], lambda s: f"{s / ROUND * 100:.3f}".rstrip("0").rstrip(".") + "%"
    css = (f"@keyframes f{{0%,{at(t)}{{transform:none;animation-timing-function:cubic-bezier(.55,0,.9,.45)}}"
           f"{at(t + .22)}{{transform:translateY(27px);animation-timing-function:step-end}}"
           f"{at(t + .24)}{{transform:translateY(-27px);animation-timing-function:cubic-bezier(.16,.9,.3,1)}}"
           f"{at(t + .72)},to{{transform:none}}}}.f{{animation:f {ROUND}s infinite}}"
           "@media(prefers-reduced-motion:reduce){.f{animation:none}}")
    x = x.replace(m[0], m[1] + f'<g clip-path="url(#c)"><g class="f">{m[5]}</g></g>', 1)
    clip = f'<defs><clipPath id="c"><circle cx="{m[2]}" cy="{m[3]}" r="{m[4]}"/></clipPath></defs>'
    return re.sub(r"(</title>)", lambda _: f"</title><style>{css}</style>{clip}", x, count=1)


def main():
    faces = Face("Inter-SemiBold.ttf"), Face("InterDisplay-Bold.ttf")
    # both buttons as wide as the wider one, so they stand as a pair
    wide = max(max(faces[0].outline(c.upper(), CAPTION, 0, 0, TRACK)[1], faces[1].outline(t, NAME, 0, 0)[1])
               for c, t in BUTTONS.values())
    W = round(TEXT_X + wide + 22 + 2 * DOT + PAD)
    for name, (caption, title) in BUTTONS.items():
        out = ROOT / f"docs/media/readme/btn-{name}.svg"
        out.write_text(alive(name, button(name, caption, title, faces, W)), encoding="utf-8", newline="\n")
        print(out.relative_to(ROOT), W, "x", H)


if __name__ == "__main__":
    main()
