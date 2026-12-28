# GreenOps scoring and carbon conversion

## I/O Intensity Score (IIS)

The central metric is the I/O Intensity Score: the number of I/O operations generated per user request for a given endpoint.

```
IIS(endpoint) = total_io_ops(endpoint) / invocation_count(endpoint)
```

An endpoint called across 3 traces with 18 total I/O operations has `IIS = 18 / 3 = 6.0`. This normalizes across different traffic volumes: a high-traffic endpoint with 1000 invocations and 6000 I/O ops has the same IIS (6.0) as a low-traffic one with 3 invocations and 18 ops.

The denominator uses `.max(1)` as a safety guard against division by zero, though this case cannot occur in practice (an endpoint that appears in `endpoint_stats` must have been seen in at least one trace).

## Scoring algorithm: five steps

### Step 1: endpoint statistics

```rust
for (trace_idx, trace) in traces.iter().enumerate() {
    for span in &trace.spans {
        total_io_ops += 1;
        let stats = endpoint_stats.entry(key).or_insert_with(|| EndpointStats {
            total_io_ops: 0,
            invocation_count: 0,
            last_seen_trace: usize::MAX,
        });
        stats.total_io_ops += 1;
        if stats.last_seen_trace != trace_idx {
            stats.invocation_count += 1;
            stats.last_seen_trace = trace_idx;
        }
    }
}
```

**Single pass with per-trace sentinel:** `invocation_count` is bumped the first time a `(service, endpoint)` pair is seen within a given trace, then `last_seen_trace` is set to block further bumps in that same trace. Initializing the sentinel to `usize::MAX` (rather than `0`) keeps trace index `0` valid as a "first touch" marker. This avoids a second `get_mut` pass over a per-trace `HashSet` (one fewer `HashMap` probe per `(trace, endpoint)` pair).

**`EndpointStats<'a>` with borrowed `service`:** the `service` field borrows `&'a str` from the span events instead of cloning the String. The clone only happens later when building `TopOffender` structs for the output. This avoids one String clone per unique endpoint in the inner loop.

**Backing structure (`HashMap + sort` vs `BTreeMap`):** the per-endpoint map is a `HashMap` finalized with a single `sort_by` for the public view, not a `BTreeMap`. Under Perf Sentinel's access pattern (many spans per unique endpoint, small K relative to N), measurements on 1M spans showed `HashMap + sort` consistently faster:

| Endpoint cardinality | Spans | `HashMap + sort` | `BTreeMap` | Ratio |
|---------------------:|------:|-----------------:|-----------:|------:|
|                   16 |    1M |            15 ms |      19 ms | 1.24x |
|                   64 |    1M |            16 ms |      31 ms | 1.94x |
|                  256 |    1M |            17 ms |      49 ms | 2.89x |
|                 1024 |    1M |            18 ms |      73 ms | 3.99x |

`BTreeMap`'s free-sort-on-iteration is dwarfed by its per-insert `O(log K)` overhead. The terminal sort is `O(K log K)` on small K (20-90 µs across the whole range), negligible next to the insert volume.

### Step 2: dedup avoidable I/O

```rust
// dedup_avoidable_io_ops_by_service: value = KeyOps, the largest N+1
// finding and every redundant one seen at the key
let mut dedup: HashMap<DedupKey<'_>, KeyOps<'_>> = HashMap::with_capacity(capacity);
for f in findings {
    if !f.finding_type.is_avoidable_io() {
        continue; // slow findings are not avoidable
    }
    dedup
        .entry((&f.trace_id, &f.pattern.template, &f.source_endpoint, f.grouping_identity()))
        .or_default()
        .add(f.pattern.occurrences.saturating_sub(1), f);
}
// One pass over the deduped set feeds both the global total (split sql /
// messaging by the retained type) and the per-service map behind
// `perf_sentinel_service_avoidable_io_ops_total`, so the two cannot diverge.
let mut per_service: BTreeMap<(&str, &str), usize> = BTreeMap::new();
for &(avoidable, f) in dedup.values().flat_map(KeyOps::credited) {
    out.total += avoidable;
    let grouping = f.grouping_value().unwrap_or("");
    for (service, ops) in f.avoidable_by_service() {
        *per_service.entry((service, grouping)).or_insert(0) += ops;
    }
}
```

**Why credit through `avoidable_by_service()`?** Neither detector keys its group on the service, so a template shared by two services inside one trace is one finding, owned by the service of the first span. `pattern.occurrences_by_service` records how many spans each service issued when there is more than one, and the winner's split is credited per service: each its own repeats, the owner one less for the necessary call. The sum is still `occurrences - 1`, so the per-service counters keep adding up to the global one, and a service does not read 0 % or above 100 % on the dashboard's per-service waste ratio for a template it shares. The owner is the first span in ingestion order, not the earliest timestamp, a known ceiling.

**Why include `source_endpoint` in the key?** The same SQL template (e.g., `SELECT * FROM config WHERE key = ?`) may be called from two different endpoints in the same trace. Each endpoint's avoidable ops should be counted independently. Without `source_endpoint`, `max(5, 3) = 5` would undercount. The correct total is `5 + 3 = 8`.

**Why the larger of the N+1 figure and the redundant sum?** Two N+1 findings at one key describe the same spans, so the largest stands for them. Redundant findings at one key are one template called with different parameters, which are disjoint sets of spans, so they add up: 3 calls with `id = 1` and 4 with `id = 2` are 2 + 3 = 5 avoidable, not 3. The redundant detector skips a template the N+1 detector already reported in the same grouping, so an N+1 and a redundant finding no longer share a key. Keeping the larger of the two readings stays safe if they ever do, since the N+1 set would then include the redundant one.

**Slow findings excluded:** slow queries are necessary operations that happen to be slow. They need optimization (indexing, caching), not elimination. Including them in the waste ratio would conflate "wasteful I/O" with "slow I/O".

### Step 3: compute IIS per endpoint

```rust
let iis_map: HashMap<&str, f64> = endpoint_stats.iter()
    .map(|(&ep, stats)| {
        let invocations = stats.invocation_count.max(1) as f64;
        (ep, stats.total_io_ops as f64 / invocations)
    })
    .collect();
```

The IIS map is computed once and reused for both finding enrichment (step 4) and top offender ranking (step 5).

### Step 4: enrich findings

Each finding receives a `GreenImpact`:

```rust
GreenImpact {
    estimated_extra_io_ops: if slow { 0 } else { occurrences - 1 },
    io_intensity_score: iis,
}
```

### Step 5: top offenders

Sorted by IIS descending, with alphabetical tiebreaker for deterministic output:

```rust
top_offenders.sort_by(|a, b| {
    b.io_intensity_score.partial_cmp(&a.io_intensity_score)
        .unwrap_or(Ordering::Equal)
        .then_with(|| a.endpoint.cmp(&b.endpoint))
});
```

`partial_cmp` with `unwrap_or(Equal)` handles `NaN` safely, though NaN cannot occur since the denominator is always >= 1.0.

## I/O waste ratio

```
waste_ratio = avoidable_io_ops / total_io_ops
```

When `total_io_ops == 0`, the ratio is `0.0` (not NaN). This is the fraction of I/O operations that could be eliminated by fixing detected anti-patterns. It aligns with the Energy component of the [SCI model (ISO/IEC 21031:2024)](https://sci-guide.greensoftware.foundation/) from the [Green Software Foundation](https://greensoftware.foundation/): reducing unnecessary computation reduces energy consumption.

## Carbon conversion

The scoring pipeline resolves two dimensions independently for every span: **energy per op** (`E`) and **grid intensity** (`I`). Both have fallback chains from the highest-fidelity source down to the embedded defaults.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/carbon-scoring_dark.svg">
  <img alt="Carbon scoring energy and intensity resolution" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/carbon-scoring.svg">
</picture>

### SCI v1.0 alignment

Perf Sentinel aligns its carbon model with the [Software Carbon Intensity v1.0](https://sci-guide.greensoftware.foundation/) specification (adopted as [ISO/IEC 21031:2024](https://www.iso.org/standard/86612.html)), matching the "SCI-aligned, directional" wording used everywhere else in the project: the I/O proxy covers a partial software boundary and the report publishes the numerator on its own schema rather than the per-R SCI reporting format. The formula is:

```
SCI = ((E × I) + M) per R
```

Where:
- **`E`** = energy consumed by the workload (kWh)
- **`I`** = location-based carbon intensity of the grid (gCO₂eq/kWh)
- **`M`** = embodied emissions from hardware manufacturing, amortized
- **`R`** = functional unit (the "per X" denominator)

**Which SCI revision, and why it does not change the model.** Two revisions exist. **v1.0** is the text adopted as ISO/IEC 21031:2024, and it is the one this document aligns with. **v1.1** is a later GSF editorial revision. Per its release notes, it renames "location-based marginal carbon intensity" to "region-specific carbon intensity" and adds a definition of "carbon" as a broad term for all warming-relevant emissions. Per the same notes, it also restates operational emissions as "multiply the electricity consumption of the hardware the software is running on by the region-specific carbon intensity". The `((E x I) + M) per R` formula is untouched, so nothing in Perf Sentinel's scoring depends on the choice.

A v1.1 clarification expands region-specific carbon intensity to distinguish grid from off-grid, and stresses that location-based information is what matters for eliminating emissions, to the exclusion of market-based measures. Perf Sentinel already takes that position and scores location-based only, which is also why `docs/SCHEMA.md` warns that the disclosed figure is not the market-based Scope 2 value ESRS separately requires.

Elsewhere this document quotes the GSF text at v1.1.0 on what modelled data the specification permits. The quotation uses that version because it is checked against the freely readable GSF text, whereas the ISO publication is paywalled and was not consulted. Statements sourced that way are attributed to the GSF text, never to ISO/IEC 21031:2024.

In Perf Sentinel:
- **`R = 1 trace`**: one user-facing request. Each correlated trace is one functional unit.
- **`E = io_ops × ENERGY_PER_IO_OP_KWH`**: proxy from I/O op count.
- **`I = lookup_region(region).intensity`**: from the embedded carbon table.
- **`M = traces.len() × embodied_per_request_gco2`**: configurable, default 0.001 g/req.

### Energy constant

```rust
pub const ENERGY_PER_IO_OP_KWH: f64 = 0.000_000_1; // 0.1 mWh per I/O op
```

This is a rough order-of-magnitude approximation, not a measured value. Every rung of the ladder, the I/O proxy included, prices the emitting service's own host for each operation it issues: CPU, memory and network stack on that host. The callee (database server, broker, downstream service) is never in it. Database and broker host energy enters a report only through a declared or measured source: `[green.alumet.database]`, `[green.database_static]`, `[green.alumet.broker]` or `[green.broker_static]`. SQL verb weights and HTTP tiers rank operation classes. They are relative weights set by judgement, not measured ratios, and they bill no database host. The [Cloud Carbon Footprint project](https://www.cloudcarbonfootprint.org/docs/methodology/) uses a similar approach of estimating energy from resource usage rather than direct measurement.

The value must be disclosed as methodology per SCI requirements. It is documented in the code, in [LIMITATIONS.md](../LIMITATIONS.md) and here.

### Embodied carbon (`M` term)

```rust
pub const DEFAULT_EMBODIED_CARBON_PER_REQUEST_GCO2: f64 = 0.001;
```

The default of `0.001 gCO₂/request` is a judgement value derived from assumed server lifecycle figures:

- An assumed embodied footprint of ~1000 kgCO₂eq for a modern x86 server over a 4-year lifecycle, an order of magnitude chosen by judgement: neither the [Boavizta](../SOURCES.md#boavizta) documentation nor the [Cloud Carbon Footprint methodology](../SOURCES.md#cloud-carbon-footprint-2026) gives that figure.
- 4 years × 365 days × 86400 seconds × 1 request/sec ≈ 126 million requests amortized per server.
- 1000 kgCO₂eq is 1e6 g per server. 1e6 g / 126e6 requests ≈ 0.008 gCO₂/req at 1 req/sec. The figure falls as the request rate rises: the `0.001` default is reached at about 8 req/sec sustained over the four years.

The `0.001 g/req` default therefore fits a server sustaining about 8 req/sec. A busier server amortizes below it and an idler one above it, so it is not an upper bound for lightly-loaded servers. Users with measured infrastructure data should set their own value via `[green] embodied_carbon_per_request_gco2`.

#### Request rate behind the default

The default assumes about 7.9 requests per second and per physical server, averaged over the life of the server, nights included. That rate is unknown for a given operator, so the bounds give it a factor of its own, ×/÷30, a judgement informed by data:

- The inclusion, conversion and rounding rules were written before the search. A point needs a production volume and a server count published for the same period, from 2010 on.
- 28 operators qualified, 15 enterprise and 13 consumer. Taken together, their geometric mean is 7.3 req/s per server, next to the assumed 7.9, so the central value stays.
- The interval for one new operator, a Student prediction interval on the logarithms, reaches ×21.3 above and ÷17.9 below the default. The next step of the rounding scale, 1.5, 2, 3, 5, 7, 10, 15, 20, 30, 50, is 30. The band runs from 0.26 to 238 req/s and holds all 28 points.
- A second estimate from CPU time per request (cores, utilization, CPU seconds) gives a spread of about ×/÷13 around a higher rate, 62 req/s. That rate is inside the band, but the upper end of its spread, about 800 req/s, is not: recent servers under light requests can sit below the low bound.

Two choices depart from the rules as written or stay open. The rules selected the enterprise class alone, which gives ×42.7 above and ÷9.0 below. That asymmetry comes from the offset of the enterprise mean (3.6 req/s), which changes sign with the server generation and with the second estimate, so both classes are pooled and the factor is symmetric. And this is a convenience sample: operators who publish their figures, often large ones, 18 of the 28 points before 2015. Lightly used internal applications are nearly absent, and they sit on the high side of the carbon bound. The factor is not a measured 95 % interval.

Combined with the server factor by rule 1, it gives exp(√(ln²3 + ln²30)) ≈ 35.7. It applies when the coefficient is exactly the default, so the published `embodied_gco2_per_request` tells a reader which factor was used. An operator who knows its servers and traffic declares its own value and gets ×/÷3.

Rates converted from the published figures (a peak counts for half, and a physical server for 96 vCPU or 10 virtual machines when its size is unknown). Each link gives the main source:

| Operator | Class | Year | req/s per server |
|---|---|---:|---:|
| [Accenture (internal application)](https://greensoftware.foundation/articles/how-accenture-implemented-the-sci-specification-score-to-track-software-emissions/) | enterprise | 2023 | 0.81 |
| [Pinboard](https://highscalability.com/pinboardin-architecture-pay-to-play-to-keep-a-system-small/) | enterprise | 2010 | 0.83 |
| [Online travel agency](https://www.cs.upc.edu/~gavalda/papers/iiscw10.pdf) | enterprise | 2010 | 0.91 |
| [Salesforce](https://highscalability.com/salesforce-architecture-how-they-handle-13-billion-transacti/) | enterprise | 2013 | 1 |
| [Travelport](https://www.sec.gov/Archives/edgar/data/0001424755/000114420418009811/tv483889_10k.htm) | enterprise | 2017 | 1.1 |
| [NHS Spine 2](https://www.theregister.com/2014/09/09/nhs_spin2_rips_out_oracle/) | enterprise | 2014 | 1.4 |
| [GOV.UK](https://insidegovuk.blog.gov.uk/2013/10/25/gov-uk-one-year-on-twice-as-many-visits/) | enterprise | 2013 | 2.4 |
| [Mollom](https://highscalability.com/mollom-architecture-killing-over-373-million-spams-at-100-re/) | enterprise | 2011 | 3.2 |
| [Viddler](https://highscalability.com/viddler-architecture-7-million-embeds-a-day-and-1500-reqsec/) | enterprise | 2011 | 3.4 |
| [Endava (fraud detection)](https://github.com/Green-Software-Foundation/sci-guide/blob/a1df2ad6b4bfedd3743b716369edb8fabdd9f844/use-case-submissions/Endava-Fraud%20Detection%20API%20case%20study.md) | enterprise | 2023 | 8.1 |
| [Microsoft (4 SharePoint farms)](https://learn.microsoft.com/en-us/previous-versions/office/sharepoint-server-2010/ff758650%28v=office.14%29) | enterprise | 2010 | 9.5 |
| [Zapier](https://highscalability.com/a-journey-through-how-zapier-automates-billions-of-workflow/) | enterprise | 2016 | 10 |
| [Egnyte](https://highscalability.com/egnyte-architecture-lessons-learned-in-building-and-scaling-65bcda83ffae163275932626/) | enterprise | 2019 | 11 |
| [Atlassian (Confluence, 2 Jira)](https://confluence.atlassian.com/enterprise/confluence-data-center-sample-deployment-and-monitoring-strategy-951386345.html) | enterprise | 2018 | 18 |
| [Shopify](https://shopify.engineering/bfcm-war-room) | enterprise | 2026 | 66 |
| [Tagged](https://highscalability.com/tagged-architecture-scaling-to-100-million-users-1000-server/) | consumer | 2011 | 1.9 |
| [Bitly](https://highscalability.com/bitly-lessons-learned-building-a-distributed-system-that-han/) | consumer | 2014 | 6.3 |
| [Facebook](https://web.archive.org/web/20110105060438/http://royal.pingdom.com/2010/06/18/the-software-behind-facebook/) | consumer | 2010 | 7.2 |
| [TripAdvisor](https://highscalability.com/tripadvisor-architecture-40m-visitors-200m-dynamic-page-view/) | consumer | 2011 | 9.3 |
| [Vinted](https://highscalability.com/vinted-architecture-keeping-a-busy-portal-stable-by-deployin/) | consumer | 2015 | 10 |
| [Sify](https://highscalability.com/sifycom-architecture-a-portal-at-3900-requests-per-second/) | consumer | 2010 | 14 |
| [Evernote](https://web.archive.org/web/20111228072040/http://blog.evernote.com/tech/2011/05/17/architectural-digest/) | consumer | 2011 | 15 |
| [Wikimedia](https://grafana.wikimedia.org) | consumer | 2026 | 15 |
| [Tumblr](https://highscalability.com/tumblr-architecture-15-billion-page-views-a-month-and-harder/) | consumer | 2012 | 20 |
| [Poppen.de](https://highscalability.com/poppende-architecture/) | consumer | 2010 | 27 |
| [Stack Exchange](https://nickcraver.com/blog/2016/02/17/stack-overflow-the-architecture-2016-edition/) | consumer | 2016 | 55 |
| [MocoSpace](https://highscalability.com/mocospace-architecture-3-billion-mobile-page-views-a-month/) | consumer | 2010 | 82 |
| [Disqus](https://highscalability.com/scaling-disqus-to-75-million-comments-and-17000-rps/) | consumer | 2010 | 85 |

**Embodied is region-independent.** Hardware manufacturing emissions don't vary by deployment location. Perf Sentinel emits embodied carbon unconditionally when green scoring is enabled, even when no region resolves, so users see at least a floor estimate.

### Conversion formula

For each region bucket:
```
operational_region = io_ops_in_region × ENERGY_PER_IO_OP_KWH × carbon_intensity × PUE
```

Total operational across all regions:
```
operational_gco2 = Σ operational_region
```

Embodied:
```
embodied_gco2 = traces.len() × embodied_per_request_gco2
```

Total CO₂ midpoint, `transport_gco2` and the host terms counting zero when absent (see "Database and broker host terms" below):
```
total.mid = operational_gco2 + embodied_gco2 + transport_gco2 + G_db + G_msg
```

Avoidable CO₂ (via ratio, see "Avoidable via ratio" below):
```
accounted_io_ops = total_io_ops - unknown_ops
avoidable.mid = operational_gco2 × (accounted_avoidable_io_ops / accounted_io_ops)
```

Both sides of the ratio leave out the operations whose span resolved no region. `accounted_io_ops` is `total_io_ops` minus the unknown bucket, and `accounted_avoidable_io_ops` is the deduped avoidable count minus, for each finding, as many of its operations as its `(trace, service)` pair left in that bucket in spans of the same kind (SQL, HTTP or messaging). The removal is an upper bound, since a finding does not say which spans it is made of: a pair that mixes spans with and without a region no longer loses its whole share, though a span with no region outside the finding still takes one op out. A service with no region cannot price its waste against the energy of the services that have one. The estimated `database_waste` and `messaging_waste` follow the same rule: their ratio is the region-resolved SQL or messaging avoidable ops over the region-resolved SQL or messaging ops, the population their estimated energy covers. A measured or declared host keeps the ratio over every span, since it serves them all. `avoidable_io_ops` and the waste ratio still count every avoidable call.

The denominator `accounted_io_ops` excludes the synthetic `unknown` bucket so the ratio is consistent with `operational_gco2` (which also excludes it). This keeps the numerator and denominator on the same accounting basis.

Low and high bounds, derived term by term (see "Uncertainty: bounds derived term by term" below), with `k_g` the combined factor of energy group `g` and the host terms counting zero when absent:
```
operational.low  = Σ_g gco2_g / k_g.low
operational.high = Σ_g gco2_g × k_g.high
total.low        = operational.low  + embodied_gco2 / 3 + transport_gco2 / 40    + host lows
total.high       = operational.high + embodied_gco2 × 3 + transport_gco2 × 1.475 + host highs
avoidable.low    = operational.low  × (accounted_avoidable_io_ops / accounted_io_ops) + host avoidable lows
avoidable.high   = operational.high × (accounted_avoidable_io_ops / accounted_io_ops) + host avoidable highs
```

The bounds can sit asymmetrically around `mid`, since transport and the host terms carry one-sided or asymmetric factors.

Where:
- `carbon_intensity` = gCO₂eq/kWh for the region's electricity grid
- `PUE` = Power Usage Effectiveness (datacenter overhead factor)

### SCI v1.0 semantics: numerator vs intensity

The SCI v1.0 specification defines `SCI = ((E × I) + M) / R`, an **intensity** expressed per functional unit R. Perf Sentinel emits both views: the **numerator** of this formula summed over all analyzed traces (`co2.total`), and the **intensity** proper (`co2.sci_per_trace`).

```
co2.total.mid = Σ operational_gco2 + embodied_gco2
              = (E × I) + M   (summed over analyzed traces, the footprint)

co2.sci_per_trace.mid = co2.total.mid / traces_analyzed
                      = the SCI score, with R = 1 trace
```

`co2.total` is a **footprint** (absolute gCO₂eq), `co2.sci_per_trace` is the **intensity** score per functional unit. The functional unit is declared on `co2.functional_unit` (`"trace"`, which maps to the SCI spec's Transaction / database read-or-write functional unit). The SCI spec permits average grid intensity for `I` (it requires location-based, not market-based, and explicitly allows the average), so the figure is SCI-conformant.

To tag this semantic distinction at the data layer, `CarbonEstimate` carries a `methodology` field with five possible values:

- `"sci_v1_numerator+transport"`: used on `co2.total`. The `(E × I) + M + T` footprint summed over traces, including when `T` is zero.
- `"sci_v1_numerator+transport+hosts"`: used on `co2.total` instead when a database or broker host source is configured. The same footprint plus the in-total host terms `G_db + G_msg`, zero included.
- `"sci_v1_intensity"`: used on `co2.sci_per_trace`. The per-R intensity `((E × I) + M) / R`, R = 1 trace.
- `"sci_v1_operational_ratio"`: used on `co2.avoidable`. The region-blind global ratio `operational × (accounted avoidable / accounted)`, excluding embodied carbon.
- `"sci_v1_operational_ratio+hosts"`: used on `co2.avoidable` on the same windows. The same ratio plus each in-total host term times its own SQL or messaging waste ratio.

The distinct values on `total` and `avoidable` signal to downstream consumers that the two are computed differently and should not be compared as if they were homogeneous quantities.

### Avoidable via ratio (design choice)

Computing avoidable CO₂ accurately per-region would require threading region resolution through the finding dedup phase (which currently aggregates avoidable I/O ops globally by `(trace_id, template, source_endpoint, grouping)`). This is complex and error-prone.

Instead, Perf Sentinel computes:

```
avoidable.mid = operational_gco2 × (accounted_avoidable_io_ops / accounted_io_ops)
```

This preserves the relative scale (a 50% waste reduction yields a 50% drop in avoidable CO₂) without requiring per-finding region attribution. The trade-off is that when avoidable ops are concentrated in a high-intensity region, this ratio slightly under-attributes the avoidable carbon. The result is an attributional share of the window's carbon, not a forecast of what a fix saves (see [METHODOLOGY.md](../METHODOLOGY.md#avoidable-energy-is-an-attributional-share)). The simplification is documented as a known limitation and tagged at the data layer via `methodology: "sci_v1_operational_ratio"`.

**The ratio counts operations, not their energy.** The same op-count ratio scales `co2.avoidable` and both disclosure waste tiers (operational and canonical). An avoidable SELECT weighs one operation although its proxy verb weight is 0.5x, every operation of a service shares one energy per op on a measured backend, and a slow query weighs one operation because `duration_us` is never read. Avoidable carbon is therefore overstated when the avoidable operations are cheaper than the accounted mix, and understated when they are heavier.

**Embodied carbon is excluded from avoidable.** You can't optimize away manufactured silicon by fixing N+1 queries: embodied emissions are fixed per request regardless of how efficient the application is. The avoidable estimate only considers the operational term.

### Database and broker host terms

A measured or declared database or broker figure (`[green.alumet.database]`, `[green.database_static]`, `[green.alumet.broker]`, `[green.broker_static]`) enters the numerator as host terms beside transport, `G_db` and `G_msg`, and its kWh joins `energy_kwh`. `fold_host_terms` in `score/mod.rs` runs once per window after the region loop. A figure enters when its model is not `estimated`, its `energy_gco2` converted and `co2` is `Some`, so the energy and carbon perimeters always agree. It then sets `in_totals` on the figure and writes `co2.database_gco2` or `co2.messaging_gco2`. `total`, `avoidable` and `sci_per_trace` are recomputed once, each host term adding its own bounds under its host factor:

```
energy_kwh    = Σ per-service energy + D + B
total.mid     = operational_gco2 + embodied_gco2 + transport_gco2 + G_db + G_msg
avoidable.mid = operational_gco2 × (accounted_avoidable_io_ops / accounted_io_ops) + G_db × r_sql + G_msg × r_msg
```

`r_sql` and `r_msg` are the SQL and messaging waste ratios, so each host is priced at the ratio of the operations it serves, never at the all-operations ratio. `compute_disclosure_waste` follows the same split: the application pool takes the all-operations ratio, each in-total host block adds its own canonical and operational legs, and the canonical legs keep the binary-pinned threshold. `operational_gco2`, `regions[]` and the per-service maps stay application-only, since a host is never a service. A window scored with a host source configured carries `sci_v1_numerator+transport+hosts` on `total` and `sci_v1_operational_ratio+hosts` on `avoidable`, zero included, like the transport tag. The estimated figure is already a share of the services' energy and never enters a second time.

The live cell (`publish_live_summary` in `daemon/event_loop.rs`) restores the last database and broker figures through `sticky_waste_figure` so `/api/export/report` does not flap between scrapes. A restored copy belongs to an earlier batch, whose totals the current cell does not hold, so it gets `in_totals = false`. `perf_sentinel_scored_carbon_gco2_total` and the `carbon_gco2` gauge add `GreenSummary::scored_carbon_gco2()`, the regions' operational carbon plus the in-total host carbon, embodied and transport out.

### Multi-region resolution

Each span resolves to an effective region via a 3-level chain (first match wins):

1. **`event.cloud_region`**: extracted from the OTel `cloud.region` resource attribute (with span-level fallback for SDKs that put it on individual spans). Most authoritative. Values are sanitized at the ingest boundary: invalid region strings (non-ASCII-alphanumeric-dash-underscore, length > 64 or empty) are silently dropped.
2. **`[green.service_regions][event.service.to_lowercase()]`**: config override for environments where OTel doesn't provide it (e.g. Jaeger / Zipkin ingestion). Case-insensitive (config loader lowercases keys).
3. **`[green] default_region`**: global fallback.

Spans with no resolvable region land in a synthetic `"unknown"` bucket: zero operational CO₂ contribution. The `regions[]` breakdown still shows the bucket so users see the orphan I/O ops (the visible signal for troubleshooting, with detailed `tracing::debug!` messages available via `RUST_LOG=debug`).

**Region cardinality cap.** The per-region BTreeMap is capped at 256 distinct regions in one scoring pass (`MAX_REGIONS` constant). Excess distinct region strings fold into the `unknown` bucket, preventing memory exhaustion from attacker-controlled or misconfigured OTLP `cloud.region` attributes.

**TopOffender scalar CO₂ in multi-region mode.** When multi-region scoring is active (either `[green.service_regions]` is non-empty or any span carries `cloud.region`), the `top_offenders[].co2_grams` scalar is set to `None` across the board. Computing it from `default_region` only would be inconsistent with the per-region breakdown. Users should rely on `green_summary.regions[]` for per-region attribution in multi-region deployments.

### Uncertainty: bounds derived term by term

Every CO₂ estimate is reported as `{ low, mid, high }`:

```rust
pub struct CarbonEstimate {
    pub low: f64,            // derived term by term
    pub mid: f64,            // best estimate
    pub high: f64,           // derived term by term
    pub model: String,       // "io_proxy_v1", a measured tag, ...
    pub methodology: String, // "sci_v1_numerator+transport[+hosts]", "sci_v1_intensity" or "sci_v1_operational_ratio[+hosts]"
}
```

`CarbonReport.uncertainty_model` names the model behind every bound of the report, `ghg_lognormal_bounds_v3` (`score::uncertainty::UNCERTAINTY_MODEL`), and `CarbonReport.energy_models` lists the energy groups of the window. `operational_gco2_low` and `operational_gco2_high` carry the bounds of the operational term alone.

**Form.** `score/uncertainty.rs` gives each term a multiplicative factor `k`, read as an approximate 95% geometric interval `[value / k, value × k]` with `k = GSD²`, the lognormal convention of the GHG Protocol guidance *Quantitative Inventory Uncertainty*. A `Factor` has a low side and a high side, both at least 1, so one-sided and asymmetric terms need no special case.

**Rule 1, inside a term.** The factors of one term multiply as independent lognormal variables, `ln k = sqrt(Σ (ln k_i)²)`, side by side (`uncertainty::combine`). This is the operational term `E × PUE × I`. A one-sided energy factor adds nothing on its tight side, but the symmetric PUE and intensity factors still widen that side.

**Rule 2, between terms.** Bounds add component by component, `low = Σ low_j` and `high = Σ high_j` (`Bounds::plus`). This assumes the errors of the terms may all go the same way. It is conservative: the band never narrows when a term is added, it grows with the share of each term, and it admits the asymmetric bounds of transport and of declared hosts. A weighted combination of squared shares (delta method) was rejected: with factors as wide as 10 it narrows the band, and it is not monotone. On a window half proxy and half measured at ×/÷1.5 it gave about ×3.4 (×3.9 with RAPL), while the proxy half alone already reaches about ×5.3. The disclosure aggregator sums the bounds of the windows of a period by the same rule.

**Groups.** Spans that share an energy coefficient form a group and are bounded as one term, never as independent terms: the uncalibrated proxy, the calibrated proxy (`+cal`), and each measured model (`alumet_rapl`, `scaphandre_rapl`, `kepler_ebpf`, `redfish_bmc`, `cloud_specpower`). `GroupAccumulator` in `carbon_compute.rs` keeps per group the operational gCO₂ and the widest PUE and intensity factors seen among its spans, by their high side, a prudent choice. The embodied term, the transport term and each in-total host term are terms of their own. A host figure does not keep the path that converted it, so `host_factor` combines its energy factor with the generic PUE and annual intensity factors: about ÷1.9 and ×3.8 for an Alumet measurement (`HOST_MEASURED` is `K_E_RAPL`), ÷2.3 and ×1.6 for a declared ceiling (an upper bound), ×/÷2.3 for hosts priced on their CPU.

**Avoidable.** `co2.avoidable` takes the operational bounds scaled by the avoidable ratio, plus the avoidable share of each in-total host term under its own factor. The count ratio adds no modeled factor. Its own limit, a count that weighs a cheap SELECT like a heavy write, is documented in [LIMITATIONS.md](../LIMITATIONS.md).

**Factors.** The constants of `score/uncertainty.rs` each cite their basis or say "judgement" in their doc comment, and `FACTOR_TABLE` republishes them, one row per term, as `methodology.uncertainty_factors` in a disclosure. [SCHEMA.md](../SCHEMA.md#carbon-bounds-v19) lists the rows. A test pins the table to its model identifier, so changing any row requires a new `UNCERTAINTY_MODEL`. Moawad et al. 2026, cited by the energy rows, is a preprint. Spanergy ([Perdigão Batista et al. 2026](../SOURCES.md#perdigão-batista-et-al-2026)) was published in the IEEE CCGrid 2026 proceedings, and its row drops the `(preprint)` of `ghg_lognormal_bounds_v1` since `ghg_lognormal_bounds_v2`.

**Orders of magnitude**, arithmetic on the table and not a published result: about ×/÷10.5 for a group on the uncalibrated proxy (annual table, generic PUE), about ÷1.8 to ÷1.9 below and ×3.7 to ×3.8 above for a RAPL group (annual table, provider or generic PUE), and a high bound of about (10.5 + 3.8) / 2 ≈ ×7.2 for a window split half and half between the two. `K_E_RAPL` is asymmetric, ÷1.5 for the error of RAPL within its scope and ×3.5 for that error combined with the RAPL-to-wall gap of Guan et al. 2023, ×3.3: the PUE that follows applies to energy at the wall, which RAPL does not see. The factor leaves out the larger gaps of two unusual nodes and of a workstation near rest. [METHODOLOGY.md](../METHODOLOGY.md#carbon-bounds) tabulates the other paths. While energy comes from the proxy, a finer intensity source barely narrows the result: a live feed in place of the annual table moves the proxy group from about ×/÷10.4 to about ×/÷10.1.

The bounds reflect the uncertainty of the coefficients, **not** per-endpoint variance. The model doesn't have enough resolution to distinguish per-endpoint precision.

### Model versioning

The `model` field versions the estimation methodology (`io_proxy_v1` for the flat annual proxy, `io_proxy_v2` and `io_proxy_v3` for hourly carbon profiles, a measured tag such as `scaphandre_rapl` for RAPL), allowing downstream consumers to track which methodology produced a given report. The bounds are versioned apart, by `uncertainty_model`.

### Region lookup

The carbon intensity table is embedded as a static array and converted to a `HashMap` via `LazyLock`:

```rust
static REGION_MAP: LazyLock<HashMap<&'static str, (f64, Provider)>> =
    LazyLock::new(|| CARBON_TABLE.iter().map(...).collect());
```

**Why `LazyLock<HashMap>` instead of a linear scan?** The original implementation scanned all 55 entries on every call. With the HashMap, lookup is O(1). The initialization cost is paid once on first access.

**Case-insensitive lookup:** the public `lookup_region()` lowercases the input via `to_ascii_lowercase()` before lookup. All table keys are stored in lowercase. The multi-region scoring stage uses a `BTreeMap<String, usize>` (not `HashMap`) to bucket I/O ops per resolved region. This guarantees deterministic iteration order and stable floating-point sums across runs.

### PUE values

| Provider | PUE   | Source                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
|----------|-------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| AWS      | 1.15  | [AWS Cloud sustainability](https://sustainability.aboutamazon.com/products-services/aws-cloud) (2024 global fleet)                                                                                                                                                                                                                                                                                                                                            |
| GCP      | 1.09  | [Google data centers efficiency](https://datacenters.google/efficiency/) (fleet trailing-twelve-month average at Q4 2024)                                                                                                                                                                                                                                                                                                                                     |
| Azure    | 1.17  | [Microsoft datacenter efficiency](https://datacenters.microsoft.com/sustainability/efficiency/) (FY25, July 2024 to June 2025 owned-and-controlled)                                                                                                                                                                                                                                                                                                           |
| OVHcloud | 1.24  | [OVHcloud KPIs FY25](https://www.ovhcloud.com/sites/default/files/external_files/kpis_fy25.pdf) (group PUE for FY25). Per-datacenter values span 1.19 (Strasbourg, Erith, Limburg) to 1.36 (Vint Hill). The table carries the group figure, as the three hyperscalers do                                                                                                                                                                                      |
| Scaleway | 1.375 | [Scaleway Impact Report 2025](https://www-uploads.scaleway.com/Impact_Report2025_22ee3a8232.pdf) (2024 average over ten datacenters: four in France, three in the Netherlands, three in Poland). Per-datacenter values span 1.24 (WAW2) to 1.50 (WAW1, WAW3). The report does not say how it averages: the plain mean of its table is 1.395, the mean weighted by electricity about 1.29 to 1.30                                                                                                                                                                                                  |
| OUTSCALE | 1.5   | **No published PUE.** 3DS OUTSCALE rents capacity rather than operating its own datacenters, so there is no fleet figure to cite and its regions fall back to the generic prior. Its partner Thesee advertises a 1.2 design PUE, which is neither a measured value nor OUTSCALE's own fleet, and the 1.64 figure that circulates traces back to a 2021 infographic that does not state it                                                                     |
| Generic  | 1.5   | [Uptime Institute Global Data Center Survey 2025](https://uptimeinstitute.com/resources/research-and-reports/uptime-institute-global-data-center-survey-results-2025) (weighted average annual PUE 1.54, flat for six consecutive years: 1.58 in 2023, 1.56 in 2024). The Generic bucket covers self-hosted, colocation and non-hyperscaler regions, so the industry survey average is the defensible prior. Hyperscaler regions carry their own provider PUE |

PUE (Power Usage Effectiveness) measures the ratio of total datacenter energy to IT equipment energy. A PUE of 1.15 means 15% overhead for cooling, lighting and infrastructure. The industry average is 1.56 (Uptime Institute 2024), and hyperscale cloud providers achieve significantly lower values, GCP's 1.09 being below the symbolic 10% overhead floor.

The table holds one PUE per provider, not per region or datacenter, even where the provider publishes the finer grain. AWS publishes one PUE per Region: in 2024 they go from 1.07 (Melbourne) to 1.46 (Hyderabad), ÷1.07 to ×1.27 around its global 1.15, with 1.35 in Frankfurt and 1.42 in Mumbai. OVHcloud's per-datacenter values (1.19 to 1.36) sit within ÷1.04 and ×1.10 of its group average of 1.24, and Scaleway's (1.24 to 1.50) within ÷1.11 and ×1.09 of 1.375. Microsoft gives 1.28 for Asia Pacific, ×1.09 its global 1.17. These gaps exceed the ×/÷1.05 provider PUE factor of the carbon bounds. Taken alone, such a gap still fits inside the bounds of a figure, since the energy factor of a service is at least ×/÷1.5 and a host figure takes the generic PUE factor, ×/÷1.3, but the central value can be off by that much on a given region.

### Carbon intensity data

Regional grid carbon intensities (gCO2eq/kWh) on national grids come from [Ember](https://ember-energy.org/) yearly data (generation-based, latest year per country), regenerated into `carbon_data.rs` by `scripts/refresh-carbon-data.py` and stamped `CARBON_TABLE_VINTAGE`. Subnational rows (North America, Brazil BR-CS) stay hand-maintained in `MANUAL_CARBON_ROWS` from consumption-based zonal sources. [`docs/METHODOLOGY.md`](../METHODOLOGY.md) records the refresh cadence and the accounting difference. The table covers 17 AWS regions, 12 GCP regions, 6 Azure regions, 24 OVHcloud keys, 13 Scaleway keys, 5 OUTSCALE keys and 20 ISO country codes.

OVHcloud names one datacenter three ways depending on the API (the OpenStack Public Cloud region `GRA11`, the zone code `GRA`, the S3 location string `gra`), so several keys can point at the same grid. OUTSCALE keys carry an `outscale-` prefix because OUTSCALE reuses AWS region identifiers for different places: its `eu-west-2` is Paris where the AWS one is London, a factor of five on the same string. An OUTSCALE deployment therefore declares the prefixed key in `[green] default_region` or `[green.service_regions]`.

When the configured region is not found in the table, CO2 fields are omitted from the report (no default value is invented).

## Hourly carbon intensity profiles

The flat annual value per region discards the diurnal variance that can be large in grids with a high share of variable renewables or strong demand peaks. To capture that variance, Perf Sentinel embeds hourly UTC grid profiles for 22 regions. Four flagship regions with well-documented diurnal shapes carry a full monthly x hourly profile. The other 18 each carry their own single representative 24-hour profile (see below):

- **France (`eu-west-3`)**: nuclear baseload, flat-with-evening-peak shape.
- **Germany (`eu-central-1`)**: coal + gas + variable renewables, strong morning/evening peaks.
- **UK (`eu-west-2`)**: wind + gas, moderate twin peaks.
- **US-East (`us-east-1`)**: gas + coal, flat daytime peak 13h-18h UTC (9am-2pm ET).

Each profile's arithmetic mean approximates the corresponding flat annual value within ±5%, preserving methodology continuity: enabling hourly profiles should not cause a sudden jump in the reported CO₂ for a representative-day run. The Germany (`eu-central-1`) profile historically broke this invariant (mean ~431 gCO₂/kWh, frozen at the 2022 coal-crisis level, vs annual 338). Since 0.8.7 it is rescaled to the Electricity Maps 2024 level (~341) and the invariant holds for every region with no exception. Users needing exact calibration can disable hourly profiles with `use_hourly_profiles = false`.

Sources: Electricity Maps annual open-data reports (2023-2024 typical diurnal shapes by zone), ENTSO-E Transparency Platform (European grid composition and demand curves), RTE eco2mix daily data (France), Fraunhofer ISE Energy-Charts (Germany), NGESO carbonintensity.org.uk (UK), EIA hourly generation data (US-East).

Four regions (`eu-west-3`, `eu-central-1`, `eu-west-2`, `us-east-1`) embed full monthly x hourly profiles (12x24, `MONTHLY_PROFILES`), reported under the `io_proxy_v3` model tag. The other profiled regions use a single representative 24-hour profile (`FLAT_YEAR_PROFILES`): for them the additional seasonal data would provide marginal accuracy gain compared to the maintenance cost. The `IntensitySource` tag distinguishes annual, hourly and monthly per region, so promoting a flat region to monthly later is backward-compatible.

The scoring path walks each span once and dispatches between three intensity sources:

```rust
let intensity_used = if ctx.use_hourly_profiles
    && hourly_profile_for_region_lower(region).is_some()
    && let Some(hour) = time::parse_utc_hour(&span.event.timestamp)
{
    lookup_hourly_intensity_lower(region, hour).unwrap_or(annual_intensity)
} else {
    annual_intensity
};
```

When the dispatch selects the hourly path for a region, the region's `RegionBreakdown` row is tagged `intensity_source: "hourly"` and the top-level `CarbonEstimate.model` flips from `"io_proxy_v1"` to `"io_proxy_v2"`. If the same report contains regions that went through the flat path, those regions stay tagged `intensity_source: "annual"` while the top-level model still reads `"io_proxy_v2"`. The tag records "the most precise model used anywhere in the run".

**Self-consistency of breakdown rows.** The identity `co2_gco2 ≈ io_ops × grid_intensity_gco2_kwh × pue × ENERGY_PER_IO_OP_KWH` holds only in the proxy-energy case (no Scaphandre/cloud snapshot). When measured energy is present and services within the same region use different coefficients, the displayed `grid_intensity_gco2_kwh` is still the ops-weighted mean intensity, but the per-op energy varies per service, making the identity approximate.

**Timestamps must be UTC.** `parse_utc_hour` rejects non-UTC offset forms (`+02:00`, `-05:00`) rather than silently shifting them, because the embedded profile is UTC-anchored. Spans with unparseable timestamps fall back to the flat annual intensity for the region.

**Sum-then-divide invariant (defence against dedup drift).** A single `compute_operational_gco2(io_ops, intensity, pue)` helper prevents the formula from being re-implemented inconsistently across paths. This is extended with a lower-level `per_op_gco2(energy_kwh, intensity, pue)` helper that is the single source of truth for the `energy × intensity × pue` multiplication. All three paths (proxy, hourly, Scaphandre) go through this helper. The bulk helper is implemented as `io_ops × per_op_gco2(ENERGY_PER_IO_OP_KWH, intensity, pue)`.

## Scaphandre per-process energy integration

The proxy model uses a fixed `ENERGY_PER_IO_OP_KWH` constant (0.1 mWh per op). This is an order-of-magnitude approximation, ×/÷10 in the carbon bounds, and it treats all services and all workload shapes identically. Perf Sentinel offers opt-in support for replacing the proxy with a measured service-level coefficient derived from [Scaphandre's](https://github.com/hubblo-org/scaphandre) per-process power readings.

**How it fits the architecture.** Scaphandre is an external, user-installed process. Perf Sentinel does NOT bundle or fork Scaphandre. It scrapes the Prometheus `/metrics` endpoint Scaphandre already exposes. The `score/scaphandre/` module owns:

- `ScaphandreConfig`: parsed from `[green.scaphandre]` in `.perf-sentinel.toml`.
- `ScaphandreState`: backed by `ArcSwap<HashMap<String, ServiceEnergy>>` for lock-free reads from the scoring path. The scraper builds a fresh `Arc<HashMap>` on each successful scrape and atomically swaps it in. Readers do a single `load_full()` to get their own `Arc` reference without contending on a lock.
- `spawn_scraper()`: a tokio task that runs every `scrape_interval_secs` and updates the state.
- `parse_scaphandre_metrics()`: escape-aware Prometheus text parser. Iterates by `.chars()` for UTF-8 safety. Has a fast path that avoids allocation when no backslash escapes are present in label values. Handles `\"` and `\\` sequences inside label blocks.
- `OpsSnapshotDiff`: a snapshot-diff helper that reads the per-service op counts from `MetricsState::service_io_ops_total` and computes the delta since the previous scrape.
- `apply_scrape()`: applies the parsed power readings + op deltas to the state using the formula below.

**The formula.** For each mapped service in a scrape window:

```
power_watts       = process_power_microwatts / 1_000_000
joules            = power_watts × scrape_interval_secs
kwh               = joules / 3_600_000
energy_per_op_kwh = kwh / ops_observed_in_window
```

When `ops_observed_in_window == 0`, the existing state entry is kept unchanged rather than cleared. This avoids model-tag flapping for idle services. The staleness threshold (3× the scrape interval) guards against stuck scrapers.

**Where the coefficient plugs in.** The daemon takes a synchronous snapshot of all energy sources at the start of each `process_traces` tick via `build_tick_ctx`. This merged map is attached to `CarbonContext.energy_snapshot` for the duration of the tick. Each `EnergyEntry` carries both the coefficient and a model tag (`"scaphandre_rapl"` or `"cloud_specpower"`). Inside `compute_carbon_report`'s span loop, the per-op energy is resolved as:

```rust
let (energy_kwh, measured_model) = match &ctx.energy_snapshot {
    Some(snapshot) => match snapshot.get(&span.event.service) {
        Some(entry) => (entry.energy_per_op_kwh, Some(entry.model_tag)),
        None => (ENERGY_PER_IO_OP_KWH, None),
    },
    None => (ENERGY_PER_IO_OP_KWH, None),
};
let op_co2 = per_op_gco2(energy_kwh, intensity_used, pue);
```

The scoring stage tracks per-region flags (`any_alumet`, `any_scaphandre`, `any_kepler_ebpf`, `any_redfish_bmc`, `any_cloud_specpower`, `any_realtime`) and the top-level `CarbonEstimate.model` reflects the most precise source used: `"electricity_maps_api"` > `"grid_operator_api"` > `"alumet_rapl"` > `"scaphandre_rapl"` > `"kepler_ebpf"` > `"redfish_bmc"` > `"cloud_specpower"` > `"io_proxy_v3"` > `"io_proxy_v2"` > `"io_proxy_v1"`. When calibration factors are active on proxy models, `+cal` is appended. All energy sources compose naturally with hourly profiles: a measured-energy op in eu-west-3 at 3am UTC uses the measured energy AND the hourly intensity simultaneously.

**Per-service op counter as single source of truth.** The scraper reads the per-service op counter from `MetricsState::service_io_ops_total` (a Prometheus `CounterVec` labeled with `service` and, since 0.19.0, `grouping`) via `snapshot_service_io_ops()`, which folds the grouping axis back to one total per service. The daemon's event intake path increments this counter on every normalized event. Using the Prometheus counter directly, instead of a parallel counter that would need resetting every scrape window, avoids reset races and gives Grafana users a per-service op rate graph for free.

**Graceful shutdown.** The daemon captures the scraper `JoinHandle` and calls `.abort()` on it before the final `process_traces` drain in the Ctrl-C arm. This prevents "scrape failed" log lines from appearing after the "Shutting down daemon" message.

**What Scaphandre does NOT do.** See the `Scaphandre precision bounds` section in `docs/LIMITATIONS.md` for the full discussion. Scaphandre gives per-service coefficients, not per-finding attribution. Two N+1 findings in the same JVM during the same scrape window share the same coefficient by construction, because RAPL is process-level not span-level.

## Cloud-native energy estimation (CPU% + SPECpower)

For cloud VMs (AWS, GCP, Azure) that do not expose Intel RAPL to guests, Perf Sentinel offers an alternative energy estimation path based on CPU utilization metrics and the SPECpower model. The module lives in `score/cloud_energy/` and mirrors the Scaphandre module structure.

**Architecture.** The `cloud_energy/` directory contains:

- `config.rs`: `CloudEnergyConfig` and per-service `ServiceCloudConfig` (provider, instance_type or idle/max watts overrides, optional `cpu_query`). `cpu_query_groups` groups the services by their trimmed resolved CPU query.
- `table.rs`: embedded lookup table with idle and max watt values for every type listed in [`INSTANCE-TYPES.md`](../INSTANCE-TYPES.md), after the 2026-04-24 CCF refresh. All entries follow a single homogeneous methodology: `idle_watts = vCPU * idle_per_vCPU` and `max_watts = vCPU * max_per_vCPU`, with coefficients sourced per provider from `ccf-coefficients` 2026-04-24 (`coefficients-{aws,gcp,azure}-use.csv`). No baseboard overhead is reconstructed: the AWS-specific baseboard column was dropped by CCF in 2026-04-24 and is not added back. The 5 percent rule splits modern entries into two groups. Entries are re-aligned to CCF when the SPECpower direct compute diverged (Sapphire Rapids on AWS `m7i`/`c7i`/`r7i` and GCP `c3`, EPYC Genoa on AWS `m7a`/`c7a` and GCP `c3d`/`n2d`, Graviton 3 `m7g`/`c7g` and Graviton 4 `m8g`/`c8g` mapped to the CCF EPYC 2nd Gen proxy, EPYC Turin on AWS `m8a`/`c8a`, Emerald Rapids on GCP `c4`). They stay on `SPECpower_ssj 2008` direct compute 2024 Q1 - 2026 Q2 when within 5 percent or absent from the provider CSV (AWS Milan `m6a`/`c6a`, GCP Turin `c4d`, GCP Ampere Altra `t2a`, Azure Sapphire Rapids, Azure Emerald Rapids, Azure Genoa, Azure Cobalt 100, Sierra Forest). New AWS families added by this refresh: `m8a` / `c8a` (Turin), `m8i` / `c8i` (Granite Rapids), `r7a` (Genoa memory-optimized). New GCP family: `c4a` (Axion ARM Neoverse V2, proxied to AWS Graviton 4). Later rows add Graviton 2 (`m6g`/`c6g`/`r6g`/`t4g`) and memory-optimized Graviton (`r7g`/`r8g`), then `r8i` (Granite Rapids) and `r8a` (Turin, on the Genoa proxy), and GCP `n1` and Azure `Standard_B*`, which run on several processor generations, take the one with the highest max W/vCPU the CCF CSV publishes (see `docs/LIMITATIONS.md`). `resolve_instance_class` maps managed database, cache, broker and search class names and AWS or Azure modifier names to the row of their base family, or to an `Unsupported` reason, and `lookup_instance_power` keeps the provider default for anything else. See `docs/LIMITATIONS.md`.
- `scraper.rs`: Prometheus JSON API scraper. Sends each distinct resolved CPU query as written, with no templating, once per tick, and reads the value of the first series and the series count.
- `state.rs`: `CloudEnergyState` backed by `ArcSwap` for lock-free reads from the scoring path.
- `mod.rs`: re-exports and module documentation.

**The formula.** For each distinct CPU query whose response holds one series, read by services that resolve one `(idle_watts, max_watts)` envelope:

```
cpu_percent       = prometheus_query(cpu_query)
watts             = idle_watts + (max_watts - idle_watts) * (cpu_percent / 100)
joules            = watts * scrape_interval_secs
kwh               = joules / 3_600_000
energy_per_op_kwh = kwh / sum(ops_in_window of the services reading the query)
```

Every service of the group with ops in the window gets that `energy_per_op_kwh`, so the node is counted once. A response with several series, or a group whose services resolve different envelopes, keeps the per-service computation: each service applies its own envelope to the first series and divides by its own ops. The multi-series case warns once per query, the mixed envelopes warn at config load. `idle_watts` and `max_watts` come from the SPECpower table lookup by instance type or from user-provided overrides in the config. The op count comes from the same `MetricsState::service_io_ops_total` counter used by Scaphandre.

**Config example.**

```toml
[green.cloud]
prometheus_endpoint = "http://prometheus:9090"
scrape_interval_secs = 15
default_provider = "aws"
default_instance_type = "c5.xlarge"

[green.cloud.services.api-us]
provider = "aws"
instance_type = "m7i.4xlarge"  # Sapphire Rapids, modern entry
cpu_query = 'aws_ec2_cpuutilization_average{instance_id="i-0123456789abcdef0"}'

[green.cloud.services.api-eu]
provider = "gcp"
instance_type = "c4d-standard-8"  # AMD Turin (Zen 5), modern entry
cpu_query = '100 - (avg(rate(node_cpu_seconds_total{mode="idle",instance="api-eu:9100"}[5m])) * 100)'
```

**Model tag and precedence.** The coefficient carries model tag `"cloud_specpower"`. In `build_tick_ctx`, higher-fidelity sources take precedence: Alumet overrides Scaphandre overrides Kepler overrides Redfish overrides cloud SPECpower for the same service. The top-level model tag reflects the most precise source: `electricity_maps_api` > `grid_operator_api` > `alumet_rapl` > `scaphandre_rapl` > `kepler_ebpf` > `redfish_bmc` > `cloud_specpower` > `io_proxy_v3` > `io_proxy_v2` > `io_proxy_v1`.

**Daemon only.** Like Scaphandre, cloud energy estimation is a daemon-only feature. The `analyze` batch command always uses the proxy model.

**What cloud SPECpower does NOT do.** See `docs/LIMITATIONS.md` "Cloud SPECpower precision bounds" for the full discussion. The SPECpower model captures CPU-proportional power but not memory, I/O or network power. Services on one node share its watts only when they read one single-series query, and untraced tenants are attributed to the traced services. No published accuracy figure exists for it.

## Alumet interval-energy attribution

The `[green.alumet]` integration scrapes Alumet's `prometheus-exporter` output plugin and follows the same shared-state pattern as every other measured source (`ArcSwap`-backed `AgedEnergyMap`, `3 × scrape_interval` staleness gate, per-service `OpsSnapshotDiff`). Two things make it structurally different.

**A third reading shape.** Scaphandre exports an instantaneous microwatt gauge, Kepler a monotonic cumulative joules counter, Alumet neither. Its exporter publishes every measurement as a Prometheus gauge holding the last flushed value, and `rapl_consumed_energy` is declared `CounterDiff`: the joules consumed during one source `poll_interval` (upstream default 1s, flushed every 5s). The value is therefore an interval delta that is re-published unchanged between flushes. Neither summing across scrapes (double-counts within a flush window, drops intervals across one) nor delta-ing against the previous scrape (the value is already a delta) is correct. The scraper divides by the operator-declared `energy_interval_secs` to recover mean watts, then integrates over its own scrape window:

```
watts             = joules_per_interval / energy_interval_secs
window_joules     = watts × scrape_interval_secs
energy_per_op_kwh = window_joules / (ops × 3_600_000)
```

Past the division this is Scaphandre's formula verbatim, and it inherits the same stationarity assumption. It also means `alumet/apply.rs` holds no cross-tick state: each scrape stands alone, and an exporter restart needs no counter-reset guard.

**`energy_interval_secs` is unverifiable.** The interval is nowhere in the exposition, and no runtime signal distinguishes a correct declaration from a wrong one. A drift from the Alumet-side `poll_interval` rescales energy and carbon linearly and silently, while still tagging the result `measured`. Auto-detection was considered (watch the gauge and time its changes to infer the flush period) and rejected: it infers `flush_interval`, not `poll_interval`, and a clever-but-fragile heuristic is worse than a documented config coupling for a value the operator already has in front of them. The mitigation is threefold: the field is echoed in the `Alumet scraper started` log line, `docs/CONFIGURATION.md` shows both files side by side, and [docs/LIMITATIONS.md](../LIMITATIONS.md#alumet-precision-bounds) names it as the largest correctness risk for a RAPL series. Upstream exposing either a cumulative counter or the interval itself would retire the field.

**Joules are assumed, names are checked.** The scraper reads every value as joules. At v0.9.5 the exporter publishes no unit for a metric that has one (no name suffix, no `# UNIT` line), and `energy-attribution` declares joules whatever its formula computes, so the wire cannot settle the unit. A non-RAPL source would land in the wrong unit (GPU and Grace energy in millijoules, Jetson power in milliwatts) and under the `alumet_rapl` tag, so the integration is restricted to RAPL-derived series. `is_non_rapl_series` in `alumet/scraper.rs` backs that rule with a warning at scraper start, on the known non-RAPL source names and on a non-joules unit suffix, the shape Alumet's development branch gives names after v0.9.5. A unit knob was not added: it would fix the magnitude and still publish GPU energy as `alumet_rapl`.

**Operator-supplied parser inputs.** Kepler's metric name and label key are pinned by the `KeplerMetricKind` enum because upstream fixes both. Its `zone` filter is left to the operator because the zone names depend on the meter Kepler reads (RAPL domains or hwmon sensors). Alumet fixes neither: the exporter applies a configurable `prefix`/`suffix` (default suffix `_alumet`) to every name, and the per-service series comes from an `energy-attribution` formula the operator names. So `metric_name` and `label_key` are mandatory config with no default, validated for control chars and length in `validate_alumet`, and rejected loudly at load time when absent (`validate_alumet_raw`, called from `load_from_str` before the lossy `Config::from`). Neither string ever reaches a Prometheus label. They are matched against the scraped body, so there is no cardinality exposure. This generic (metric, label) surface is also what lets one config shape cover every RAPL-derived Alumet series: `k8s` pods via `name`, raw RAPL domains via `domain`, `procfs` PIDs via `resource_consumer_id`.

**Precedence.** `alumet_rapl` leads the measured chain, above `scaphandre_rapl`. Both read RAPL, and Alumet attributes per cgroup rather than per process. No published measurement compares their accuracy: Raffin and Trystram (<https://doi.org/10.1109/TPDS.2024.3492336>) document the pitfalls of software RAPL readers but evaluate Scaphandre against a minimal reader, not against Alumet. As with every rank in this chain, it orders attribution fidelity, not wall-plug coverage (see the Redfish note below).

**Shared parser.** `parse_metric_samples` in `score/prom_parser.rs` was extracted from `kepler/parser.rs` when Alumet became its second consumer: the code was already generic over `(metric_name, label_key)`. `parse_metric_samples_where` adds an optional `(label, value)` filter, used by Kepler only. `scaphandre/parser.rs` stays separate because it extracts two labels (`exe`, `cmdline`) in a single pass, so its scan loop legitimately diverges.

## Broker energy attribution

A broker poses the database's problem twice over: it burns the energy of an N+1 publish loop, it emits no span of its own, and it is very often managed, so there is no host to run an agent on. Perf Sentinel reuses the `database_waste` shape with the messaging-only ratio, `broker energy × (avoidable publish ops / total publish ops)`, reported as `green_summary.messaging_waste`. A measured or declared figure is broker host energy, which enters the totals as the `G_msg` host term once its carbon converts (see "Database and broker host terms" above). With neither source, the figure is the estimated form: the application-side share of the publish spans, the energy span scoring gave the publishing services, already inside the totals and holding no broker host energy, so it never enters them a second time.

**Why not a per-publish coefficient.** Covered below under "Why no per-publish coefficient can be a measurement". Broker power stops tracking throughput past roughly 20 % of capacity, so marginal energy is not a constant, and the three determinants (utilisation point, replication factor, topology) are invisible from a producer span. The figure is a workload-level measurement split by a count-based ratio, never a coefficient.

**Why `cloud_energy` could not be reused.** The obvious idea is to feed the broker through the existing SPECpower CPU% path. The per-op path blocks it three times over: `ops_snapshot_diff` produces no op delta for a workload that emits no spans, `cloud_energy/table.rs` guards on `ops == 0`, and the region gate in `carbon_compute.rs` is never reached. Only the Alumet-database pattern, which bypasses the span loop entirely, applies. `lookup_instance_power` is reused directly, but the surrounding machinery is not.

**Two sources, one accumulator.** `[green.alumet.broker]` measures the broker cgroup, a second `DbEnergyState` instance beside the database one. `[green.broker_static]` declares a provisioned cluster and needs no agent at all, which suits a provisioned cluster with a typed instance class (a managed Kafka or MQ cluster, self-managed VMs). Serverless and capacity-unit brokers have no provisioned node and cannot be declared. Its model is `E(n) = n × P_max`, resolved once at config load rather than per batch.

What that declared figure bounds is narrower than it reads. `SPECpower` covers CPU and baseboard, so it ceilings the declared vCPUs' compute and not the cluster's wall power, and a storage-bound broker can draw more. It also does not move when the application starts batching, which is a weakness for a figure meant to show remediation working. `MAX_BILLABLE_MS` truncates an idle stretch to one hour, so the declared figure under-counts there. All three are stated in `docs/LIMITATIONS.md`.

**Arbitration is the subtle part.** A measurement outranks a declaration, but "the measurement is live" is not the tick-level question it looks like.

- *Per interval, not per tick.* Alumet delivers retroactively: one delta covers every interval since the previous one, so a live series owns the gaps between its deltas too. Arbitrating on "did a delta land this tick" bills those gaps twice, once per model tag.
- *The series, not the endpoint.* `mark_alive` fires on every successful scrape whether or not the workload's label appeared, which is right for keeping banked energy alive across an idle workload. Ownership needs the stronger signal `has_recent_sample`, or a mistyped `label_value` leaves the endpoint answering forever and suppresses the declaration permanently, publishing nothing at all.
- *Banked energy is real.* When the series goes quiet, whatever it banked while live is delivered before the declaration takes the window. A label that was never seen has nothing banked, which lets a typo fall through to the fallback.
- *The declaration owns the stretch it billed.* From the tick a fallback bills until the series recovers, any series delta covering that wall clock is dropped via `discard_pending`, gated on an outage marker carried by `StaticBrokerState`. The marker makes this safe to apply on a stale tick as well as on the recovery tick: it is only set once a declaration has billed, so the first stale tick still delivers whatever the series banked while it was live. Discarding on every fallback tick regardless of the marker would wipe those joules.

**The figure carries its provenance.** `DbEnergyContext.model` is filled by whichever source populated the window, because nothing downstream can infer it. Its `Default` is the weakest of the four tags (`estimated`), so a caller that forgets to state provenance cannot claim a measurement. The periodic disclosure keeps four buckets rather than two: folding a declared cluster into `measured_energy_kwh` would publish an operator's statement about provisioned hardware as a reading of the broker. A CPU-interpolated `cloud_specpower` figure stays out of `measured_energy_kwh` too, in `modeled_energy_kwh`.

## Database energy attribution

The database figure has the broker's shape with the SQL-only ratio, and the same two sources. `[green.alumet.database]` measures the database cgroup. `[green.database_static]` with `placement = "dedicated"`, `nodes` and `instance_type` declares a provisioned cluster, billed at `E(n) = n × P_max` by the same `StaticBrokerState` ceiling under the `database_specpower` tag. That suits a managed database with a typed instance class, whose managed name resolves to its VM family. The ceiling's bounds on a database (a lightly loaded host, readers and standbys counted by the operator, managed storage, IOPS and network left out) are in `docs/LIMITATIONS.md`.

**Host groups.** A declaration of hosts of different sizes lists `[[...hosts]]` groups. `StaticHostsConfig::groups` turns them into single-group declarations, and the daemon builds one CPU probe and one ceiling per group, paired in `SubsystemSources`, so the live-versus-declared arbitration above runs per group without a change. `take_host_energy` sums the groups' live and declared parts. A window where any group billed its declaration takes the declared tag for the whole figure, with both parts summed, so a fallback is never published as a reading. The cloud scraper fetches every probe at once, and each subsystem's age gauge reads its oldest probe. Groups are refused next to the Alumet workload, which keeps the Alumet state the single group's live source.

**The arbitration is reused, not copied.** `take_broker_energy` arbitrates both subsystems unchanged: a fresh live series owns the timeline and advances the ceiling marker without billing, a stale one lets the ceiling bill and set the outage marker, and the delta that lands on recovery is discarded once. `take_host_energy` calls it for one subsystem. Every property listed under "Arbitration is the subtle part" above holds for the database as for the broker.

**One bundle per subsystem.** `EnergySources` carries `database` and `broker`, each a `SubsystemSources { live, live_staleness_ms, declared }`. The live state is the Alumet workload with the Alumet staleness, or the `DbEnergyState` the cloud scraper bills from the section's `cpu_query` with the cloud staleness (`3 × scrape_interval`). Load-time validation refuses a `cpu_query` next to the Alumet workload, so a subsystem has one live state at most. Each live state travels with its own staleness, so one subsystem's reading is never gated by the other's freshness window. With green scoring off, `host_sources` hands the loop two empty bundles, so nothing consumes banked energy that `score_green` would never read. The live cell keeps a host figure for twice the Alumet staleness or twice the cloud staleness when a CPU probe runs, whichever is longer, raised to `trace_ttl_ms` when either subsystem declares a ceiling, which has no scraper to bridge sub-second batches.

**Base tags.** `host_energy_context` builds a context only for a subsystem with a source the daemon bills, and its `model` is the base tag: `alumet_rapl` with an Alumet workload, otherwise `cloud_specpower` for a section with a `cpu_query`, the live source that query names (every shared section has one, D5/B5), and the declared tag for a ceiling without one. `patch_host_energy` keeps the base tag when a live reading fills the window and writes the declared tag (`database_specpower`, `broker_specpower`) when the ceiling does, so a figure names the source of its kWh. A shared section has no ceiling, so its windows always carry `cloud_specpower` and a stale probe bills nothing. A ceiling-less declaration without a `cpu_query` builds no context, and the estimated figure stays.

**The CPU probe.** `setup_cloud_scraper` builds one `HostProbe` per section with a `cpu_query`, database first. A dedicated one (`HostProbe::dedicated`) has the section's `nodes` and the `node_power()` envelope of its instance type, a shared one is described below, and `spawn_cloud_scraper` runs them on the cloud ticks after the service queries, whether or not a service reading succeeded. `fetch_host_cpu` runs one `fetch_cpu_percent`: a response with several series fails with `MultipleSeries`, and a failure or a non-finite value bills nothing, warns once until the next good reading and advances the subsystem's `*_cpu_last_scrape_age_seconds` gauge. `bill_host_probes` adds `nodes × interpolate_watts(idle, max, cpu) × elapsed / 3_600_000` kWh to the probe's state, `elapsed` being the seconds since the previous tick (the interval, longer when a slow tick delays the next one, the same span the service ops delta covers), with `add_window_kwh`, which also marks the sample, so `take_broker_energy` arbitrates the probe exactly like an Alumet series: after three intervals without a reading the ceiling bills the outage under the declared tag, and the first delta after recovery is dropped.

**The shared subtraction.** A shared probe (`HostProbe::shared`) is one node. Its envelope is the one of the group `shared_with` lists, which D7/B7 hold to one envelope, else the `node_power()` of its instance type, and its `group_key` is that group's trimmed query, the key of the `CloudGroup` reading the node. It bills its dynamic share only, `(max - idle) × clamp(cpu)/100`, the node's idle being already paid by its services. With an empty `shared_with` that share is billed and nothing is deducted. With a listed group, it needs a reading of `group_key` holding one series, else it bills nothing that tick, and it is capped by a joint budget per group: `budget_g = (max - idle) × clamp(c_g)/100` minus what earlier probes took on that group this tick, in probe order, database first, so a database and a broker on one node never bill more than its dynamic watts together. `bill_host_probes` runs before `apply_cloud_scrape` and returns the watts per group query. For a split group, `apply_cloud_scrape` publishes `P' = max(interpolate_watts(idle, max, c_g) - deductions[g], idle)` and splits it by op count. The per-service fallback (several series, mixed envelopes) never receives a deduction, and a listed group without a one-series reading bills its host nothing, so a host is never billed without being taken out of its node.

**Conservation.** The cap gives `P' >= idle` by construction, the `max` is a guard. On a tick where the group's services emitted ops, `Σ_services e × ops × 3.6e6 / interval + Σ_probes on g w = interpolate_watts(idle, max, c_g)`: the node is counted once, the hosts' share in the host terms and the rest in the services' coefficients. On a tick without ops, `w` is still billed and that tick's application remainder is unattributed, the services keeping their previous rows until they age out.

**The region never switches.** A context's `region` is the subsystem's effective region, `GreenConfig::host_region`: the static section's, else the Alumet workload's, else `default_region`. Load-time validation refuses a static and an Alumet region that differ, so the live and declared sources of one subsystem share it, and `patch_host_energy` never touches it. One cluster sits on one grid whichever source billed the window, so its carbon intensity does not change with the source.

## Kepler and Redfish attribution notes

The Kepler and Redfish integrations follow the same shared-state pattern as Scaphandre and cloud SPECpower (`ArcSwap`-backed `AgedEnergyMap`, `3 × scrape_interval` staleness gate, per-service `OpsSnapshotDiff`) but each carries its own methodology trade-offs that warrant a dedicated note.

**One source, one count, on every backend.** Each backend hands a source to `energy_state::split_by_ops` with the services that read it. The ops of the services active this tick are summed, the source's energy is divided by that sum, and each active service gets the resulting `energy_per_op`, so `energy_per_op × ops` adds back up to the reading. The source is a Kepler or Alumet label value (grouped by `energy_state::services_by_key` over `service_mappings`), the one Scaphandre process a `process_map` matcher selects, a Redfish chassis, or a cloud CPU query returning a single series. A service with no ops this tick keeps its previous row. A source read by one service gives the same coefficient as before the split.

**Kepler counter-delta semantics.** Kepler exports a monotonic cumulative joule counter per container/process, unlike Scaphandre's instantaneous microwatt gauge. The scraper task holds a `HashMap<label value, last_raw_joules>`, one counter per label however many services map to it, and on every tick computes `delta = current - previous`, where `current` is the SUM of every counter sharing the mapped label value within one zone. Kepler emits one series per zone and the zones overlap (`package` contains `core`), so `parse_metric_samples_where` drops the rows whose `zone` label differs from `[green.kepler] zone` before the sum. Rows without a `zone` label pass through. A container name repeated across pods yields several series, and a last-write-wins read would flip between counters with exposition order. The entry is emitted only when `delta > 0.0 && delta.is_finite()`. The filter covers Kepler exporter restarts: the counter resets to zero, `current < previous` produces a negative delta, and the guard drops it. Non-finite readings (`NaN`, `±Inf`) are also dropped. The next scrape produces the next meaningful delta from the fresh baseline. The first observation per label value (no `previous`) emits no delta. The raw counter is recorded for the next scrape.

**Kepler scrape mode (direct vs Prometheus-mediated).** Kepler typically runs as a Kubernetes `DaemonSet` (one pod per node). The current `[green.kepler]` integration performs a direct GET and therefore needs an endpoint that exposes Kepler series themselves, either one node-local exporter per Perf Sentinel or a federation/proxy endpoint exposing aggregated series. A Prometheus server's own `/metrics` endpoint is not such an endpoint. A future `source = "prometheus"` mode will issue PromQL queries against an upstream Prometheus. The `metric_kind` enum already distinguishes the Kepler series to read.

**Redfish node-level attribution formula.** Redfish exposes one wattage reading per chassis, not per service. The scraper turns that into a per-service energy-per-op coefficient via:

```
chassis_joules = chassis_watts × scrape_interval_secs
total_ops      = Σ ops_delta(service) for service ∈ mapped(chassis)
energy_per_op  = (chassis_joules / 3_600_000) / total_ops    (in kWh per op)
```

Every service mapped to the chassis receives the same `energy_per_op` for that scrape window. This is the correct interpretation of node-level power until finer signal is available, and it is documented as a known coarseness in `docs/LIMITATIONS.md` "Redfish BMC precision bounds". Idle chassis (no ops mapped this window) leave every service's previous entry untouched, with no division by zero and no flapping. Non-finite, null, zero, or negative wattage readings are rejected as BMC transitional states, and the previous coefficient is preserved.

**Redfish TLS limitation.** Most BMCs ship with self-signed certificates by default. Perf Sentinel's shared `http_client::build_client` uses `hyper-rustls` with the Mozilla roots plus the PEM certificates of `SSL_CERT_FILE`, so a self-signed cert is rejected unless it sits in that bundle. The `RedfishConfig::ca_bundle_path` field anticipates a per-endpoint CA bundle, but its PEM loading is deferred to a later release. Setting `ca_bundle_path` today causes the scraper to log an `ERROR` and refuse to start. This fail-loud behavior lets operators with self-signed BMCs see the gap immediately rather than discover it during a TLS handshake far from the config they set. A BMC certificate issued by a private CA, or a self-signed one, is trusted once it is in `SSL_CERT_FILE`, provided its subject alternative names cover the endpoint host. A self-signed one must also not be a CA certificate: rustls-webpki rejects a CA certificate presented as the server certificate (`CaUsedAsEndEntity`). Otherwise the workarounds in the current release are a reverse proxy that presents a trusted cert, or HTTP on a trusted network segment.

**Redfish vendor JSON variance.** BMC vendors serve slightly different shapes under `/redfish/v1/Chassis/{id}/Power`, and some no longer serve it. The `legacy_power` schema reads `PowerConsumedWatts` of the `PowerControl` entry whose `PhysicalContext` is `Chassis`, else of entry 0, since DMTF does not require entry 0 to cover the whole chassis. The `environment_metrics` pointer `/PowerWatts/Reading` and the `sensor` pointer `/Reading` are fixed per schema, and a `sensor` body is read only when its `ReadingUnits` is `W` and its `PhysicalContext` is `Chassis` or absent. v0.7.6 removed the `power_path` field, so vendor OEM properties are not configurable. The parser rejects `null`, `0`, negative, and `NaN` as invalid so transitional BMC states do not poison the coefficient.

**Redfish rate-limit defense.** `scrape_interval_secs` is clamped to `[15, 3600]` for Redfish (compared to `[1, 3600]` for Scaphandre and Kepler). A BMC is a small management controller that other tools query too, and polling it faster than its readings refresh adds load without adding information. A throttled request (HTTP 429) counts as a failed scrape. Default is 60 s.

**Accepted SSRF surface.** The Kepler, Redfish, Scaphandre and cloud-energy scrapers all fetch from a loopback or RFC 1918 URL (`http://127.0.0.1:9102/metrics`, `https://10.0.0.5/redfish/v1/...`). These targets are expected: Kepler typically runs as a `DaemonSet` on the same node, BMCs live on management networks, Scaphandre exposes a local Prometheus endpoint. Config-load validation refuses URLs with embedded credentials (`@`) or control characters, and the body cap inside `http_client::fetch_get` (8 MiB) bounds the per-fetch memory. The shared `hyper-util` legacy client is built without redirect-following so a malicious endpoint cannot 302 the scraper to `http://169.254.169.254/`. The deployment-time guarantee is that every URL the daemon reaches is operator-supplied via `.perf-sentinel.toml`, never derived from external input (spans, BMC responses, Prometheus query results).

**Two-axis carbon tagging.** Energy fidelity (`E`, ranked by [`carbon_compute::higher_fidelity_measured`]) and grid-intensity fidelity (`I`, surfaced by [`region_breakdown::select_co2_model_tag`]) are independent axes. A single window can carry `co2.model = "electricity_maps_api"` (real-time intensity is the highest-fidelity `I` source) while `per_service_energy_model` reports `"scaphandre_rapl"` for the same service (RAPL is the highest-fidelity `E` source). Tagging the report by the most precise `I` source while the per-service breakdown tracks `E` lets auditors see both dimensions without folding them into a single tag.

**Naming the energy source on display.** Four display surfaces name the `E` source from per-service coverage: three terminal surfaces through `GreenSummary::energy_source_label`, and the dashboard's Energy card with the same rules in JavaScript. A service counts as covered once its `per_service_measured_ratio` is above zero. The label reads `source <tags>` when every service is fully covered, `source <tags> on N of M services · rest modeled from I/O counts` when they mix, and `modeled from I/O counts` when none is. The modeled part is followed by `· calibrated` when `GreenSummary.energy_calibrated` is set (the `ReportFlags` calibration flag, which `select_co2_model_tag` drops behind a measured or real-time tag) or a tag carries `+cal`, for reports written before the field. The window `energy_model` is never displayed as the source: it follows `select_co2_model_tag`, so it reads `electricity_maps_api` on a daemon with Electricity Maps, and `io_proxy_vN` names the intensity tier. Tags outside `[A-Za-z0-9_+-]{1,64}` are dropped before display, which keeps a hostile `--input` report out of the terminal and the page. They are the GreenOps tab of the HTML dashboard (an `Energy` card after `Total CO2`), the `analyze` terminal summary, the `inspect` analyze panel and the `query monitor` Energy tab, whose By-service source column reads `I/O counts` for an uncovered service.

## Electricity Maps real-time intensity integration

The `[green.electricity_maps]` block enables real-time grid carbon intensity polling. The daemon scraper periodically queries the Electricity Maps `/carbon-intensity/latest` endpoint per zone and feeds the result into the per-tick `CarbonContext`, where it overrides annual and hourly profiles for matched cloud regions. Documented at <https://app.electricitymaps.com/developer-hub/api/getting-started>.

**Per-zone deduplication.** The scraper iterates over `region_map` (`cloud_region -> zone`) but a single zone is fetched at most once per tick, even when several `cloud_region` keys point to the same zone (typical multi-AZ setups, or `aws:eu-west-3` and `local-k3d` both pinned to `FR`). The reading is then dispatched to every matching `cloud_region`. This keeps the API call count proportional to the number of distinct zones, not to the size of `region_map`. This matters on quota-constrained tiers. Commercial plans are priced per zone, and the same zone mapped from staging and prod still costs one call per tick.

**Estimation metadata.** The Electricity Maps API surfaces two optional fields alongside `carbonIntensity`:

```json
{
  "zone": "FR",
  "carbonIntensity": 56.0,
  "isEstimated": true,
  "estimationMethod": "TIME_SLICER_AVERAGE"
}
```

`isEstimated` is `true` when the API filled a gap (Tier B/C zone, or temporal hole bridged by an algorithm such as `TIME_SLICER_AVERAGE`), and `false` for fully measured values. Perf Sentinel parses both fields with `#[serde(default)]` to stay forward-compatible if a future API version stops emitting them.

The flags propagate through `IntensityReading` (state) into the per-tick `CarbonContext.real_time_intensity` and finally into the per-region accumulator. The `green_summary.regions[]` row exposes them as two optional fields:

```json
{
  "status": "known",
  "region": "eu-west-3",
  "intensity_source": "real_time",
  "grid_intensity_gco2_kwh": 56.0,
  "intensity_estimated": true,
  "intensity_estimation_method": "TIME_SLICER_AVERAGE",
  "co2_gco2": 1.234
}
```

Both fields use `#[serde(skip_serializing_if = "Option::is_none")]` so consumers that ignore them continue to deserialize the row unchanged. The fields only appear when `intensity_source == "real_time"`. Spans falling back to annual or hourly profiles never carry the metadata, even if the accumulator captured it from a sibling span.

This is the signal Scope 2 reports need to distinguish measured emissions from modeled ones. Auditors typically allow estimated values when the methodology is documented. Surfacing the algorithm tag (`TIME_SLICER_AVERAGE`, `GENERAL_PURPOSE_ZONE_DEVELOPMENT`, etc.) makes the audit trail self-contained.

### User-facing rendering (0.5.10)

The two fields are surfaced in the two user-visible rendering layers so operators read the distinction at a glance.

**Dashboard.** The Regions table in the GreenOps tab carries a sixth column `Estimated`. Three visual states: an orange `Estimated` badge when `intensity_estimated == true` (hover surfaces a tooltip with the `intensity_estimation_method`), a green `Measured` badge when `intensity_estimated == false`, and a neutral dash for rows whose `intensity_source` is not `real_time`. Annual / hourly / monthly_hourly profiles carry no estimation metadata, so the field stays `None` end-to-end. Both badges reuse the existing palette CSS variables (`--color-background-warning`, `--color-text-warning`, `--color-background-success`, `--color-text-success`) so dark and light themes adapt automatically.

**Terminal.** The `print_green_summary` per-region line gains a suffix after the `source: real_time` field. Format:

```
- fr: 42 I/O ops, 0.000123 gCO₂ (56 gCO₂/kWh, source: real_time, estimated/TIME_SLICER_AVERAGE)
- de: 24 I/O ops, 0.000456 gCO₂ (380 gCO₂/kWh, source: real_time, measured)
- us-east-1: 12 I/O ops, 0.000789 gCO₂ (410 gCO₂/kWh, source: annual)
```

The suffix is empty when `intensity_estimated` is `None`, so existing log scrapers keep matching pre-0.5.10 line shapes.

### API version (0.5.11)

Perf Sentinel targets the `Electricity Maps` API v4 endpoint by default since 0.5.11. Earlier releases defaulted to v3, which Electricity Maps still serves but considers legacy. The migration was triggered by the v4 promotion to "latest" in the developer hub reference (<https://app.electricitymaps.com/developer-hub/api/reference>) and is forward-defense against an eventual v3 retirement.

The response schema on the `carbon-intensity/latest` endpoint is byte-identical between v3 and v4, so the migration is transparent for downstream consumers. `green_summary.regions[]` rows are unchanged regardless of the configured API version, and the parsing path is the same struct.

Backward compatibility: existing `.perf-sentinel.toml` configs that pin `endpoint = "https://api.electricitymaps.com/v3"` keep working. The scraper detects the legacy path at startup via `ApiVersion::from_endpoint`, which matches `.../v3` at end of URL or `.../v3/...` in path, with word-boundary guards against false positives like `/v30` or `/v300`. It then emits a `tracing::warn!` message once per daemon start, pointing the operator to the v4 migration. Since 0.5.12 `ApiVersion::from_endpoint` is the single source of truth and is also consumed by the `green_summary.scoring_config.api_version` field. The endpoint string flows through `sanitize_for_terminal` before being logged so a hostile TOML cannot inject ANSI control bytes into the daemon log stream.

### Scoring config transparency (0.5.12)

The `green_summary.scoring_config` object exposes the runtime configuration of the Electricity Maps integration so auditors and Scope 2 reporters can see which carbon model produced the numbers without reading the operator's TOML. Three fields, each derived from `ElectricityMapsConfig` at config load time via `ScoringConfig::from_electricity_maps`:

- `api_version`: detected from `api_endpoint` via `ApiVersion::from_endpoint`. One of `v3` (legacy), `v4` (default), `custom` (proxy or mock without `/vN` suffix).
- `emission_factor_type`: mirrors the TOML knob, one of `lifecycle` (default) or `direct`.
- `temporal_granularity`: mirrors the TOML knob, one of `hourly` (default), `5_minutes`, `15_minutes`.

**Scope of the surface.** `scoring_config` started (0.5.12) as the Electricity Maps client configuration only, a partial methodology footprint rather than the full SCI input vector. 0.9.25 added the coefficients that scale the figures: `embodied_per_request_gco2`, `network_energy_per_byte_kwh` (the fixed value since the key was deprecated), `per_operation_coefficients` and `use_hourly_profiles`. It also added an `electricity_maps` flag, because the object now ships on every green-scored run and its presence alone no longer means the API is configured. What a strict replay still lacks is the per-region PUE drawn from the embedded provider table, recoverable only if the Provider classification is stable across runs. The disclosure republishes the same coefficients under `methodology.calibration_inputs.scoring_coefficients`, folded from the archived windows rather than read from the machine running `disclose`.

**Backward compat.** The field is `None` (and the dashboard bandeau / terminal line are hidden) when `[green.electricity_maps]` is not configured, so reports produced without Electricity Maps stay shape-identical to pre-0.5.12. The wire form is additive on the JSON `green_summary` via `#[serde(skip_serializing_if = "Option::is_none", default)]`, so pre-0.5.12 baselines fed back through `report --before` keep parsing.

**Threading.** `Config::carbon_context()` populates `CarbonContext::scoring_config: Option<ScoringConfig>` from the loaded `green_electricity_maps`. `score_green` reads it from the context and copies it into the resulting `GreenSummary`. The daemon's per-tick `build_tick_ctx` inherits the field via the existing `Cow::Owned(ctx)` clone path, no per-tick rebuild. The CLI batch pipeline gets it directly from the once-built `CarbonContext`.

**Daemon snapshot path.** Since 0.5.13, `/api/export/report` serves a live `green_summary` refreshed by the event loop after each batch (regions, top offenders, avoidable I/O ratio, CO2 numbers). `scoring_config` is stitched on top from the daemon's startup `Config`, so the audit chip and the GreenOps tab both surface on the rendered HTML when an operator pipes the snapshot through `perf-sentinel report --input -`. The earlier 0.5.12 limitation (snapshot returned `GreenSummary::disabled(0)` and only the `scoring_config` field was patched, hiding the GreenOps tab) is removed.

**Defense against terminal injection:** the three fields are typed Rust enums with bounded variants, so the terminal renderer in `print_green_summary` does not need to wrap them in `sanitize_for_terminal` (unlike `intensity_estimation_method` which carries a free-form `String` from `--input` JSON). The HTML chip rendering uses `textContent` (not `innerHTML`) and `setAttribute("title", ...)`, both of which auto-escape.

## Per-operation energy coefficients

The proxy model uses a single `ENERGY_PER_IO_OP_KWH` constant (0.1 mWh) for every I/O operation the emitting service issues. This treats a read-only `SELECT` hitting an index the same as a disk-heavy `INSERT` writing to WAL and data pages. The per-operation coefficient feature refines this by applying a multiplier based on the operation type. The multipliers are relative weights on the emitting service's own cost: they rank operation classes and bill no database host.

**SQL verb multipliers.** The verb is extracted from the first word of the `target` field (the raw SQL statement), not from the `operation` field. This is necessary because OTLP-ingested spans store `db.system` (e.g., "postgresql") in `operation`, not the SQL verb. The first whitespace-delimited token reliably gives the SQL verb across all ingestion formats (native JSON, OTLP, Jaeger, Zipkin).

| SQL verb | Multiplier | Rationale                            |
|----------|------------|--------------------------------------|
| SELECT   | 0.5x       | Read-only index lookup, no WAL write |
| INSERT   | 1.5x       | WAL write + data page write          |
| UPDATE   | 1.5x       | Read + write                         |
| DELETE   | 1.2x       | Mark + WAL                           |
| Other    | 1.0x       | DDL, EXPLAIN, BEGIN, etc.            |

**HTTP payload size tiers.** For HTTP spans, the multiplier depends on `response_size_bytes` (extracted from OTel `http.response.body.size` or legacy `http.response_content_length`).

| Payload size | Multiplier | Threshold        |
|--------------|------------|------------------|
| Small        | 0.8x       | < 10 KB          |
| Medium       | 1.2x       | 10 KB to 1 MB    |
| Large        | 2.0x       | > 1 MB           |
| Unknown      | 1.0x       | attribute absent |

**Messaging spans are unweighted (1.0x).** A publish is not given the HTTP tiers, even though `messaging.message.body.size` is ingested into the same `response_size_bytes` field. The tier boundaries encode a web payload distribution: 1 MB is Kafka's default `max.message.bytes`, a protocol ceiling rather than a large message, so under a default broker configuration nearly every message would land in the 0.8x tier. The result would be a near-constant 20% discount rather than a size-sensitive model. None of the three sources below measured a broker, and none gives a metered ratio per operation to borrow. The size attribute is ingested so a measured coefficient can be calibrated later through `calibrate` against an Alumet run on a broker bench. No such run exists yet, and the SQL weights did not come from one either: they are set by judgement.

**Why no per-publish coefficient can be a measurement.** Beyond the absence of a published figure, a broker's power need not track its message rate. An ACM/SPEC ICPE 2026 study of Kafka and Redpanda on HDD, SATA SSD and NVMe hardware finds that storage technology is the primary determinant of throughput and that "the two brokers exhibit distinct energy proportionality properties" (G. Kp, G. Pierre, R. Rouvoy, "Energy-Efficient Right-Sizing of Kafka-like Message Brokers for IoT Workloads", ICPE 2026, doi:10.1145/3777884.3797015, read through its abstract only). Where power is not proportional to load, the energy of one more publish departs from the average, and any per-operation coefficient is an amortized allocation of power rather than a measurement of marginal work. An older wattmeter study points the same way at the storage layer: on the Filebench Web workload, Ext2 peaked at 8,160 operations per second at an average 239 W, while XFS peaked at 70,992 operations per second "with only 29% more power consumption" (Sehgal, Tarasov, Zadok, "Evaluating Performance and Energy in File System Server Workloads", USENIX FAST 2010, section 5.1). That works out to about 6.7x less energy per operation for the same workload (our arithmetic: 70,992 / 8,160 / 1.29), or 7.2x from the bars of the paper (229 against 32 operations per joule, figure 3b). This is the most contrasted of the four workloads they test: between the best and the worst file system with default options, the gap is 4.4x on the mail server, 2.0x on the file server and 1.2x on the database (figures 5b, 4b and 6b), and XFS comes last on the first two. The authors add two reserves: the Ext2 runs have a standard deviation "as high as 80%", and with reads only, without log appends, XFS lags Ext2 by 11% (section 5.2). Energy per operation is dominated by fixed power and by the throughput the software stack reaches on a given mix of operations, so a fixed cost per type of operation does not carry over from one stack to another. This bounds what the whole proxy model can claim, SQL and HTTP coefficients included, and it is why the messaging coefficient asserts nothing.

Two Kafka defaults also break the naive "one publish equals one durable write" reading, in opposite directions. `flush.messages` defaults to `Long.MAX_VALUE` and the project itself recommends against setting it ("we recommend you not set this and use replication for durability and allow the operating system's background flush capabilities as it is more efficient"), so billing one fsync per publish is wrong. Conversely, the typical durable setup (replication factor 3, `min.insync.replicas=2`, `acks=all`) yields about one append per replica, and that fan-out is driven by `replication.factor`, not by `acks`.

**Standards footing.** The Green Software Foundation SCI specification (text v1.1.0, not the paid ISO/IEC 21031:2024 publication, which was not consulted) permits a modelled value: "In situations where there is a lack of access, capability, or rights to the necessary real-world data, the SCI allows for data generated through modeling, using best estimates instead." That is a conditional fallback tied to the data being inaccessible, not a free choice, and no GSF sub-specification covers broker or messaging workloads.

**Sources.** The weights are Perf Sentinel's own heuristic, informed by academic DBMS energy studies (Z. Xu, Y.-C. Tu, X. Wang, "Exploring Power-Performance Tradeoffs in Database Systems", IEEE ICDE 2010, pp. 485-496; Tsirogiannis, Harizopoulos, Shah, "Analyzing the Energy Efficiency of a Database Server", SIGMOD 2010, pp. 231-242; Lella et al., "Towards Comprehending Energy Consumption of Database Management Systems - A Tool and Empirical Study", EASE 2024, pp. 272-281, doi:10.1145/3661167.3661174, preprint arXiv:2311.08961 as "DBJoules") and by the Cloud Carbon Footprint methodology. None of these studies measures a per-verb SQL cost. Tsirogiannis et al. compare relational operators by CPU power, Xu et al. choose query plans by weighing estimated power against estimated time, and DBJoules estimates energy from CPU utilization and TDP rather than metering it. On MySQL and PostgreSQL, its estimates per verb (table I of the preprint) follow the order of the weights in one case of eight only. The weights scale the emitting service's own per-op cost and bill no database host. Both the ordering (SELECT < DELETE < INSERT/UPDATE) and the absolute values are assumptions, not measured ratios.

**Where it plugs in.** In `compute_carbon_report`'s span loop, the proxy fallback path applies the coefficient:

```rust
let proxy_energy_kwh = if ctx.per_operation_coefficients {
    ENERGY_PER_IO_OP_KWH * energy_coefficient(&span.event)
} else {
    ENERGY_PER_IO_OP_KWH
};
```

When measured energy is available (any measured backend), the coefficient is NOT applied: the measured backend replaces the proxy on the same perimeter, the emitting service's host.

**Hot path detail.** The `energy_coefficient()` function is `#[inline]` and avoids allocation: it uses `split_ascii_whitespace().next()` (lazy, stops at the first space) for verb extraction and `eq_ignore_ascii_case` for matching instead of lowercasing. The most common verb (SELECT) matches on the first comparison.

**Config toggle.** `[green] per_operation_coefficients = true` (default). Set to `false` to use the flat constant. The model tag stays `io_proxy_v1`, `io_proxy_v2` or `io_proxy_v3` regardless of this toggle. The per-operation coefficients are a refinement of the proxy model, not a new model class.

## Network transport energy

For cross-region HTTP calls, the energy cost of moving bytes over the internet backbone can be significant. Perf Sentinel offers an optional network transport energy term.

**The formula.**

```
energy_transport_kwh = bytes_transferred * ENERGY_PER_BYTE_KWH
transport_co2        = energy_transport_kwh * source_region_intensity * source_pue
```

The default coefficient is `4e-11 kWh/byte` (0.04 kWh/GB), a conservative default below recent whole-network averages. The Sustainable Web Design Model v4 uses 0.059 kWh/GB operational (plus 0.013 embodied) for networks, a figure that includes access networks which cross-region server traffic does not traverse. Inter-datacenter coefficients run as low as 0.001 kWh/GB (the Cloud Carbon Footprint networking coefficient, applied to gigabytes in their estimator). We take the default as a high value for cross-region server traffic, by judgement: no source cited here measures that traffic. Mytton, Lundén and Malmodin (2024, "Network energy use not directly proportional to data volume", Journal of Industrial Ecology 28(4):966-980, doi:10.1111/jiec.13512) find that network energy is not directly proportional to data volume, so simple kWh/GB calculations "are insufficient", and propose a power model approach instead (abstract). A per-request kWh/GB term like this one is therefore a directional figure, published with low and high bounds. Since 0.9.25 the coefficient is fixed rather than configurable, so every disclosure scales transport identically, and the disclosure publishes the term with bounds from the sourced range too: 0.001 kWh/GB low (Cloud Carbon Footprint) and 0.059 kWh/GB high (SWDM v4 network segment), as `transport_kgco2eq_low` / `transport_kgco2eq_high`. The high value is a world average over whole networks, not a ceiling, see [LIMITATIONS.md](../LIMITATIONS.md#network-transport-energy).

The carbon intensity and PUE of the **source** region (where the data originates) are used, since the network infrastructure serving the request is co-located with the source.

**Cross-region detection.** Transport energy is only computed when caller and callee are in different regions. The mechanism:

1. **Caller region**: resolved via the standard chain (`span.cloud_region` > `service_regions[service]` > `default_region`).
2. **Callee region**: the hostname is extracted from the HTTP target URL (e.g., `order-api` from `http://order-api:8080/api/orders`), then looked up in `ctx.service_regions`. If the hostname is not mapped, Perf Sentinel conservatively assumes same-region (no transport term).
3. If both regions resolve and differ (case-insensitive comparison), the transport energy is computed and accumulated.

**What triggers it.** Two conditions must both be true for a span to contribute transport energy:

- The span is an HTTP outbound call (`event_type == HttpOut`)
- The span has a `response_size_bytes` value (from OTel `http.response.body.size`)

**Report output.** Transport CO2 appears as `transport_gco2` in both `CarbonReport` and `GreenSummary`. It is included in the SCI total: `total_mid = operational + embodied + transport`. The field is omitted from JSON when zero, which is the case whenever no cross-region call carried a response size.

**Config.** No `[green]` key gates the transport term any more. `include_network_transport` and `network_energy_per_byte_kwh` are both deprecated and ignored since 0.9.25, parsed only to warn: gating the computation made two reports non-comparable, a configurable coefficient let two disclosures scale the same traffic differently, a zero silently erased the term, and a display toggle on a figure that is always disclosed had no remaining justification.

**Hot path optimizations.** The transport path runs inside the per-span scoring loop. Two micro-optimizations avoid allocations in the common case:
- The hostname extracted from the URL is compared against `service_regions` with a probe-before-allocate pattern: `to_ascii_lowercase()` is only called when the hostname contains uppercase bytes (rare for Kubernetes/Docker service names).
- The caller region reuses `region_ref` already resolved earlier in the same loop iteration instead of calling `resolve_region` again.

**Top-offender `co2_grams` scalar.** The per-offender `co2_grams` uses the flat `ENERGY_PER_IO_OP_KWH` constant, not the per-operation coefficients. When `per_operation_coefficients` is active (the default), `co2_grams` is set to `None` to avoid an inconsistency with the per-region breakdown. The top-offender ranking (by IIS) is unaffected since IIS counts operations, not CO2.

**Limitations.** See `docs/LIMITATIONS.md` "Network transport energy" for the full discussion: wide estimate range, no CDN effects, no compression modeling, config-based region detection only, no last-mile modeling.

## Energy state cache coherency

Both the Scaphandre scraper and the cloud SPECpower scraper publish per-service `energy_per_op_kwh` readings to the scoring path on every tick. The two states share an `ArcSwap`-backed storage in `crates/sentinel-core/src/score/energy_state.rs`. The two public types (`ScaphandreState` and `CloudEnergyState`) are thin newtype wrappers that delegate to `AgedEnergyMap` and keep their nominal identity for type-safe plumbing through the daemon.

The design is read-heavy and write-rare:

- **Writes**: once per scrape interval (default 5s for Scaphandre, 15s for cloud energy) by a single task.
- **Reads**: once per `process_traces` tick (typically multiple per second under real OTLP load).
- **Consistency**: readers get the `Arc` that was current when they called `load_full`, writers do not block anyone.

`ArcSwap` was picked over `RwLock<HashMap>` because the `process_traces` reader path is on the hot loop, and the swap pointer-exchange is wait-free vs an `RwLock` that briefly blocks on `read()` when a writer holds the lock.

## Confidence field on findings (planned perf-lint interop)

A `confidence` field is stamped on every `Finding` in the JSON and SARIF report, indicating the source context of the detection. The value is set by the pipeline caller: `pipeline::analyze_with_traces` sets `CiBatch` in batch mode when it detects a CI environment and `LocalBatch` otherwise (`Confidence::batch_for_ci`), and `daemon::process_traces` derives it from `config.daemon.environment` in streaming mode. Detectors themselves never reason about confidence. They emit `Confidence::default()` and the caller overrides it.

Values:

| Confidence          | Source                                                   | SARIF rank |
|---------------------|----------------------------------------------------------|------------|
| `LocalBatch`        | `analyze` batch mode, no CI environment detected         | 15         |
| `CiBatch`           | `analyze` batch mode, CI environment detected            | 30         |
| `DaemonStaging`     | `watch` daemon with `[daemon] environment="staging"`     | 60         |
| `DaemonProduction`  | `watch` daemon with `[daemon] environment="production"`  | 90         |

The field surfaces in:

- **JSON report**: every finding object includes `"confidence": "local_batch"` / `"ci_batch"` / `"daemon_staging"` / `"daemon_production"`.
- **SARIF v2.1.0**: per-result `properties.confidence` bag entry AND a standard SARIF `rank` value (0-100).
- **CLI terminal output**: NOT displayed (the terminal stays clean for interactive use).

The planned consumer is perf-lint, a companion IDE integration (not yet published), which will import runtime findings from Perf Sentinel's JSON output and apply a severity multiplier based on the confidence. Any custom tooling consuming the same JSON or SARIF output can use the field the same way. See `docs/INTEGRATION.md` "Finding confidence field" for the integration example.

## Calibrating the proxy against a real wattmeter

`calibrate.rs` backs the `calibrate` subcommand, which turns a measured power CSV into per-service calibration entries for the I/O proxy. It closes the gap between "a directional coefficient" and "a directional coefficient anchored on your hardware" without requiring an agent at runtime.

For each service present in both the traces and the readings, the ops and the energy are counted over the same interval, the service's own window. The factor is measured against the weighted proxy: with `per_operation_coefficients` on, `factor = total_energy_kwh / (ENERGY_PER_IO_OP_KWH × Σ w_i)`, `w_i` being the per-verb weight of each op, and with it off, `factor = measured_energy_per_op_kwh / ENERGY_PER_IO_OP_KWH`. Each entry also records `measured_energy_per_op_kwh`, `total_ops`, `total_energy_kwh` and `mean_weight = Σ w_i / total_ops`, and the `[calibration]` table records `per_operation_coefficients`. At load time the weighting of the running config decides: a service with `mean_weight` is priced `measured_energy_per_op_kwh × weight / mean_weight` with weights on and `measured_energy_per_op_kwh` with weights off, so it is billed its measured energy in total whatever its verb mix. A file written before `mean_weight` prices its services on the flat proxy, `ENERGY_PER_IO_OP_KWH × factor` with the weights ignored for them, which is what its factor meant, and loads with a single warning asking to recalibrate. A service with zero ops in its window is skipped rather than assigned a factor, since dividing by it would manufacture a number out of no evidence.

Readings must cover the service's own host share only. Database or broker power belongs to `[green.alumet.database]`, `[green.database_static]`, `[green.alumet.broker]` or `[green.broker_static]`, and folding it into a service's reading counts it twice once a host source is declared.

Two input shapes are accepted and auto-detected from the CSV header. `timestamp,service,power_watts` is integrated into energy over the interval between consecutive readings of the same service, so interleaved services do not corrupt each other's intervals. A `timestamp,service,energy_kwh` row covers the interval since the previous row of its service. The first `energy_kwh` row of a service only opens the window: it does not say since when it runs, so its energy is not counted, and a service needs at least two rows. The ops counted are those timestamped from the start of the window to the last row, inclusive. Comment lines starting with `#` are skipped, because wattmeter exports routinely carry a preamble.

The factor is a mean energy per op over the window, host idle power included. It is an attributional share of the host, not the marginal energy of one more op (see [METHODOLOGY.md](../METHODOLOGY.md#avoidable-energy-is-an-attributional-share)). `calibrate` warns for a service calibrated on fewer than 1,000 ops (`MIN_CALIBRATION_OPS`). The threshold is a judgement, not a statistical bound.

This does not make the figure a measurement. The result still depends on the count-based ratio and still carries a model tag (`io_proxy_*+cal`) saying it is a calibrated model rather than a reading, with an energy factor of ×/÷2 in the carbon bounds (a judgement covering the calibration measurement and its extrapolation to the current traffic). A calibration derived on one workload mix and applied to another inherits that mix's assumptions, which is why the factor is per service and not global.
