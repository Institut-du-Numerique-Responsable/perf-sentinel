# Documentation diagrams: build

`build.py` draws eighteen figures in light and dark, in English and in French: the carbon-model figures `attributed-vs-saved`, `uncertainty-bounds`, `carbon-scoring` and `calibration-workflow`, the engine-flow figures `pipeline`, `ingestion`, `otlp-conversion`, `detection` and `correlator-eca`, the daemon figures `daemon`, `query-api`, `ack-stores` and `helm-topology`, the CI and integration figures `baseline-flow`, `diff-classification` and `dd-trace-bridge`, the sources map `sources-map` of `docs/SOURCES.md`, and the disclosure figure `disclosure-trust`. It writes:

- the working sources to `docs/diagrams/src/<name>.html` and `<name>_fr.html`;
- the four SVGs of each figure to `docs/diagrams/svg/<name>.svg`, `<name>_dark.svg`, `<name>_fr.svg` and `<name>_fr_dark.svg`.

```bash
DIAGRAM_DESIGN_SKILL=/path/to/diagram-design/skills/diagram-design \
  python3 docs/diagrams/src/build/build.py            # all eighteen
  python3 docs/diagrams/src/build/build.py carbon-scoring   # one
```

Dependencies:

- Python 3.10 or later, standard library only.
- The `diagram-design` skill, version 2.6.193 or 2.6.298 (both export the same bytes), from [github.com/cathrynlavery/diagram-design](https://github.com/cathrynlavery/diagram-design). Installed as a Claude Code plugin, it sits under `~/.claude/plugins/cache/diagram-design/diagram-design/<version>/skills/diagram-design`. The build runs its `scripts/`: `self_check.py` and `verify_geometry.py` check each figure, and `export_svg.py --system-fonts` exports it. `DIAGRAM_DESIGN_SKILL` points at the directory holding `scripts/`. Another version can change the checks or the export bytes.
- The fonts come from `crates/sentinel-core/src/report/html/fonts.css`, the OFL subsets the HTML report already embeds. The build injects DM Sans 400 and 600 and JetBrains Mono 400 and 500 into each SVG, so GitHub renders them through an `<img>` without fetching anything. The subsets lack `→`, `≥`, `≤`, `√` and `Σ`: a label with one of them falls back to a system face, so the engine-flow figures spell those out.

Each figure lives in one module: `d_attributed.py`, `d_bounds.py`, `d_scoring.py`, `d_calibration.py`, `d_pipeline.py`, `d_ingestion.py`, `d_otlp.py`, `d_detection.py`, `d_correlator_eca.py`, `d_daemon.py`, `d_query_api.py`, `d_ack_stores.py`, `d_helm.py`, `d_baseline.py`, `d_diff.py`, `d_ddtrace.py`, `d_sources_map.py`, `d_disclosure_trust.py`. `lib.py` holds the palette, the type ramp and the node and connector helpers. The figures other than the carbon-model ones name the code and docs they follow in their comments: a change there means checking the module. `d_sources_map.py` reads `docs/SOURCES.md` when it loads and fails when the status it draws for a domain is no longer the one most of that domain's entries carry.

The carbon-model figures, the daemon figures that print a limit, and `correlator-eca`, draw constants of the engine. Each such module lists them in `RUST_INPUTS`, by Rust file, with the value it draws. `build.py` reads those constants from the Rust sources (`const NAME: f64 = …;`, integers, and `Factor { low, high }` literals) and fails when one differs or is gone. Change the module's value, then rebuild.

`python3 docs/diagrams/src/build/build.py --check-constants` runs that check alone, for every figure, on the standard library: it needs no skill and writes nothing. The `Diagram constants` workflow (`.github/workflows/diagram-constants.yml`) runs it on every pull request and push to `main` that touches `docs/diagrams/src/build/` or `crates/sentinel-core/src/`, since `ci.yml` skips changes under `docs/`.

Code is marked in the labels with backticks: config keys and TOML sections, CLI commands, file names, identifiers, JSON keys and model tags render as code chips, in JetBrains Mono on the dashboard's inline-code fill. A chip sits right after the text before it, placed from the advance widths of `metrics.json`, and wraps the ink extent of the mono face (tallest and deepest printable ASCII glyph, also in `metrics.json`) with the same margin above and below, so no slash, bracket or asterisk touches its border. The chips of one line share a baseline, centred on their own ink (per-glyph extents, also in `metrics.json`), so an x-height-only identifier does not sit low. Two lines that both carry chips are pushed apart until 3 px separate the chips. `measure_fonts.mjs` measures those widths and extents in a browser; run it again, with a Playwright install, when `fonts.css` changes or a label brings a new character: the build fails on a character `metrics.json` does not hold.

Both languages share one geometry. Each module maps every English label to its French one in an `FR` table: formulas map to themselves, code spans are never translated, a line break in a translation adds a line to its node, and French numbers take a decimal comma on the way out, outside code. A label missing from the table fails the build. Free-standing notes come as an English and a French tuple of lines.

The build is deterministic: a second run rewrites the same bytes. It exits non-zero when a skill check, an export or a Rust constant check fails. `embeds.py` inserted the `<picture>` embeds of the carbon-model figures in `docs/ENERGY.md`, `docs/METHODOLOGY.md` and their FR mirrors once, and pointed the FR docs at their French SVGs. It refuses to run again. The other figures kept their existing embeds, and their FR docs were pointed at the `_fr` SVGs by hand.

These figures were redrawn from the Mermaid sources `docs/diagrams/mmd/` used to hold. The folder now keeps only `cli-commands.mmd`, the outline of the hand-drawn `docs/diagrams/svg/cli-commands.svg`, which this build does not draw.
