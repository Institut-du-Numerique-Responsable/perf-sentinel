# Scientific sources

Fixture, cut from the real registry. It keeps the shape of every part the page reads.

## How to read an entry

Each entry carries one status from this closed list. The list grows only through an amendment of the design spec.

| Status | Covers |
|---|---|
| peer-reviewed journal | an article accepted by a journal after review |
| peer-reviewed conference | a reviewed conference paper (ICSE, SIGMOD, ICDE, CCGrid, ISCA, ATC...) |
| peer-reviewed workshop | a lighter review (PECS, HotPower, CLUSTER Workshops...) |
| preprint, not peer-reviewed | arXiv, HAL, a technical report without review |
| standard or specification | ISO/IEC 21031 (SCI), the GHG Protocol, the GSF SCI specification |
| institutional guidance | UNEP/SETAC, WBCSD, RGESN (ARCEP, Arcom, ADEME) |
| dataset | Ember, SPECpower_ssj2008, ADEME Base Carbone, Electricity Maps, grid operator feeds |
| thesis | a master's or doctoral thesis, a supervised project thesis |
| industry report | a survey or report by a company, a provider or a vendor, a provider methodology page |
| tool documentation | the documentation, methodology page or project blog of a tool or model |

Each "Read" line opens with one read level from this closed list, never stronger than what was read, then says what was read, where, and when it was checked, written `checked <YYYY-MM>`.

| Read level | Covers |
|---|---|
| full text | the whole text of the version or page named after the level, with any part left out stated |
| some sections | the sections, chapters, pages or figures named after the level, not the whole text |
| abstract only | the abstract alone, from the record or index named after the level |
| `via <source>` | the source read through the named script, client or secondary source, not itself |
| page checked | a portal, platform or page reached and checked, its content not re-derived, written `page checked <YYYY-MM>` |

An entry follows this template. The heading is the author-year key, identical in the English and the French registry, so that the anchors are the same in both languages.

    ### Khan et al. 2018

    - **Citation:** <authors>, "<title>", <venue> <volume(issue)>, <year>. doi:<DOI> (preprint arXiv:<id> where relevant).
    - **Status:** <status from the list above>
    - **Read:** <read level from the list above>, <what was read and where>, checked <YYYY-MM>.
    - **Establishes:** <one or two sentences true to the source>
    - **Used in Perf Sentinel for:** <link to the doc section or the constant>
    - **Does not support:** <only when a misuse is tempting>

## How to add a source

1. Add the entry under its domain with the template above and a status from the list.
2. Open the "Read" line with a read level from the list, then say what was actually read and when. A dataset read through a refresh script or an API reads "via <script or API>, checked <YYYY-MM>".
3. Write nothing in the "Establishes" line that the reader did not see in the source.
4. Add the same entry, with the same heading and the same identifiers, to the [French registry](FR/SOURCES-FR.md).
5. Give a new engine figure its row in both tables.

`scripts/check-sources.sh` fails when:

- a DOI or an arXiv id cited in `docs/` or `crates/` is missing here
- an id of this file is missing from the French registry

`scripts/check_sources_registry.py` fails when:

- an entry misses a field, or carries a status or a read level outside the closed lists
- an entry differs from its French twin in status, read level, domain or "Does not support" line
- a row of the [Figures](#figures) table cites an anchor that is no entry, or differs from its French row
- a row marked `checked` differs from its constant in the Rust sources
- a domain with entries has no "Used for" line
- an item of [What Perf Sentinel does not claim to know](#what-perf-sentinel-does-not-claim-to-know) links to no entry
- a French domain heading lacks the English anchor

## What Perf Sentinel does not claim to know

No entry of this registry grounds the items below, as the linked entry or the row of the [Figures](#figures) table says.

### A measured energy cost per I/O operation

No study validates a per-operation energy coefficient: `ENERGY_PER_IO_OP_KWH` is an order-of-magnitude approximation bounded at ×/÷10 by `K_E_IO_PROXY`, or at ×/÷2 by `K_E_IO_PROXY_CALIBRATED` once calibrated, and [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) supports neither such a coefficient nor its error.

### A cost per SQL verb

The SQL verb weights are "a heuristic, not benchmark measurements", and no source measures a cost per SQL verb: [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010) measures none.

### Embodied carbon per request

The allocation of embodied carbon per request has no source, and [Boavizta](#boavizta) does not support it.

### What a fix saves

[UNEP/SETAC 2011](#unepsetac-2011) defines the attributional approach and does not support a figure for what a fix saves.

## Energy measurement and power models

*Used for:* the energy term E, its bounds and the network transport term.

### Hackenberg et al. 2015

- **Citation:** D. Hackenberg, R. Schöne, T. Ilsche, D. Molka, J. Schuchart, R. Geyer, "An Energy Efficiency Feature Survey of the Intel Haswell Processor", IEEE IPDPS Workshops (IPDPSW) 2015, pp. 896-904. doi:10.1109/IPDPSW.2015.70
- **Status:** peer-reviewed workshop
- **Read:** full text, author copy, checked 2026-12.
- **Establishes:** On one Haswell server (2x Xeon E5-2680 v3) measured against a calibrated AC power analyzer, RAPL package and DRAM power tracks AC power almost perfectly (quadratic fit, R > 0.9998, residuals below 3 W). The remainder includes fans, power supply losses and board regulators, so "the absolute calibration of RAPL cannot be confirmed".
- **Used in Perf Sentinel for:** `K_E_RAPL` in `score/uncertainty.rs`, [ENERGY.md, sources](ENERGY.md#sources), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** an absolute RAPL calibration, AMD parts, an accuracy per service or per request.

### Schöne et al. 2021

- **Citation:** R. Schöne, T. Ilsche, M. Bielert, M. Velten, M. Schmidl, D. Hackenberg, "Energy Efficiency Aspects of the AMD Zen 2 Architecture", IEEE Cluster 2021, pp. 562-571. doi:10.1109/Cluster48925.2021.00087 (preprint arXiv:2108.00808v2).
- **Status:** peer-reviewed conference
- **Read:** full text of arXiv v2, checked 2026-12. The IEEE version was not read (sign-in required).
- **Establishes:** On a Zen 2 EPYC 7502 server against an external power analyzer, AMD RAPL values are modeled rather than measured, there is no DRAM domain, memory-access energy is not fully captured, and the readings "should be considered inaccurate".
- **Used in Perf Sentinel for:** the AMD caveat on `K_E_RAPL` in `score/uncertainty.rs`, [ENERGY.md, sources](ENERGY.md#sources), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding).
- **Does not support:** an error percentage (the paper publishes none), Zen 3 or Zen 4.

### Raffin et al. 2025

- **Citation:** G. Raffin, D. Trystram, O. Richard, "Alumet: A Modular Framework to Standardize the Measurement of Energy Consumption", PECS 2025 workshop, in Euro-Par 2025: Parallel Processing Workshops, Lecture Notes in Computer Science, pp. 161-172, published 2026. doi:10.1007/978-3-032-19144-1_13
- **Status:** peer-reviewed workshop
- **Read:** abstract only, through the PECS 2025 and Euro-Par 2025 programs and the Crossref record, checked 2026-12.
- **Parts read:** the abstract.
- **Not read:** the body of the paper.
- **Establishes:** Alumet is a modular framework meant as an extensible standard for energy measurement across hardware and software stacks.
- **Used in Perf Sentinel for:** naming the framework behind the recommended backend, [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder).
- **Does not support:** any accuracy claim for Alumet.

### Guan et al. 2023

- **Citation:** X. Guan, N. Bashir, D. Irwin, P. Shenoy, "WattScope: Non-intrusive Application-level Power Disaggregation in Datacenters", IFIP Performance 2023, published in Performance Evaluation 162, art. 102369, 2023. doi:10.1016/j.peva.2023.102369 (preprint arXiv:2309.12612).
- **Status:** peer-reviewed journal
- **Read:** some sections, arXiv v1, checked 2026-12.
- **Parts read:** section 2 and figure 1.
- **Not read:** the rest of the article.
- **Establishes:** On one traditional server with a 175 W maximum, measured against an external power meter, RAPL captures only 30 to 40 % of the server's total power, with errors of 75 to 110 W depending on utilization.
- **Used in Perf Sentinel for:** [LIMITATIONS.md, what software-only attribution covers](LIMITATIONS.md#what-software-only-attribution-covers), [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder).
- **Does not support:** a general share of wall power captured by RAPL.

### Moawad et al. 2026

- **Citation:** Y. Moawad, K. West, V. Bountris, P. Thamm, Y. Elkhatib, L. Thamsen, "How Accurately Can the Energy Use of Spark Applications Be Estimated Based on Resource Utilisation?", 2026. arXiv:2608.09359
- **Status:** preprint, not peer-reviewed
- **Read:** full text of arXiv v1, checked 2026-12.
- **Establishes:** Against RAPL package and DRAM energy for Spark on Kubernetes, linear utilisation models underestimate package energy by 16 to 30 % with standard deviations of 10 to 16 points. The Cloud Carbon Footprint memory coefficient errs by about -1.5 % on AWS bare metal and +55 % on an on-premises cluster.
- **Used in Perf Sentinel for:** `K_E_IO_PROXY`, `K_E_CLOUD_SPECPOWER` and `HOST_MODELED` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds).
- **Does not support:** an error against wall power (the reference is RAPL), a coefficient per I/O operation.

### Perdigão Batista et al. 2026

- **Citation:** C. Perdigão Batista, D. Conan, S. Chabridon, "Spanergy: Energy-Aware Distributed Tracing for Microservices", IEEE CCGrid 2026, pp. 276-286. doi:10.1109/CCGrid68966.2026.00036 (preprint arXiv:2607.24902).
- **Status:** peer-reviewed conference
- **Read:** some sections, abstract, method, validation and results of arXiv v1, checked 2026-12. The CCGrid version was not read.
- **Parts read:** abstract, method, validation and results of arXiv v1.
- **Not read:** the other sections and the CCGrid version.
- **Establishes:** Spanergy attributes per-microservice measured power to trace spans. Its validation checks energy conservation, not an independent per-request meter, and the signals of its correlation matrix correlate with the wall meter at r = 0.32 to 0.61 (section V-F). Enabling OpenTelemetry tracing raised experiment energy by 59.1 %.
- **Used in Perf Sentinel for:** `K_E_IO_PROXY` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds).
- **Does not support:** a per-operation energy coefficient or its error.

### Mytton et al. 2024

- **Citation:** D. Mytton, D. Lundén, J. Malmodin, "Network energy use not directly proportional to data volume: The power model approach for more reliable network energy consumption calculations", Journal of Industrial Ecology 28(4), pp. 966-980, 2024. doi:10.1111/jiec.13512
- **Status:** peer-reviewed journal
- **Read:** abstract only, checked 2026-12. The full text could not be fetched (publisher HTTP 403).
- **Parts read:** the abstract.
- **Not read:** the full text.
- **Establishes:** Network energy is not directly proportional to data volume, so simple energy intensity calculations in kWh per gigabyte "are insufficient", and the authors propose a power model approach instead.
- **Used in Perf Sentinel for:** the directional status of the transport term, [LIMITATIONS.md, network transport energy](LIMITATIONS.md#network-transport-energy), [design 05, network transport energy](design/05-GREENOPS-AND-CARBON.md#network-transport-energy).
- **Does not support:** any kWh/GB value for the transport term.

## Grid carbon intensity, PUE and grid data

*Used for:* the grid intensity I, the PUE and their bounds.

### Ember 2025

- **Citation:** Ember, yearly electricity data, long format, CC BY 4.0. https://ember-energy.org/data/
- **Status:** dataset
- **Read:** via `scripts/refresh-carbon-data.py`, checked 2026-12.
- **Parts read:** the `emissions_intensity_gco2_kwh_total_generation_per_country_and_year` column.
- **Not read:** the other columns.
- **Establishes:** Generation-based CO2 intensity of electricity per country, latest year per country.
- **Used in Perf Sentinel for:** the nationally gridded rows of the annual table (`score/carbon_data.rs`, `CARBON_TABLE_VINTAGE` = `ember-2025`) and the levels of the hourly profiles, [METHODOLOGY.md, operational CO2](METHODOLOGY.md#operational-co2), [design 05, carbon intensity data](design/05-GREENOPS-AND-CARBON.md#carbon-intensity-data).
- **Does not support:** subnational grids, a consumption-based intensity.

### Uptime Institute 2025

- **Citation:** D. Donnellan, A. Lawrence, D. Bizo, O. Rogers, P. Judge, J. Davis, M. Smolaks, R. Weinschenk, *Uptime Institute Global Data Center Survey 2025*, UII Keynote Report 180, July 2025.
- **Status:** industry report
- **Read:** some sections, PUE section (p. 7 and 8, figure 2), checked 2026-12.
- **Parts read:** the PUE section.
- **Not read:** the rest of the report.
- **Establishes:** Respondents' annual PUE had a weighted average of 1.54 in 2025 (n = 681), after 1.58 in 2023 and 1.56 in 2024, the sixth year the figure barely moved.
- **Used in Perf Sentinel for:** `GENERIC_PUE` = 1.5 in `score/carbon.rs`, [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

### AWS 2024

- **Citation:** Amazon, "AWS Cloud" sustainability page. https://sustainability.aboutamazon.com/products-services/aws-cloud
- **Status:** industry report
- **Read:** page checked 2026-12.
- **Parts read:** the page.
- **Not read:** the pages it links to.
- **Establishes:** A global average PUE of 1.15 for 2024 and 1.14 for 2025.
- **Used in Perf Sentinel for:** the AWS PUE of 1.15 in `Provider::pue` (`score/carbon.rs`), [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

## Life cycle, embodied carbon and accounting frameworks

*Used for:* the embodied term M, the SCI frame of the carbon formula, the uncertainty model and the avoidable share.

### Boavizta

- **Citation:** Boavizta, BoaviztAPI documentation (pages "Error margin" and "Consumption profiles") and issue Boavizta/boaviztapi#214. https://doc.api.boavizta.org/, https://github.com/Boavizta/boaviztapi/issues/214
- **Status:** tool documentation
- **Read:** full text of the two documentation pages and of issue #214, checked 2026-12.
- **Establishes:** BoaviztAPI's `min` and `max` cover configuration uncertainty only, evaluated as extreme scenarios: "We do not take into account the error margin from the impact factors in the API", and error margins are "not yet implemented" for consumption profiles. An embodied GWP response quoted in #214 spans x0.40 to x3.16 around its central value.
- **Used in Perf Sentinel for:** `K_EMBODIED` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), the embodied term, [design 05, embodied carbon](design/05-GREENOPS-AND-CARBON.md#embodied-carbon-m-term).
- **Does not support:** the allocation of embodied carbon per request (no source exists, as the code says), a statistical confidence interval.

### UNEP/SETAC 2011

- **Citation:** UNEP/SETAC Life Cycle Initiative, *Global Guidance Principles for Life Cycle Assessment Databases: A Basis for Greener Processes and Products* ("Shonan Guidance Principles"), eds. G. Sonnemann and B. Vigon, UNEP, Paris, 2011.
- **Status:** institutional guidance
- **Read:** full text, definitions verified word for word, checked 2026-12.
- **Establishes:** The glossary definitions of the attributional approach (p. 132) and the consequential approach (p. 133).
- **Used in Perf Sentinel for:** [METHODOLOGY.md, avoidable energy is an attributional share](METHODOLOGY.md#avoidable-energy-is-an-attributional-share), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [LIMITATIONS.md](LIMITATIONS.md#avoidable-is-an-attributional-share-not-a-saving).
- **Does not support:** a figure for what a fix saves.

### GHG Protocol 2011

- **Citation:** GHG Protocol, *Quantitative Inventory Uncertainty*, guidance to the Product Standard and the Corporate Value Chain (Scope 3) Standard, undated PDF (file created October 2011). https://ghgprotocol.org/sites/default/files/Quantitative%20Uncertainty%20Guidance.pdf
- **Status:** standard or specification
- **Read:** full text except the propagation equation, which is an image, checked 2026-12.
- **Establishes:** For activity data and emission factors, the log-normal distribution "is often determined to be a reasonable fit". The approximate 95 % geometric interval runs from mean / GSD² to mean x GSD². Pedigree factors combine by summing squared logarithms and "are ultimately based on expert judgment".
- **Used in Perf Sentinel for:** the `ghg_lognormal_bounds_v1` model in `score/uncertainty.rs`, [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [LIMITATIONS.md, uncertainty](LIMITATIONS.md#uncertainty-bounds-derived-term-by-term), [REPORTING.md](REPORTING.md).
- **Does not support:** any factor value, the sum of bounds between terms (Perf Sentinel's own conservative rule).

## Database and software energy

*Used for:* the premise and the caveats of the per-operation coefficients, and ranking by relative figures.

### Tsirogiannis et al. 2010

- **Citation:** D. Tsirogiannis, S. Harizopoulos, M. A. Shah, "Analyzing the energy efficiency of a database server", ACM SIGMOD 2010, pp. 231-242. doi:10.1145/1807167.1807194
- **Status:** peer-reviewed conference
- **Read:** abstract only, through an abstract index, checked 2026-12. The full text could not be read (ACM HTTP 403, an empty third-party copy).
- **Parts read:** the abstract.
- **Not read:** the body of the paper.
- **Establishes:** Common database operations can exercise the full dynamic power range of a server, and the CPU power of different operators at the same CPU utilization "can differ by as much as 60%".
- **Used in Perf Sentinel for:** the premise that operation classes differ in cost and the caveat on count-based ratios, [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [LIMITATIONS.md, per-operation energy coefficients](LIMITATIONS.md#per-operation-energy-coefficients), [design 05, per-operation energy coefficients](design/05-GREENOPS-AND-CARBON.md#per-operation-energy-coefficients).
- **Does not support:** the SQL verb weights (the paper measures no SQL verb), a per-query energy figure.

### Ruch 2025

- **Citation:** J. Ruch, *Towards Greener Software: Measuring Performance and Energy Efficiency of Enterprise Applications*, MSE project thesis, OST Eastern Switzerland University of Applied Sciences, 2025, advisor O. Zimmermann.
- **Status:** thesis
- **Read:** abstract only, through the OST project thesis summary, checked 2026-12.
- **Parts read:** the thesis summary.
- **Not read:** the thesis itself.
- **Establishes:** Performance and energy consumption of the two Java and Spring Boot applications measured depend strongly on hardware, operating system and implementation details, while "the relative distribution of energy consumption is comparable across different test environments and enterprise applications".
- **Used in Perf Sentinel for:** ranking by relative figures rather than absolute wattage, [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding).
- **Does not support:** generalization beyond the applications measured.

## Statistics: correlation, rates and proportions

*Used for:* the Hub statistics.

No entry yet.

<a id="judgement-factors"></a>

## Figures

Every figure of the engine, with its value and the entries it rests on. A `judgement` row is Perf Sentinel's own choice: a source may inform a judgement, it does not set its value. A `sourced` row takes its value from the entries it rests on.

- **Shown** is the value as the docs write it. **Machine** is the exact value in the code's own unit, one per constant in the order of **Ident**, a factor written `(low, high)`, and `—` when the row has no single value.
- **Term** places the figure in the estimate (`E`, `I`, `PUE`, `M`, `network`) or outside it (`detection`, `model`).
- **Rests on** lists the entries that ground the figure. **Not supported by** lists the entries whose "Does not support" line applies to it. A figure can rest on no entry and still have entries that do not support it.
- **CI** reads `checked` when `scripts/check_sources_registry.py` reads each constant in its Rust file and compares it with **Machine**. It reads `not checked by CI` for a form the script cannot read: a `match` arm, a struct default, a string, a table row, a file of the Hub or the formula.

| Shown | Machine | Ident | File | Term | Kind | Why | Rests on | Not supported by | CI |
|---|---|---|---|---|---|---|---|---|---|
| ×/÷10 | 10 | `K_E_IO_PROXY` | `score/uncertainty.rs` | E | judgement | No study validates a per-operation energy coefficient. Informed by [Moawad et al. 2026](#moawad-et-al-2026) and [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026). | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | checked |
| ×/÷2 | 2 | `K_E_IO_PROXY_CALIBRATED` | `score/uncertainty.rs` | E | judgement | The calibration measurement plus its extrapolation to current traffic, no source. | — | — | checked |
| ×/÷1.5 | 1.5 | `K_E_RAPL` | `score/uncertainty.rs` | E | judgement | No study gives this factor. Informed by [Hackenberg et al. 2015](#hackenberg-et-al-2015), Jay et al. 2023, McCullough et al. 2011, AMD caveat from [Schöne et al. 2021](#schöne-et-al-2021). | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Schöne et al. 2021](#schöne-et-al-2021) | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Schöne et al. 2021](#schöne-et-al-2021), [Raffin et al. 2025](#raffin-et-al-2025), [Guan et al. 2023](#guan-et-al-2023) | checked |
| ×/÷2 | 2; (2, 2) | `K_E_CLOUD_SPECPOWER`, `HOST_MODELED` | `score/uncertainty.rs` | E | judgement | No accuracy figure exists for cloud SPECpower. Informed by [Moawad et al. 2026](#moawad-et-al-2026) and McCullough et al. 2011. | [Moawad et al. 2026](#moawad-et-al-2026) | — | checked |
| 1.5 | 1.5 | `GENERIC_PUE` | `score/carbon.rs` | PUE | sourced | The weighted average PUE of the Uptime Institute survey, 1.54 in 2025, rounded to one decimal. | [Uptime Institute 2025](#uptime-institute-2025) | — | checked |
| AWS 1.15, GCP 1.09, Azure 1.17, OVHcloud 1.24, Scaleway 1.375, `Outscale` and `Generic` take `GENERIC_PUE` | 1.15; 1.09; 1.17; 1.24; 1.375 | `Provider::pue` | `score/carbon.rs` | PUE | sourced | The average PUE each provider publishes for its own fleet: AWS for 2024, Google over twelve months, Microsoft and OVHcloud for FY25, Scaleway for 2024. | [AWS 2024](#aws-2024) | — | not checked by CI |
| `ember-2025` | ember-2025 | `CARBON_TABLE_VINTAGE` | `score/carbon_data.rs` | I | sourced | The nationally gridded rows of the annual table carry Ember's generation-based intensity, latest year per country. | [Ember 2025](#ember-2025) | [Ember 2025](#ember-2025) | not checked by CI |
| ×/÷3 | 3 | `K_EMBODIED` | `score/uncertainty.rs` | M | judgement | Informed by the [Boavizta](#boavizta) configuration envelope. No source exists for the allocation per request. | [Boavizta](#boavizta) | [Boavizta](#boavizta) | checked |
| low ÷1, high ×2 | (1, 2) | `HOST_MEASURED` | `score/uncertainty.rs` | E | judgement | No source. | — | [Raffin et al. 2025](#raffin-et-al-2025), [Guan et al. 2023](#guan-et-al-2023) | checked |
| 1e-7 kWh per operation | 1e-7 kWh | `ENERGY_PER_IO_OP_KWH` | `score/carbon.rs` | E | judgement | An order-of-magnitude approximation, not a measured value. Its bound is `K_E_IO_PROXY`. | — | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | checked |
| SELECT 0.5, INSERT 1.5, UPDATE 1.5, DELETE 1.2, other 1.0 | 0.5; 1.5; 1.5; 1.2; 1.0 | `SQL_SELECT_COEFF`, `SQL_INSERT_COEFF`, `SQL_UPDATE_COEFF`, `SQL_DELETE_COEFF`, `SQL_OTHER_COEFF` | `score/carbon.rs` | E | judgement | "A heuristic, not benchmark measurements". No source measures a cost per SQL verb. | — | [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010) | checked |
| 24 hourly values each, in gCO2/kWh: `ca-central-1` 12 to 14, `ap-northeast-1` 430 to 485, `ap-southeast-1` 472.7 to 511.7, `ap-south-1` 629.8 to 702.7, `sa-east-1` 83.6 to 105.3 | — | `FLAT_YEAR_PROFILES` | `score/carbon_profiles.rs` | I | judgement | Hourly shapes estimated by hand, no traceable publication or derivation. The `ca-central-1` and `sa-east-1` levels come from `MANUAL_CARBON_ROWS` in `score/carbon.rs`. | — | — | not checked by CI |
| ratios 3 and 1.5, saturation 0.9, 2 earlier incidents, share 0.5, factor 2 | — | `HighIntensityRatio`, `MediumIntensityRatio`, `SaturationBoost`, `RecurrenceMinEarlier`, `RecurrenceHighShare`, `RecurrenceHighFactor` | Hub, [`Links/IncidentLinkRules.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Links/IncidentLinkRules.cs) | detection | judgement | Incident link rules of the Hub, no source. | — | — | not checked by CI |
| 95 % interval, value ÷ k to value × k, k = GSD² | ghg_lognormal_bounds_v1 | `UNCERTAINTY_MODEL` | `score/uncertainty.rs` | model | sourced | The log-normal convention of the GHG Protocol uncertainty guidance, whose approximate 95 % geometric interval runs from the mean ÷ GSD² to the mean × GSD². | [GHG Protocol 2011](#ghg-protocol-2011) | [GHG Protocol 2011](#ghg-protocol-2011) | not checked by CI |

## Corrections

Errors in Perf Sentinel's citations or figures, found and corrected.

| Date or version | What was published | What is corrected | Commit or version |
|---|---|---|---|
| 0.8.7 (2026-06-10) | A database-energy citation to a VLDB 2010 paper that does not exist | Replaced by the real paper, Xu et al. 2010, ICDE 2010 | `5aeb5124` |
| v0.50.1 (2026-11-26) | SQL verb weights presented as derived from database-server benchmarks | "A heuristic, not benchmark measurements", and Tsirogiannis et al. 2010 no longer said to ground the verb weights | `0e6d0a15` |
| 0.51.0 (2026-12-06) | A fixed x2 bracket around every carbon figure | Bounds derived term by term | `5054561b` |
