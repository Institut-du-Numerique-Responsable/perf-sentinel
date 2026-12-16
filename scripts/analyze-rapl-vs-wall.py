#!/usr/bin/env python3
"""RAPL against wall power on the raw data of Brunnert's replication package.

The package is https://github.com/hm-green-it-lab/jss2025: its EXPERIMENT_RESULTS/*.zip files are
Git LFS objects, unzip them all into one directory and pass that directory. Each run holds a Rittal
PDU log (one row per power supply, integer watts) and a powercap log (cumulative RAPL package
energy). The processing follows the package's own script: supplies summed per timestamp, RAPL power
from counter differences with overflows dropped, 60 s trimmed inside the JMeter bounds, or at both
ends for the idle runs.

Usage: python3 -I scripts/analyze-rapl-vs-wall.py <unzipped EXPERIMENT_RESULTS>
"""
import csv
import glob
import math
import os
import statistics
import sys
from collections import defaultdict

TRIM_MS = 60_000


def number(text):
    try:
        value = float(text)
    except (TypeError, ValueError):
        return None
    return value if math.isfinite(value) else None


def jmeter_bounds(run_dir):
    jtl = glob.glob(os.path.join(run_dir, "**", "*.jtl"), recursive=True)
    if not jtl:
        return None
    with open(jtl[0], newline="") as f:
        stamps = [t for t in (number(r.get("timeStamp")) for r in csv.DictReader(f)) if t is not None]
    return min(stamps) + TRIM_MS, max(stamps) - TRIM_MS


def wall_series(path):
    watts = defaultdict(float)
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            t, w = number(row.get("Timestamp")), number(row.get("Power (Watts)"))
            if t is not None and w is not None:
                watts[t] += w
    return sorted(watts.items())


def rapl_series(path):
    by_domain = defaultdict(list)
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            t, e = number(row.get("Timestamp")), number(row.get(" Energy (micro joules)"))
            if t is not None and e is not None:
                by_domain[row["Domain"]].append((t, e))
    power = defaultdict(dict)
    for domain, points in by_domain.items():
        points.sort()
        for (t0, e0), (t1, e1) in zip(points, points[1:]):
            if t1 > t0 and e1 >= e0:
                power[t1][domain] = (e1 - e0) / ((t1 - t0) / 1000) / 1e6
    return sorted((t, sum(d.values())) for t, d in power.items() if len(d) == len(by_domain))


def trimmed_mean(series, bounds):
    if bounds is None:
        bounds = (series[0][0] + TRIM_MS, series[-1][0] - TRIM_MS)
    kept = [v for t, v in series if bounds[0] <= t <= bounds[1]]
    return statistics.fmean(kept), len(kept)


def fit(xs, ys):
    """Least squares y = a + b x, with the standard error of b."""
    mx, my = statistics.fmean(xs), statistics.fmean(ys)
    sxx = sum((x - mx) ** 2 for x in xs)
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    a = my - b * mx
    s2 = sum((y - a - b * x) ** 2 for x, y in zip(xs, ys)) / (len(xs) - 2)
    return a, b, math.sqrt(s2 / sxx), math.sqrt(s2)


def main(root):
    runs = []
    for run_dir in sorted(glob.glob(os.path.join(root, "*", "*"))):
        wall = glob.glob(os.path.join(run_dir, "rittal_*.csv"))
        rapl = glob.glob(os.path.join(run_dir, "powercap_*.csv"))
        if not (os.path.isdir(run_dir) and wall and rapl):
            continue
        level = int(os.path.basename(os.path.dirname(run_dir)).split("_")[0])
        bounds = jmeter_bounds(run_dir)
        w, n = trimmed_mean(wall_series(wall[0]), bounds)
        r, _ = trimmed_mean(rapl_series(rapl[0]), bounds)
        runs.append((level, os.path.basename(run_dir), w, r, n))
    assert len(runs) >= 10, f"only {len(runs)} runs found under {root}"

    print(f"{len(runs)} runs, {min(r[4] for r in runs)} to {max(r[4] for r in runs)} wall samples each\n")
    print(f"{'load':>5} {'runs':>4} {'wall W':>8} {'RAPL W':>8} {'RAPL/wall':>9}")
    levels = sorted({r[0] for r in runs})
    means = {}
    for level in levels:
        sel = [r for r in runs if r[0] == level]
        w, r = statistics.fmean(x[2] for x in sel), statistics.fmean(x[3] for x in sel)
        means[level] = (w, r)
        print(f"{level:>5} {len(sel):>4} {w:>8.1f} {r:>8.1f} {r / w:>9.1%}")

    a, b, se, sd = fit([r[3] for r in runs], [r[2] for r in runs])
    print(f"\nwall = {a:.1f} W + {b:.3f} x RAPL, slope 95% CI {b - 1.96 * se:.3f} to {b + 1.96 * se:.3f}, "
          f"residual SD {sd:.1f} W")
    print(f"a change at the wall is seen at {1 / b:.1%} by RAPL\n")
    for lo, hi in zip(levels, levels[1:]):
        dw, dr = means[hi][0] - means[lo][0], means[hi][1] - means[lo][1]
        print(f"{lo:>3} -> {hi:>3}: wall +{dw:.1f} W, RAPL +{dr:.1f} W, RAPL sees {dr / dw:.1%}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
