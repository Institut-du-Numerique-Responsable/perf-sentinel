#!/usr/bin/env python3
"""RAPL against BMC node power per hardware class, on one day of the ORFEO dataset.

The dataset is https://doi.org/10.5281/zenodo.19468082 (CC BY 4.0). Its tables are split by day:
download one day of the turbostat table (record 19458325 and its sibling parts, about 8 GB a day) and
the same day of the ipmi_power table (record 19453924, about 90 MB a day). Parquet needs DuckDB, the
one dependency of this script: `pip install duckdb`.

turbostat's summary row (cpu '-') carries the RAPL package and DRAM power of the whole node, and
ipmi_power's psu_id '0' the node power summed over its supplies. Both are averaged per minute, then
BMC power is regressed on RAPL power per node. Nodes whose RAPL power moved by less than 50 W over
the day are left out, their slope says nothing. The hardware classes come from Table VII of
arXiv:2611.22160.

Usage: python3 -I scripts/analyze-rapl-vs-bmc.py <turbostat parquet> <ipmi_power parquet>
"""
import sys

import duckdb

CLASSES = {
    "genoa": "AMD EPYC 9374F (Genoa), Dell R6625",
    "epyc": "AMD EPYC 7H12 (Rome), Dell R6525",
    "thin": "Intel Xeon Gold 6126, Dell R640",
    "fat": "Intel Xeon Gold 6154, Dell R640",
}
MIN_SPAN_W = 50


def main(turbo, ipmi):
    con = duckdb.connect()
    con.execute(f"""
        CREATE TABLE rapl AS
        SELECT split_part(host, '.', 1) AS host, date_trunc('minute', timestamp) AS minute,
               avg(package_power_watt) + coalesce(avg(ram_power_watt), 0) AS rapl_w, count(*) AS n
        FROM read_parquet('{turbo}') WHERE cpu = '-' AND package_power_watt IS NOT NULL GROUP BY ALL""")
    con.execute(f"""
        CREATE TABLE bmc AS
        SELECT split_part(host, '.', 1) AS host, date_trunc('minute', timestamp) AS minute,
               avg(value) AS bmc_w, count(*) AS n
        FROM read_parquet('{ipmi}') WHERE psu_id = '0' AND unit = 'W' GROUP BY ALL""")
    con.execute(f"""
        CREATE TABLE j AS
        SELECT r.host, regexp_extract(r.host, '^([a-z]+)', 1) AS cls, r.rapl_w, b.bmc_w
        FROM rapl r JOIN bmc b USING (host, minute)
        WHERE r.n >= 50 AND b.n >= 50
          AND r.host IN (SELECT host FROM rapl GROUP BY host HAVING max(rapl_w) - min(rapl_w) >= {MIN_SPAN_W})""")
    assert con.execute("SELECT count(*) FROM j").fetchone()[0] > 0, "no joined minutes, check the two files"

    for cls, hardware in CLASSES.items():
        hosts = con.execute(f"""
            SELECT host, count(*), regr_slope(bmc_w, rapl_w), regr_intercept(bmc_w, rapl_w), regr_r2(bmc_w, rapl_w),
                   quantile_cont(rapl_w / bmc_w, 0.05), quantile_cont(rapl_w / bmc_w, 0.95)
            FROM j WHERE cls = '{cls}' GROUP BY host ORDER BY host""").fetchall()
        print(f"{hardware}: {len(hosts)} nodes")
        for host, n, b, a, r2, s5, s95 in hosts:
            print(f"  {host:9} {n:5} min  BMC = {a:6.1f} W + {b:.3f} x RAPL  R2 {r2:.3f}  "
                  f"RAPL sees {1 / b:.0%} of a change  RAPL/BMC {s5:.0%} to {s95:.0%}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
