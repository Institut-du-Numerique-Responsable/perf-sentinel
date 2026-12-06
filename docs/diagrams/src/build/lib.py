"""Small SVG builder for the documentation diagrams (build tool, not shipped).

Every colour is a theme token, so one drawing function yields the light and
the dark figure. Geometry follows the diagram-design rules: 4px grid for
boxes, orthogonal connectors with r=8 arcs, labels on opaque masks.
"""
from __future__ import annotations

import html
import json
import math
import pathlib
import re

SANS = "'DM Sans', system-ui, -apple-system, 'Segoe UI', sans-serif"
MONO = "'JetBrains Mono', ui-monospace, Menlo, Consolas, 'DejaVu Sans Mono', monospace"

# Perf Sentinel brand, read from report/html/html_template.html (dashboard
# tokens), darkened or lightened where a role needs 4.5:1 text contrast.
THEMES = {
    "light": dict(
        paper="#ffffff", zone="#f4f7f5", zone_stroke="#dfe6e1", node="#ffffff",
        node_stroke="#7b8a81", ink="#20261f", muted="#4f6357", soft="#5f6b64",
        accent="#107a56", tint="#e3f3ec", link="#1f5e9e", conn="#4f6357",
        grid="#e3e8e5", band="#eef2ef", band_stroke="#9aa79f",
        chip="#eef1ef", chip_stroke="#d3dad5",
    ),
    "dark": dict(
        paper="#141a17", zone="#1a211d", zone_stroke="#2b352e", node="#212a25",
        node_stroke="#7f9187", ink="#e8ede9", muted="#a9b9b0", soft="#97a59d",
        accent="#3ecf9d", tint="#173a2d", link="#8fc0f5", conn="#a9b9b0",
        grid="#27302b", band="#1f2723", band_stroke="#5f6f66",
        chip="#2d3730", chip_stroke="#3b473f",
    ),
}

# Code spans: `...` in a label renders as a code chip, the dashboard's inline
# code (surface-3 fill, border-2 hairline, mono ink). Never translated.
CODE = re.compile(r"`([^`]*)`")
CHIP_PAD = 4
PUNCT = re.compile(r"[\s,;:/·()]*")
# Advance widths in em of every label character in the four embedded faces,
# measured by measure_fonts.mjs, so a chip lands right after the text before it.
METRICS = json.loads((pathlib.Path(__file__).resolve().parent / "metrics.json").read_text())
# Ink extent of the chip face over printable ASCII, in em (tallest `$`, `(`,
# `/`, `[`; deepest `g`, `p`, `y`), and the margin left above and below it.
CHIP_INK = METRICS["JetBrains Mono|400|ink"]
CHIP_PAD_V = 0.14
# Clear space kept between two chips on consecutive lines, in px.
CHIP_GAP = 3


def chip_height(size: float) -> float:
    """Height of a chip on a line of the given font size."""
    csize = min(size, 11)
    return (CHIP_INK["ascent"] + CHIP_INK["descent"] + 2 * CHIP_PAD_V) * csize


def chip_shift(text: str, csize: float) -> float:
    """Baseline offset that centres the ink of `text` (the chips of one line)
    in the chip box, which is sized for the tallest and deepest glyphs: an
    x-height-only identifier would otherwise sit low."""
    glyphs = CHIP_INK["glyphs"]
    marks = [glyphs.get(ch, (CHIP_INK["ascent"], CHIP_INK["descent"])) for ch in text if not ch.isspace()]
    if not marks:
        return 0.0
    asc = max(a for a, _ in marks)
    desc = max(d for _, d in marks)
    return ((CHIP_INK["descent"] - CHIP_INK["ascent"]) - (desc - asc)) / 2 * csize

# Type ramp for figures read inside GitHub docs, where an <img> is scaled to
# about 0.85 of its viewBox width.
STYLES = {
    "eyebrow": dict(font=MONO, size=11, weight=500, ls=0.14, fill="muted", upper=True, lh=16),
    "tag": dict(font=MONO, size=10, weight=500, ls=0.08, fill="muted", upper=True, lh=16),
    "name": dict(font=SANS, size=13, weight=600, fill="ink", lh=19),
    "body": dict(font=SANS, size=11.5, weight=400, fill="muted", lh=16),
    "bodyink": dict(font=SANS, size=11.5, weight=400, fill="ink", lh=16),
    "mono": dict(font=MONO, size=11, weight=400, fill="ink", lh=16),
    "monom": dict(font=MONO, size=11, weight=400, fill="muted", lh=16),
    "alabel": dict(font=MONO, size=10, weight=500, ls=0.06, fill="soft", upper=True, lh=14),
    "note": dict(font=SANS, size=11.5, weight=400, fill="muted", italic=True, lh=16),
    "big": dict(font=MONO, size=15, weight=500, fill="ink", lh=22),
    "value": dict(font=MONO, size=13, weight=500, fill="ink", lh=19),
}


def esc(s: str) -> str:
    return html.escape(s, quote=False)


def width(s: str, style: str) -> float:
    """Width budget of the skill: 0.60em sans, 0.62em mono, plus tracking."""
    st = STYLES[style]
    em = 0.62 if st["font"] == MONO else 0.60
    return len(s) * st["size"] * (em + st.get("ls", 0.0))


def measure(s: str, font: str, weight: int, size: float, ls: float = 0.0) -> float:
    """Rendered width in px, from the measured advances (kerning left out)."""
    table = METRICS[f"{'DM Sans' if font == SANS else 'JetBrains Mono'}|{weight}"]
    missing = sorted({ch for ch in s if ch not in table})
    if missing:
        # A guessed width would misplace every chip after it on the line.
        raise KeyError(f"no advance width for {missing!r} in metrics.json: run measure_fonts.mjs again")
    return sum(table[ch] for ch in s) * size + len(s) * size * ls


def fmt(v: float) -> str:
    return f"{v:.2f}".rstrip("0").rstrip(".")


# A decimal point between digits, not in a version tag such as "v1.0".
DECIMAL = re.compile(r"(?<![\w.])(\d+)\.(\d+)")


class Fig:
    def __init__(self, theme: str, prefix: str, lang: str = "en", fr: dict | None = None):
        self.T = THEMES[theme]
        self.theme = theme
        self.p = prefix
        self.lang = lang
        self.fr = fr or {}
        self.layers: dict[str, list[str]] = {k: [] for k in ("zones", "under", "wires", "labels", "nodes", "top")}

    def c(self, key: str) -> str:
        return self.T.get(key, key)

    # -- language ---------------------------------------------------------
    def t(self, s: str) -> str:
        """The French of an English label. Formulas map to themselves in the
        module's table and `code` spans are never translated, so a label made
        of code spans and symbols needs no entry; any other label missing from
        the table fails the build. French takes decimal commas, outside code."""
        if self.lang == "en":
            return s
        if s in self.fr:
            v = self.fr[s]
        elif re.search(r"[A-Za-z]", CODE.sub("", s)) is None:
            v = s
        else:
            raise KeyError(f"no French for {s!r}")
        parts = CODE.split(v)
        return "`".join(p if i % 2 else DECIMAL.sub(r"\1,\2", p) for i, p in enumerate(parts))

    def lines(self, lines):
        """Node lines in the figure's language, a translation holding a line
        break becoming several lines of the same style."""
        out = []
        for ln in lines:
            if ln[0] == "gap":
                out.append(ln)
            elif ln[0] == "row":
                # A left text that wraps continues under the row, in its style.
                first, *rest = self.t(ln[2]).split("\n")
                out.append(("row", ln[1], first, ln[3], self.t(ln[4])))
                out.extend((ln[1], part) for part in rest)
            else:
                out.extend((ln[0], part) + tuple(ln[2:]) for part in self.t(ln[1]).split("\n"))
        return out

    # -- text -------------------------------------------------------------
    def text(self, x, y, s, style, anchor="start", fill=None, layer="nodes", weight=None, translated=False):
        if not translated:
            s = self.t(s)
        if "`" in s:
            self.code_text(x, y, s, style, anchor, fill, layer, weight)
            return
        st = STYLES[style]
        s2 = s.upper() if st.get("upper") else s
        attrs = [
            f'x="{fmt(x)}"', f'y="{fmt(y)}"',
            f'fill="{self.c(fill or st["fill"])}"',
            f'font-family="{st["font"]}"', f'font-size="{fmt(st["size"])}"',
            f'font-weight="{weight or st["weight"]}"',
        ]
        if st.get("ls"):
            attrs.append(f'letter-spacing="{st["ls"]}em"')
        if st.get("italic"):
            attrs.append('font-style="italic"')
        if anchor != "start":
            attrs.append(f'text-anchor="{anchor}"')
        self.layers[layer].append(f"<text {' '.join(attrs)}>{esc(s2)}</text>")

    def text_lines(self, x, y, lines, style, layer="nodes"):
        """Free lines already in the figure's language, the first baseline at
        y, one line height apart, plus the room stacked chips need."""
        for i, (s, (extra, lh)) in enumerate(zip(lines, self.pitches([(style, s) for s in lines]))):
            y += extra + (lh if i else 0)
            self.text(x, y, s, style, layer=layer, translated=True)
        return y

    def code_text(self, x, y, s, style, anchor, fill, layer, weight):
        """A line mixing text and `code` spans. Each span is placed from the
        measured widths of what precedes it; a code span sits on a chip, in
        mono ink at most 11px, and is never uppercased."""
        st = STYLES[style]
        weight = weight or st["weight"]
        csize = min(st["size"], 11)
        parts = [(i % 2 == 1, p) for i, p in enumerate(CODE.split(s)) if p]
        assert parts and "`" not in "".join(p for _, p in parts), f"unbalanced backticks in {s!r}"

        def plain(t):
            return t.upper() if st.get("upper") else t

        def font_of(t):
            # Between chips, bare punctuation in a mono line takes the sans face:
            # a mono comma and space would leave wide gaps between the chips.
            return SANS if st["font"] == MONO and PUNCT.fullmatch(t) else st["font"]

        widths = [measure(p, MONO, 400, csize) + 2 * CHIP_PAD if code
                  else measure(plain(p), font_of(p), weight if font_of(p) == st["font"] else 400,
                               st["size"], st.get("ls", 0.0))
                  for code, p in parts]
        total = sum(widths)
        # A chip at the edge keeps its text aligned with the lines around it.
        lead = CHIP_PAD if parts[0][0] else 0
        trail = CHIP_PAD if parts[-1][0] else 0
        cx = {"start": x - lead, "end": x - total + trail, "middle": x - total / 2}[anchor]
        # The chip wraps the face's ink extent with the same margin above and
        # below, so tall glyphs (`/`, `*`, brackets) never touch its border.
        chip_top = y - (CHIP_INK["ascent"] + CHIP_PAD_V) * csize
        chip_h = (CHIP_INK["ascent"] + CHIP_INK["descent"] + 2 * CHIP_PAD_V) * csize
        # One offset for every chip of the line, from their joint ink: a lone
        # chip is centred on its own glyphs, a row of chips keeps one baseline.
        shift = chip_shift("".join(p for code, p in parts if code), csize)
        for (code, p), w in zip(parts, widths):
            if code:
                self.layers[layer].append(
                    f'<rect x="{fmt(cx)}" y="{fmt(chip_top)}" width="{fmt(w)}" '
                    f'height="{fmt(chip_h)}" rx="3" fill="{self.c("chip")}" '
                    f'stroke="{self.c("chip_stroke")}" stroke-width="0.8"/>')
                self.layers[layer].append(
                    f'<text x="{fmt(cx + CHIP_PAD)}" y="{fmt(y + shift)}" fill="{self.c("ink")}" '
                    f'font-family="{MONO}" font-size="{fmt(csize)}" font-weight="400">{esc(p)}</text>')
            else:
                face = font_of(p)
                attrs = [f'x="{fmt(cx)}"', f'y="{fmt(y)}"', f'fill="{self.c(fill or st["fill"])}"',
                         f'font-family="{face}"', f'font-size="{fmt(st["size"])}"',
                         f'font-weight="{weight if face == st["font"] else 400}"']
                if st.get("ls"):
                    attrs.append(f'letter-spacing="{st["ls"]}em"')
                if st.get("italic"):
                    attrs.append('font-style="italic"')
                # Edge spaces carry width only: keep them in the text so copy reads right.
                self.layers[layer].append(f'<text {" ".join(attrs)} xml:space="preserve">{esc(plain(p))}</text>')
            cx += w

    # -- containers -------------------------------------------------------
    def zone(self, x, y, w, h, title, sub=None, sub_style="body"):
        zones = self.layers["zones"]
        zones.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" '
                 f'fill="{self.c("zone")}" stroke="{self.c("zone_stroke")}" stroke-width="1"/>')
        # Zone captions are painted with the zones, before any wire.
        self.text(x + 20, y + 26, title, "eyebrow", layer="zones")
        if sub:
            self.text(x + 20, y + 44, sub, sub_style, layer="zones")

    @staticmethod
    def pitches(lines):
        """(space before, line height) of each line. Two consecutive lines both
        carrying a chip get the space their chips need to stay CHIP_GAP apart."""
        out, prev_chip = [], False
        for ln in lines:
            if ln[0] == "gap":
                out.append((0, ln[1]))
                prev_chip = False
                continue
            style = ln[1] if ln[0] == "row" else ln[0]
            chip = "`" in (ln[2] + ln[4] if ln[0] == "row" else ln[1])
            lh = STYLES[style]["lh"]
            extra = max(0, math.ceil(chip_height(STYLES[style]["size"]) + CHIP_GAP - lh)) if chip and prev_chip else 0
            out.append((extra, lh))
            prev_chip = chip
        return out

    @staticmethod
    def content(lines):
        return sum(extra + lh for extra, lh in Fig.pitches(lines))

    def height(self, lines, pad=12):
        return int(-(-(pad + self.content(self.lines(lines)) + pad - 4) // 4) * 4)

    def node(self, x, y, w, lines, kind="step", h=None, pad=12, align="start"):
        """lines: (style, text) or ("row", left_style, left, right_style, right)."""
        if h is None:
            h = self.height(lines, pad)
        lines = self.lines(lines)
        content = self.content(lines)
        nodes = self.layers["nodes"]
        fill, stroke, sw = {
            "step": (self.c("node"), self.c("node_stroke"), 1),
            "focal": (self.c("tint"), self.c("accent"), 1.4),
            "soft": (self.c("node"), self.c("node_stroke"), 1),
        }[kind]
        dash = ' stroke-dasharray="4,3"' if kind == "soft" else ""
        nodes.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{self.c("paper")}"/>')
        nodes.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{fill}" '
                 f'stroke="{stroke}" stroke-width="{sw}"{dash}/>')
        cy = y + (h - content) / 2
        for ln, (extra, _) in zip(lines, self.pitches(lines)):
            if ln[0] == "gap":
                cy += ln[1]
                continue
            cy += extra
            if ln[0] == "row":
                _, ls, lt, rs, rt = ln
                lh = STYLES[ls]["lh"]
                base = cy + lh - 4
                self.text(x + pad + 4, base, lt, ls, translated=True)
                self.text(x + w - pad - 4, base, rt, rs, anchor="end", translated=True)
            else:
                style, s = ln[0], ln[1]
                fill_override = ln[2] if len(ln) > 2 else None
                lh = STYLES[style]["lh"]
                base = cy + lh - 4
                if align == "middle":
                    self.text(x + w / 2, base, s, style, anchor="middle", fill=fill_override, translated=True)
                else:
                    self.text(x + pad + 4, base, s, style, fill=fill_override, translated=True)
            cy += lh
        return x, y, w, h

    # -- connectors -------------------------------------------------------
    def wire(self, pts, color="conn", dashed=False, arrow=True, r=8, stroke_width=1.2, layer="wires"):
        d = rounded(pts, r)
        marker = f' marker-end="url(#{self.p}-arrow{"-accent" if color == "accent" else ""})"' if arrow else ""
        dash = ' stroke-dasharray="5,4"' if dashed else ""
        self.layers[layer].append(
            f'<path d="{d}" fill="none" stroke="{self.c(color)}" stroke-width="{stroke_width}"{dash}{marker}/>')

    def label(self, x, y, s, anchor="middle", bg="paper", style="alabel"):
        """Arrow label centred on (x, y) baseline-adjusted, on an opaque mask."""
        s = self.t(s)
        w = width(s, style) + 10
        h = 16
        if anchor == "middle":
            rx = x - w / 2
        elif anchor == "start":
            rx = x
        else:
            rx = x - w
        self.layers["labels"].append(
            f'<rect x="{fmt(rx)}" y="{fmt(y - h / 2)}" width="{fmt(w)}" height="{h}" rx="2" fill="{self.c(bg)}"/>')
        tx = rx + w / 2
        self.text(tx, y + 3.6, s, style, anchor="middle", layer="labels", translated=True)

    def raw(self, s, layer="nodes"):
        self.layers[layer].append(s)

    # -- output -----------------------------------------------------------
    def svg(self, w, h, title, desc):
        p = self.p
        defs = (
            f'<marker id="{p}-arrow" markerWidth="8" markerHeight="6" refX="7" refY="3" orient="auto">'
            f'<polygon points="0 0, 8 3, 0 6" fill="{self.c("conn")}"/></marker>'
            f'<marker id="{p}-arrow-accent" markerWidth="8" markerHeight="6" refX="7" refY="3" orient="auto">'
            f'<polygon points="0 0, 8 3, 0 6" fill="{self.c("accent")}"/></marker>'
        )
        body = []
        for k in ("zones", "under", "wires", "labels", "nodes", "top"):
            if self.layers[k]:
                body.append(f"<!-- {k} -->")
                body.extend(self.layers[k])
        inner = "\n          ".join(body)
        return (
            f'<svg viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg" role="img" '
            f'aria-labelledby="{p}-title {p}-desc">\n'
            f'          <title id="{p}-title">{esc(title)}</title>\n'
            f'          <desc id="{p}-desc">{esc(desc)}</desc>\n'
            f'          <defs>{defs}</defs>\n'
            f'          <rect width="100%" height="100%" fill="{self.c("paper")}"/>\n'
            f'          {inner}\n'
            f'        </svg>'
        )


def rounded(pts, r=8):
    out = [f"M{fmt(pts[0][0])},{fmt(pts[0][1])}"]
    for i in range(1, len(pts) - 1):
        (ax, ay), (px, py), (bx, by) = pts[i - 1], pts[i], pts[i + 1]
        dinx, diny = _sign(px - ax), _sign(py - ay)
        doutx, douty = _sign(bx - px), _sign(by - py)
        lin = abs(px - ax) + abs(py - ay)
        lout = abs(bx - px) + abs(by - py)
        rr = min(r, lin / 2, lout / 2)
        p1 = (px - dinx * rr, py - diny * rr)
        p2 = (px + doutx * rr, py + douty * rr)
        sweep = 1 if dinx * douty - diny * doutx > 0 else 0
        out.append(f"L{fmt(p1[0])},{fmt(p1[1])}")
        out.append(f"A{fmt(rr)},{fmt(rr)} 0 0 {sweep} {fmt(p2[0])},{fmt(p2[1])}")
    out.append(f"L{fmt(pts[-1][0])},{fmt(pts[-1][1])}")
    return " ".join(out)


def _sign(v):
    return (v > 0) - (v < 0)
