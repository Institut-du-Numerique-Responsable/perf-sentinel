#!/usr/bin/env python3
"""Build the documentation diagrams: HTML sources, skill checks, SVG exports.

Usage: DIAGRAM_DESIGN_SKILL=<skill dir> python3 docs/diagrams/src/build/build.py [slug ...]
       python3 docs/diagrams/src/build/build.py --check-constants
See README.md next to this file.
"""
from __future__ import annotations

import importlib
import os
import pathlib
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True  # keep the tree clean when the drawing modules are imported

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SRC = ROOT / "docs/diagrams/src"
OUT = ROOT / "docs/diagrams/svg"
FONTS_CSS = ROOT / "crates/sentinel-core/src/report/html/fonts.css"

MODULES = {
    "attributed-vs-saved": "d_attributed",
    "uncertainty-bounds": "d_bounds",
    "carbon-scoring": "d_scoring",
    "calibration-workflow": "d_calibration",
    "pipeline": "d_pipeline",
    "ingestion": "d_ingestion",
    "otlp-conversion": "d_otlp",
    "detection": "d_detection",
    "correlator-eca": "d_correlator_eca",
    "daemon": "d_daemon",
    "query-api": "d_query_api",
    "ack-stores": "d_ack_stores",
    "helm-topology": "d_helm",
    "baseline-flow": "d_baseline",
    "diff-classification": "d_diff",
    "dd-trace-bridge": "d_ddtrace",
    "sources-map": "d_sources_map",
    "disclosure-trust": "d_disclosure_trust",
}
FACES = {("DM Sans", "400"), ("DM Sans", "600"), ("JetBrains Mono", "400"), ("JetBrains Mono", "500")}
# Language -> file suffix and the source page's two section headings.
LANGS = {
    "en": ("", "Light figure", "Dark figure"),
    "fr": ("_fr", "Figure claire", "Figure sombre"),
}


def skill_dir() -> pathlib.Path:
    path = os.environ.get("DIAGRAM_DESIGN_SKILL")
    if not path or not (pathlib.Path(path) / "scripts/export_svg.py").is_file():
        sys.exit("set DIAGRAM_DESIGN_SKILL to the diagram-design skill directory (the one holding scripts/export_svg.py)")
    return pathlib.Path(path)


def font_faces() -> str:
    """The four faces the figures use, read from the dashboard's embedded OFL subsets."""
    css = FONTS_CSS.read_text()
    kept = []
    for rule in re.findall(r"@font-face\{[^}]*\}", css):
        fam = re.search(r"font-family:'([^']+)'", rule).group(1)
        wt = re.search(r"font-weight:(\d+)", rule).group(1)
        if (fam, wt) in FACES:
            kept.append(rule)
    assert len(kept) == len(FACES), kept
    return "\n".join(kept)


PAGE = """<!DOCTYPE html>
<html lang="{lang}">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <!--
    Working source of docs/diagrams/svg/{name}.svg and {name}_dark.svg, drawn with the
    diagram-design skill in the Perf Sentinel skin (dashboard tokens of
    crates/sentinel-core/src/report/html/html_template.html, DM Sans and JetBrains Mono
    from crates/sentinel-core/src/report/html/fonts.css, OFL-1.1, embedded below).
    The page holds both figures, light first. To export one, keep only its <section>,
    run the skill's scripts/export_svg.py with system-fonts, then put the four
    @font-face rules of this page into the exported <style> so the SVG renders the
    brand faces with no network fetch (GitHub shows it through an <img>).
  -->
  <style>
{fonts}
    *, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
    :root {{ --font-sans: 'DM Sans', system-ui, sans-serif; --font-mono: 'JetBrains Mono', ui-monospace, monospace; }}
    body {{ font-family: var(--font-sans); background: #ffffff; color: #20261f; padding: 3rem 2rem; }}
    .frame {{ max-width: {maxw}px; margin: 0 auto; }}
    .diagram-container {{ width: 100%; overflow-x: auto; }}
    h2 {{ font-family: var(--font-sans); font-size: 1rem; font-weight: 600; color: #4f6357; margin-bottom: 0.75rem; }}
    h1 {{ font-family: var(--font-sans); font-size: 1.6rem; font-weight: 600; letter-spacing: -0.01em;
         line-height: 1.2; color: #20261f; margin-bottom: 1.5rem; }}
    section + section {{ margin-top: 3rem; }}
    svg {{ width: 100%; min-width: {w}px; display: block; }}
    @media print {{
      .diagram-container {{ overflow-x: visible; }}
      svg {{ min-width: 0; }}
    }}
  </style>
</head>
<body>
  <div class="frame">
    <h1>{title}</h1>
{sections}
  </div>
</body>
</html>
"""

SECTION = """    <section>
      <h2>{heading}</h2>
      <div class="diagram-container">
        {svg}
      </div>
    </section>"""


def page(mod, lang, sections, fonts=True) -> str:
    body = "\n".join(SECTION.format(heading=h, svg=s) for h, s in sections)
    title = mod.TITLE if lang == "en" else mod.TITLE_FR
    return PAGE.format(lang=lang, title=title, name=mod.SLUG + LANGS[lang][0],
                       fonts=FACES_CSS if fonts else "    /* fonts left out: checks and export input only */",
                       maxw=mod.W + 40, w=mod.W, sections=body)


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    return r.returncode, (r.stdout + r.stderr).strip()


def intrinsic_size(svg_text: str) -> str:
    # An <img> of an SVG with only a viewBox has no intrinsic size; some browsers
    # then fall back to 300x150. GitHub's max-width:100% scales this one down.
    # Newer skill versions already write the size on the export.
    m = re.search(r'<svg viewBox="0 0 (\d+) (\d+)"', svg_text)
    if m is None:
        assert re.search(r'<svg width="\d+" height="\d+" viewBox=', svg_text), "export without a size or a viewBox"
        return svg_text
    return svg_text.replace(m.group(0), f'<svg width="{m.group(1)}" height="{m.group(2)}" viewBox="0 0 {m.group(1)} {m.group(2)}"', 1)


def inject_fonts(svg_text: str) -> str:
    # The export keeps a <style> in <defs> (carried diagram CSS, maybe empty).
    if "<style>" in svg_text:
        return svg_text.replace("<style>", "<style>\n" + FACES_CSS + "\n", 1)
    return svg_text.replace("<defs>", "<defs><style>\n" + FACES_CSS + "\n</style>", 1)


FACES_CSS = font_faces()


RUST_CONST = re.compile(
    r"\bconst\s+([A-Z][A-Z0-9_]*)\s*:\s*(?:f64|u64|usize|u32|i64)\s*=\s*([0-9][0-9_.eE+-]*)\s*;")
RUST_FACTOR = re.compile(
    r"\bconst\s+([A-Z][A-Z0-9_]*)\s*:\s*Factor\s*=\s*Factor\s*\{\s*low:\s*([0-9_.]+),\s*high:\s*([0-9_.]+),?\s*\}")
RUST_FACTOR_ALIAS = re.compile(r"\bconst\s+([A-Z][A-Z0-9_]*)\s*:\s*Factor\s*=\s*([A-Z][A-Z0-9_]*)\s*;")


def rust_constants(rel: str) -> dict[str, float]:
    """Numeric constants of a Rust file: `const NAME: f64 = 1.5;` (integers too)
    and `const NAME: Factor = Factor { low: .., high: .. }` as NAME.low, NAME.high,
    or `const NAME: Factor = OTHER;` with the sides of OTHER."""
    src = (ROOT / rel).read_text()
    out = {name: float(v.replace("_", "")) for name, v in RUST_CONST.findall(src)}
    for name, low, high in RUST_FACTOR.findall(src):
        out[f"{name}.low"], out[f"{name}.high"] = float(low.replace("_", "")), float(high.replace("_", ""))
    for name, other in RUST_FACTOR_ALIAS.findall(src):
        if f"{other}.low" in out:
            out[f"{name}.low"], out[f"{name}.high"] = out[f"{other}.low"], out[f"{other}.high"]
    return out


def check_rust_inputs(mod) -> bool:
    """A figure drawing code constants declares them in RUST_INPUTS
    ({rust file: {NAME: value used}}); a drift from the code fails the build."""
    ok = True
    for rel, expected in getattr(mod, "RUST_INPUTS", {}).items():
        actual = rust_constants(rel)
        for name, value in expected.items():
            if name not in actual:
                print(f"[{mod.SLUG}] {rel}: no constant {name}")
                ok = False
            elif abs(actual[name] - value) > 1e-9 * max(abs(actual[name]), abs(value)):
                print(f"[{mod.SLUG}] {rel}: {name} is {actual[name]!r} in the code, {value!r} in the figure")
                ok = False
    return ok


def build(slug: str, skill: pathlib.Path, tmp: pathlib.Path) -> bool:
    mod = importlib.import_module(MODULES[slug])
    if not check_rust_inputs(mod):
        return False
    ok = True
    for lang, (suffix, light_h, dark_h) in LANGS.items():
        ok &= build_lang(mod, slug, lang, suffix, (light_h, dark_h), skill, tmp)
    return ok


def build_lang(mod, slug, lang, suffix, headings, skill, tmp) -> bool:
    ids = slug if lang == "en" else f"{slug}-{lang}"
    light = mod.draw("light", ids, lang)
    dark = mod.draw("dark", f"{ids}-dark", lang)
    (SRC / f"{slug}{suffix}.html").write_text(page(mod, lang, list(zip(headings, (light, dark)))))
    ok = True
    for variant, svg, heading, out_name in (("light", light, headings[0], f"{slug}{suffix}.svg"),
                                            ("dark", dark, headings[1], f"{slug}{suffix}_dark.svg")):
        # The temporary file name sets the exported root id (<stem>-root), so it stays fixed.
        stem = ids if variant == "light" else f"{ids}-dark"
        tmp_html = tmp / f"{stem}.html"
        # Without the data: font URLs, which self_check refuses as non-fragment url().
        tmp_html.write_text(page(mod, lang, [(heading, svg)], fonts=False))
        for script in ("self_check.py", "verify_geometry.py"):
            code, out = run([sys.executable, str(skill / "scripts" / script), str(tmp_html)])
            ok &= code == 0
            print(f"[{stem}] {script}: exit {code}" + ("" if code == 0 else f"\n{out}"))
        tmp_svg = tmp / f"{stem}.svg"
        code, out = run([sys.executable, str(skill / "scripts/export_svg.py"), "--system-fonts", str(tmp_html), str(tmp_svg)])
        print(f"[{stem}] export_svg: exit {code}" + ("" if code == 0 else f"\n{out}"))
        if code == 0:
            (OUT / out_name).write_text(intrinsic_size(inject_fonts(tmp_svg.read_text())))
        ok &= code == 0
    return ok


def check_constants() -> bool:
    """The Rust constant check of every figure, alone: no skill, no export."""
    ok = all([check_rust_inputs(importlib.import_module(m)) for m in MODULES.values()])
    print("constants: ok" if ok else "constants: drift found")
    return ok


def main() -> int:
    sys.path.insert(0, str(HERE))
    if sys.argv[1:] == ["--check-constants"]:
        return 0 if check_constants() else 1
    skill = skill_dir()
    with tempfile.TemporaryDirectory() as tmp:
        results = [build(s, skill, pathlib.Path(tmp)) for s in (sys.argv[1:] or MODULES)]
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
