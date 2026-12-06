# Carbon-model diagrams: build

`build.py` draws four figures, `attributed-vs-saved`, `uncertainty-bounds`, `carbon-scoring` and `calibration-workflow`, in light and dark, in English and in French. It writes:

- the working sources to `docs/diagrams/src/<name>.html` and `<name>_fr.html`;
- the sixteen SVGs to `docs/diagrams/svg/<name>.svg`, `<name>_dark.svg`, `<name>_fr.svg` and `<name>_fr_dark.svg`.

```bash
DIAGRAM_DESIGN_SKILL=/path/to/diagram-design/skills/diagram-design \
  python3 docs/diagrams/src/build/build.py            # all four
  python3 docs/diagrams/src/build/build.py carbon-scoring   # one
```

Dependencies:

- Python 3.10 or later, standard library only.
- The `diagram-design` skill (built with 2.6.193), whose `scripts/` the build runs: `self_check.py` and `verify_geometry.py` check each figure, and `export_svg.py --system-fonts` exports it. `DIAGRAM_DESIGN_SKILL` points at the directory holding `scripts/`.
- The fonts come from `crates/sentinel-core/src/report/html/fonts.css`, the OFL subsets the HTML report already embeds. The build injects DM Sans 400 and 600 and JetBrains Mono 400 and 500 into each SVG, so GitHub renders them through an `<img>` without fetching anything.

Each figure lives in one module: `d_attributed.py`, `d_bounds.py`, `d_scoring.py`, `d_calibration.py`. `lib.py` holds the palette, the type ramp and the node and connector helpers. The figures compute their numbers from the code's constants and assert them, so a change to a factor or a coefficient there means updating the module.

Both languages share one geometry. Each module maps every English label to its French one in an `FR` table: identifiers and formulas map to themselves, a line break in a translation adds a line to its node, and French numbers take a decimal comma on the way out. A label missing from the table fails the build.

The build is deterministic: a second run rewrites the same bytes. It exits non-zero when a skill check or an export fails. `embeds.py` inserted the `<picture>` embeds in `docs/ENERGY.md`, `docs/METHODOLOGY.md` and their FR mirrors once, and pointed the FR docs at the French SVGs. It refuses to run again.
