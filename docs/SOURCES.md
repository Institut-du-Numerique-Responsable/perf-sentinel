# Scientific sources

This registry lists every source behind a figure, a factor or a claim of Perf Sentinel, with its standing, how it was read, what it establishes and what Perf Sentinel uses it for.
The status says what kind of review the source went through, not whether it is right. The "Read" line says how much of the text was seen, and the "Parts read" line which parts: an entry read through its abstract states only what the abstract says.
Every entry was checked in December 2026 unless its "Read" line says otherwise.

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

Each "Read" line opens with one read level from this closed list, never stronger than what was read, then says which version or access was used and when it was checked, written `checked <YYYY-MM>`.

| Read level | Covers |
|---|---|
| full text | the whole text of the version or page named after the level, with any part left out stated in "Not read" |
| some sections | the sections, chapters, pages or figures listed in "Parts read", not the whole text |
| abstract only | the abstract alone, from the record or index named after the level |
| `via <source>` | the source read through the named script, client or secondary source, not itself |
| page checked | a portal, platform or page reached and checked, its content not re-derived, written `page checked <YYYY-MM>` |

A full text level can come from an earlier reading of the same text: the last check then reopened the passages cited, not the whole.

Two fields follow "Read". "Parts read" says what was read and "Not read" what was not. Both are required at every read level except full text, where "Parts read" is not allowed and "Not read" is optional unless a part of the text was left out, in which case it says so. "Parts read" is short, stands on its own and holds no link: links stay in "Read".

In "Establishes", each claim is followed by its passage, the place in the source that carries it, in parentheses. A sentence with two claims from two places has two passages. Page numbers are those of the version named in "Read". A passage takes one of these forms:

| Source of the claim | Form, with an example |
|---|---|
| article or report | (section 5.1, p. 9:8), (table 3), (figure 2), (abstract), (Theorem 1.2) |
| reference framework, by its criterion or practice sheet | (criterion 6.1), (practice sheet 6.1) |
| web page without page numbers, by its exact heading | (under "Fleet-wide PUE") |
| dataset | (column `PUE`), (field `carbonIntensity`), (row "Total generation") |
| result computed by us | (computed by `scripts/x.py` from columns `X` and `Y`) |
| secondary source, named, with its passage | (Khan et al. 2018, section 8) |
| claim of absence, or about the whole document, at the full text level only | (whole text) |
| the same claim at any other level | (all parts read) |
| aggregate computed from a table we publish | (computed from [design 05](design/05-GREENOPS-AND-CARBON.md#request-rate-behind-the-default)) |
| source out of reach, or passage not found | (passage not located, checked 2026-12) |
| doubt that may affect a figure | (under review, 2026-12) |

The check also takes page, chapter, appendix, annex, part, equation and definition with their number, as in (chapter 3), and the short forms pp., fig. and eq.

Apart from that aggregate row, our own documentation and code comments are no passage: they do not show what the source says.

An entry follows this template. The heading is the author-year key, identical in the English and the French registry, so that the anchors are the same in both languages.

    ### Khan et al. 2018

    - **Citation:** <authors>, "<title>", <venue> <volume(issue)>, <year>. doi:<DOI> (preprint arXiv:<id> where relevant).
    - **Status:** <status from the list above>
    - **Read:** <read level from the list above>, <version or access used>, checked <YYYY-MM>.
    - **Parts read:** <what was read; this field is not allowed at the full text level>
    - **Not read:** <what was not read; at the full text level, only needed when a part was left out>
    - **Establishes:** <one or two sentences true to the source, each claim followed by its passage, as in (section 5.1, p. 9:8)>
    - **Used in Perf Sentinel for:** <link to the doc section or the constant>
    - **Does not support:** <only when a misuse is tempting>

## How to add a source

1. Add the entry under its domain with the template above and a status from the list.
2. Open the "Read" line with a read level from the list, then say which version or access was used and when. A dataset read through a refresh script or an API reads "via <script or API>, checked <YYYY-MM>".
3. Unless the level is full text, fill "Parts read" and "Not read". "Parts read" names what was really seen: sections or pages, the abstract, the columns or fields the code reads, the passages of the secondary source, or the heading checked on a page.
4. Write nothing in the "Establishes" line that the reader did not see in the source.
5. Follow each claim of "Establishes" with its passage, in one of the forms above. CI checks that each sentence carries a well-formed passage. It never checks that the passage is right, nor that a sentence with two claims has two.
6. Add the same entry, with the same heading and the same identifiers, to the [French registry](FR/SOURCES-FR.md).
7. Give a new engine figure its row in both tables.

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
- an entry read at any level but full text lacks "Parts read" or "Not read", or a full text entry carries "Parts read"
- a "Parts read" line holds a link, a URL, a DOI or an arXiv id
- a sentence of "Establishes" has no passage, or an entry not read in full text cites its whole text
- an entry differs from its French twin in its number of passages or in having a "Not read" line

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/sources-map_dark.svg">
  <img alt="Sources map: the six stages of the chain, from ingestion to the statistics of the correlator and the Hub, each tied to the registry domain behind it and to the status most of its entries carry. Energy E and the statistics rest on peer-reviewed work, detection quality on peer-reviewed reports of developer triage and static-analysis use, intensity I and PUE on datasets, embodied M on standards and guidance. Ingestion has no domain, and the judgement factors feed every stage but ingestion." src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/sources-map.svg">
</picture>

## What Perf Sentinel does not claim to know

No entry of this registry grounds the items below, as the linked entry or the row of the [Figures](#figures) table says.

> [!NOTE]
> One factor outweighs all the others. When a service's energy is not measured, Perf Sentinel prices each I/O operation at `ENERGY_PER_IO_OP_KWH`, 10⁻⁷ kWh (0.36 J, a 100 W server at full load for 3.6 ms), a judgement meant as an order of magnitude: its factor is ×/÷10, against ×/÷1.05 to ×/÷1.5 for the PUE and the grid intensity, so the operational term of an uncalibrated window is bounded at about ×/÷10.5 ([METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds)). The entries of this registry narrow the other factors, and none narrows this one.

### A measured energy cost per I/O operation

No study validates a per-operation energy coefficient: `ENERGY_PER_IO_OP_KWH` is an order-of-magnitude approximation bounded at ×/÷10 by `K_E_IO_PROXY`, or at ×/÷2 by `K_E_IO_PROXY_CALIBRATED` once calibrated, and [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) supports neither such a coefficient nor its error.

### The accuracy of splitting a host reading

Scaphandre, Kepler and Alumet split a host's RAPL reading among processes, containers or cgroups, and Perf Sentinel splits one reading among the services that share it by the operations each emitted. No meter checks such a split: [Fieni et al. 2020](#fieni-et-al-2020) measures its per-container model against the host's RAPL total only, and [Kansal et al. 2010](#kansal-et-al-2010) notes that no physical meter can measure a virtual machine, its per-VM error being the server's error divided among the VMs.

### A cost per SQL verb

The SQL verb weights are "a heuristic, not benchmark measurements", and no source measures a cost per SQL verb: [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010) measures none.

### Embodied carbon per request

The allocation of embodied carbon per request has no source, and [Boavizta](#boavizta) does not support it. The default assumes about 8 requests per second per server. [Published request rates 2010-2026](#published-request-rates-2010-2026) informs the width of its bound, not the rate itself.

### The accuracy of SPECpower curves on a cloud host

No accuracy figure exists for cloud SPECpower, so its ×/÷2 bound is a judgement: [SPECpower_ssj2008 results](#specpower_ssj2008-results) gives no accuracy for the curve on a given cloud host. One comparison goes past that bound: on the c5 of [Davy 2021](#davy-2021), CPU and memory alone drew ×2.8 the table's figure at rest.

### What a fix saves

[UNEP/SETAC 2011](#unepsetac-2011) defines the attributional approach and does not support a figure for what a fix saves.

### Network energy inside a data center

Calls between services of one region, a service and its database included, carry no transport term: Perf Sentinel neither estimates the energy of the switches they cross nor applies a kWh/GB value to them. [Mytton et al. 2024](#mytton-et-al-2024) supports no kWh/GB value, and [Sustainable Web Design v4](#sustainable-web-design-v4) covers whole networks, access networks included.

### Compliance with the RGESN

The detector-to-criteria crosswalk is interpretive, and [Arcep, Arcom, ADEME 2024](#arcep-arcom-ademe-2024) does not support a compliance claim.

## Energy measurement and power models

*Used for:* the energy term E, its bounds and the network transport term.

### Hackenberg et al. 2015

- **Citation:** D. Hackenberg, R. Schöne, T. Ilsche, D. Molka, J. Schuchart, R. Geyer, "An Energy Efficiency Feature Survey of the Intel Haswell Processor", IEEE IPDPS Workshops (IPDPSW) 2015, pp. 896-904. doi:10.1109/IPDPSW.2015.70
- **Status:** peer-reviewed workshop
- **Read:** full text, author copy, checked 2026-12.
- **Establishes:** On one Haswell server (2x Xeon E5-2680 v3) measured against a calibrated AC power analyzer (section III), RAPL package and DRAM power tracks AC power almost perfectly (quadratic fit, R² > 0.9998, residuals below 3 W, section IV and its footnote 2). With the fans at full speed, the fit has an offset of 225.7 W (section IV, footnote 2, and figure 2), so AC power is about 2.0 times RAPL at full load and 8.0 times at rest (figure 2b). The AC reading also includes fans, power supply losses and board regulators, so "the absolute calibration of RAPL cannot be confirmed" (section IV).
- **Used in Perf Sentinel for:** `K_E_RAPL` in `score/uncertainty.rs`, [ENERGY.md, sources](ENERGY.md#sources), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** an absolute RAPL calibration, AMD parts, an accuracy per service or per request.

### Khan et al. 2018

- **Citation:** K. N. Khan, M. Hirki, T. Niemi, J. K. Nurminen, Z. Ou, "RAPL in Action: Experiences in Using RAPL for Power Measurements", ACM TOMPECS 3(2), art. 9, 26 p., 2018. doi:10.1145/3177754
- **Status:** peer-reviewed journal
- **Read:** full text, ACM publisher PDF with page numbers, checked 2026-12.
- **Establishes:** A correlation of 0.99 between RAPL package power and wall power on one Haswell workstation (section 4, p. 9:7) running Stream at several frequencies (section 5.1, p. 9:8). On that workstation, wall power is about 1.9 to 3.6 times the package power under Stream (figure 2, p. 9:9), and about 5 times near rest, at both ends of a run (figure 4, p. 9:13). Regressions on RAPL predict the IPMI power of about 1,000 cluster nodes (section 5.1, p. 9:8) with a mean absolute percentage error of 1.7 to 1.8 % on Haswell and 4.0 to 4.3 % on Sandy Bridge (table 3, p. 9:11), against 5 to 15 % for models on OS counters (section 5.1, p. 9:10). The authors write that RAPL can give "accurate enough results for the power consumption of a CPU or attached DRAMs" (section 8, p. 9:22).
- **Used in Perf Sentinel for:** `K_E_REDFISH_BMC` in `score/uncertainty.rs` (IPMI readings are imprecise machine by machine), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** RAPL equal to wall power (the fit needs an offset of about 54 W and a lag of 10 to 24 s), AMD parts, the value of the Redfish factor itself.

### Jay et al. 2023

- **Citation:** M. Jay, V. Ostapenco, L. Lefèvre, D. Trystram, A.-C. Orgerie, B. Fichel, "An experimental comparison of software-based power meters: focus on CPU and GPU", IEEE/ACM CCGrid 2023, pp. 106-118. doi:10.1109/CCGrid57682.2023.00020
- **Status:** peer-reviewed conference
- **Read:** full text, author copy, checked 2026-12.
- **Establishes:** On one DGX-1 node against a wattmeter (section IV.A.1), software power meters correlate at a Pearson coefficient of about 0.95 (0.947 for Scaphandre, version 0.4.1 as given in section III.A.3), with a regression slope of 1.17 on the CPU benchmarks and 1.18 on the GPU ones, so the gap to wall power is not a constant offset and must be studied for each node architecture, or even for each node (section V.A.2). On the CPU benchmarks, its eight GPUs (section IV.A.1) are idle and outside the RAPL reading (section V.A.1), and wall power is about 5.2 to 6.1 times RAPL under load and 7.0 times at rest (figure 1a).
- **Used in Perf Sentinel for:** `K_E_RAPL` in `score/uncertainty.rs`, [ENERGY.md, sources](ENERGY.md#sources), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** an error figure across architectures, any claim about Alumet.

### Schöne et al. 2021

- **Citation:** R. Schöne, T. Ilsche, M. Bielert, M. Velten, M. Schmidl, D. Hackenberg, "Energy Efficiency Aspects of the AMD Zen 2 Architecture", IEEE Cluster 2021, pp. 562-571. doi:10.1109/Cluster48925.2021.00087 (preprint arXiv:2108.00808v2).
- **Status:** peer-reviewed conference
- **Read:** full text of arXiv v2, checked 2026-12.
- **Not read:** the IEEE version (sign-in required).
- **Establishes:** On a Zen 2 EPYC 7502 server against an external power analyzer (section IV), AMD RAPL values are modeled rather than measured, there is no DRAM domain, memory-access energy is not fully captured (section VII.A), and the readings "should be considered inaccurate" (section VIII).
- **Used in Perf Sentinel for:** the AMD caveat on `K_E_RAPL` in `score/uncertainty.rs`, [ENERGY.md, sources](ENERGY.md#sources), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding).
- **Does not support:** an error percentage (the paper publishes none), Zen 3 or Zen 4.

### Raffin, Trystram 2025

- **Citation:** G. Raffin, D. Trystram, "Dissecting the Software-Based Measurement of CPU Energy Consumption: A Comparative Analysis", IEEE TPDS 36(1), pp. 96-107, 2025. doi:10.1109/TPDS.2024.3492336 (preprint arXiv:2401.15985).
- **Status:** peer-reviewed journal
- **Read:** full text of arXiv v2, checked 2026-12.
- **Establishes:** The pitfalls of software RAPL readers: counter overflows (section III.B, p. 3), sleep loops that miss their target rate (section III.C, p. 3), a domain mismatch between powercap and perf-events on AMD fixed in Linux 6.6 (section III.D, p. 4). AMD Zen 1 to Zen 4 expose only the package and core domains (section III.A, p. 3). The authors choose not to assess RAPL against external measurements again (section II, p. 2), and use an external wattmeter on laptops, to find what the psys domain covers (section III.A, p. 3).
- **Used in Perf Sentinel for:** [ENERGY.md, sources](ENERGY.md#sources), [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding), [LIMITATIONS.md, Alumet precision bounds](LIMITATIONS.md#alumet-precision-bounds), [CONFIGURATION.md](CONFIGURATION.md), [design 05](design/05-GREENOPS-AND-CARBON.md).
- **Does not support:** ranking `alumet_rapl` above `scaphandre_rapl` (the paper does not evaluate Alumet), a new RAPL-to-wall comparison.

### Raffin et al. 2025

- **Citation:** G. Raffin, D. Trystram, O. Richard, "Alumet: A Modular Framework to Standardize the Measurement of Energy Consumption", PECS 2025 workshop, in Euro-Par 2025: Parallel Processing Workshops, Lecture Notes in Computer Science, pp. 161-172, published 2026. doi:10.1007/978-3-032-19144-1_13
- **Status:** peer-reviewed workshop
- **Read:** full text of the authors' copy on HAL ([hal-05246933](https://hal.science/hal-05246933v1), CC BY 4.0), pages numbered 1 to 12, opened in a browser, checked 2026-12.
- **Not read:** the Springer version, whose wording may differ.
- **Establishes:** Alumet is a modular measurement framework in which plugins provide every source, transform and output (section 3.4, p. 7). Its example attribution model splits the energy of a CPU package between processes in proportion to their CPU use, and the authors name as one pitfall that "it ignores the idle consumption" of the resource (section 4.1, pp. 7-8). The readings of its source plugins were "coherent with the official tools" `perf`, `nvidia-smi`, `amd-smi` and `tegrastats`, with no error figure (section 4.3, p. 10). The paper reports no check against an external wattmeter (whole text). On a Kubernetes cluster, the CPU version of the HPCG benchmark ran on average 0.32 % slower with Alumet at 1 Hz on the first two workers and 0.66 % slower on the third, on another site and with network errors and more Kepler services, against 1.46 % and 7.38 % with Kepler, chart 0.5.11, at 0.033 Hz (section 4.2, pp. 8-9). Neither tool slowed the GPU version (section 4.2, p. 9).
- **Used in Perf Sentinel for:** naming the framework behind the recommended backend, [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder).
- **Does not support:** any accuracy claim for Alumet against a wattmeter, a ranking of its accuracy against Kepler or Scaphandre, a comparison with Kepler 0.10 and later.

### Pijnacker et al. 2025

- **Citation:** B. Pijnacker, B. Setz, V. Andrikopoulos, "Container-level Energy Observability in Kubernetes Clusters", ICT4S 2025, pp. 69-79. doi:10.1109/ICT4S68164.2025.00016 (preprint arXiv:2504.10702).
- **Status:** peer-reviewed conference
- **Read:** full text of arXiv v1, checked 2026-12.
- **Not read:** the ICT4S version.
- **Establishes:** Kepler 0.7.2 took its platform power from the server's iDRAC, whose power supply readings are also the reference (section III.A). It was accurate at cluster level but not per container, and the authors write that the inaccuracies "appear to be fundamental to the power allocation model used by Kepler" (section VII). On the one server tested, under an artificial CPU load (section V.C), the energy of a whole test is within 1 % of the reference, but the power over time has a root mean square error of 66.4 W, which they put down mostly to differences in reporting latency (section III.C). They chose 0.7.2 because newer versions then reported incorrect values at random (section III.A), and they note that a custom Kepler power model, which they could not build, might have fared better (section V.C).
- **Used in Perf Sentinel for:** placing `kepler_ebpf` below the RAPL backends, [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder).
- **Does not support:** a per-container error figure, Kepler 0.10 and later (the versions Perf Sentinel reads).

### Manoledaki, Choochotkaew 2026

- **Citation:** N. Manoledaki, S. Choochotkaew, "Kepler, re-architected: Improved power accuracy and a community call to action!", CNCF blog, 30 June 2026. https://www.cncf.io/blog/2026/06/30/kepler-re-architected-improved-power-accuracy-and-a-community-call-to-action/
- **Status:** tool documentation
- **Read:** full text, checked 2026-12.
- **Establishes:** After the rewrite, Kepler attributes only active CPU usage per workload, idle attribution being future work (under "What's Next? A Call to Action"). The two experiments it reports were led by contributors to the project (under "Kepler, re-architected: Improved power accuracy and a community call to action!"). One, led by a contributor from CERN, compares old and new versions using IPMI as a load-shape reference (under "Experiment 1: Comparing pre- and post-rewrite versions"). The other, led by a contributor from Red Hat, checks that the power given to processes adds up to the node's active power (under "Experiment 2: Negligible attribution gap").
- **Used in Perf Sentinel for:** the current grounds for placing `kepler_ebpf` below the RAPL backends, [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder), [LIMITATIONS.md, Kepler precision bounds](LIMITATIONS.md#kepler-precision-bounds).
- **Does not support:** an independent validation of Kepler 0.10 and later, an absolute accuracy figure.

### Kepler project 2026

- **Citation:** Kepler project (CNCF sandbox), README and user configuration reference at release v0.12.0 (22 September 2026). https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/README.md, https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/user/configuration.md
- **Status:** tool documentation
- **Read:** full text of both pages, checked 2026-12.
- **Establishes:** Kepler 0.10 and later is a rewrite (README, under "Major Rewrite: Kepler (0.10.0 and above)") that supports the RAPL/powercap framework, with experimental support for hwmon, needs only read access to the host `/proc` and `/sys`, and attributes power "based on active CPU usage" (README, under "What's New in the Rewrite"). `cpu.preferredMeters` defaults to `rapl` then `hwmon`, Kepler exits when every backend fails (configuration reference, under "CPU Power Meter Selection"), and `--kube.enable` defaults to `false` (configuration reference, under "Command-line Flags").
- **Used in Perf Sentinel for:** [LIMITATIONS.md, Kepler precision bounds](LIMITATIONS.md#kepler-precision-bounds), the `[green.kepler]` section of [CONFIGURATION.md](CONFIGURATION.md).

### Guan et al. 2023

- **Citation:** X. Guan, N. Bashir, D. Irwin, P. Shenoy, "WattScope: Non-intrusive Application-level Power Disaggregation in Datacenters", IFIP Performance 2023, published in Performance Evaluation 162, art. 102369, 2023. doi:10.1016/j.peva.2023.102369 (preprint arXiv:2309.12612).
- **Status:** peer-reviewed journal
- **Read:** some sections, arXiv v1, checked 2026-12.
- **Parts read:** sections 2 and 3.1, with figure 1.
- **Not read:** the rest of the paper, and the version published in Performance Evaluation.
- **Establishes:** On one traditional server with a 175 W maximum, measured against an external power meter, RAPL captures only 30 to 40 % of the server's total power, with errors of 75 to 110 W depending on utilization (section 2, p. 3, and figure 1, p. 4).
- **Used in Perf Sentinel for:** [LIMITATIONS.md, what software-only attribution covers](LIMITATIONS.md#what-software-only-attribution-covers), [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), `K_E_RAPL` and `HOST_MEASURED` in `score/uncertainty.rs`.
- **Does not support:** a general share of wall power captured by RAPL.

### HM Green IT Lab jss2025

- **Citation:** Hochschule München Green IT Lab, replication package of "Evaluating attribution models and tools for software energy consumption at container, process, and transaction levels" (A. Brunnert), raw results of runs from September and October 2025. https://github.com/hm-green-it-lab/jss2025
- **Status:** dataset
- **Read:** via `scripts/analyze-rapl-vs-wall.py` on the 15 result archives (78 runs), checked 2026-12. The server is named in the authors' [SC4RC 2026 slides](https://indico.cern.ch/event/1526482/contributions/7027733/attachments/3268614/5838422/2026-05-06_SC4RC_How_accurate_are_current_tools_and_models_for_software_energy_estimation.pdf), not in the package.
- **Parts read:** the `rittal_*.csv` and `powercap_*.csv` logs and JMeter timestamps of each run, the package README, the authors' slides.
- **Not read:** the logs of the attribution tools and of the process metrics, and the paper the package comes with.
- **Establishes:** Wall power from a Rittal PDU on both power supplies (column `Power (Watts)` of `rittal_*.csv`) and RAPL package energy (column `Energy (micro joules)` of `powercap_*.csv`), logged together on one HPE ProLiant DL380 Gen10 with two Xeon Gold 6138 (SC4RC 2026 slides, p. 6), at rest and at four JMeter load levels (SC4RC 2026 slides, p. 7). Averaged per level, RAPL reads 53 % of the wall power at rest and 63 to 66 % under load (computed by `scripts/analyze-rapl-vs-wall.py` from these two columns). A change at the wall is 1.28 times the change RAPL reads (wall = 60.2 W + 1.279 × RAPL on the averages of the 78 runs, 95 % interval of the slope 1.270 to 1.287), so RAPL reads about 78 % of it (computed by `scripts/analyze-rapl-vs-wall.py` from the same two columns).
- **Used in Perf Sentinel for:** [LIMITATIONS.md, what software-only attribution covers](LIMITATIONS.md#what-software-only-attribution-covers), [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), `K_E_RAPL` and `HOST_MEASURED` in `score/uncertainty.rs`.
- **Does not support:** a RAPL-to-wall factor for another server, AMD or ARM, a DRAM domain (none was logged), a change at equal work (the load levels vary the request rate).

### Pasianotto et al. 2026

- **Citation:** I. Pasianotto, S. Cozzini, N. Tosato, "HPC infrastructure measures dataset", Zenodo, 2026, CC BY 4.0. doi:10.5281/zenodo.19468082. Described in "Collecting Infrastructure-Level Measures for Energy Analysis in Modern Computing Infrastructures", SC26-W, pp. 1588-1599, doi:10.1109/SCW72768.2026.00200 (preprint arXiv:2611.22160).
- **Status:** dataset
- **Read:** via `scripts/analyze-rapl-vs-bmc.py` on one day, 2026-03-03, of the `turbostat` and `ipmi_power` tables, checked 2026-12. The node hardware comes from Table VII of arXiv v1.
- **Parts read:** the power columns of `turbostat` and `ipmi_power` on 2026-03-03, the column descriptions, section IV and table VII of the paper.
- **Not read:** the other days and the other tables of the dataset, and the rest of the paper.
- **Establishes:** One second RAPL readings from `turbostat` and BMC node power over IPMI in the ORFEO production data center (section IV of the paper), the node power being the sum of the power supplies (column `psu_id` of `ipmi_power`), on Dell servers with Intel Xeon Gold 6126 and 6154 and AMD EPYC 7H12 and 9374F (table VII of the paper). Averaged per minute, on the 19 nodes whose RAPL power moved by 50 W or more over the day, a change in BMC power is 1.09 to 1.25 times the change in RAPL power on 16 nodes (R² 0.98 or more), 1.33 on one EPYC 9374F (R² 0.77) and 0.54 on one EPYC 7H12, and another EPYC 9374F shows no fit, with an R² of 0.05 (computed by `scripts/analyze-rapl-vs-bmc.py` from columns `package_power_watt` and `ram_power_watt` of `turbostat` and `value` of `ipmi_power`). RAPL reads 41 to 75 % of the BMC power on the EPYC 9374F nodes, 60 to 79 % on six EPYC 7H12 nodes and 51 to 64 % on the Xeon Gold nodes (5th to 95th percentile of the minutes of each node, computed by `scripts/analyze-rapl-vs-bmc.py` from the same columns). On the seventh EPYC 7H12, RAPL reads 112 to 144 % of the BMC power (computed by `scripts/analyze-rapl-vs-bmc.py` from the same columns).
- **Used in Perf Sentinel for:** [LIMITATIONS.md, what software-only attribution covers](LIMITATIONS.md#what-software-only-attribution-covers), [ENERGY.md, the fidelity ladder](ENERGY.md#the-fidelity-ladder), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), `K_E_RAPL` and `HOST_MEASURED` in `score/uncertainty.rs`.
- **Does not support:** a wall-meter reference (the BMC is the reference), a measured RAPL on AMD (it is modeled), ARM, the GPU nodes, more than one day.

### McCullough et al. 2011

- **Citation:** J. C. McCullough, Y. Agarwal, J. Chandrashekar, S. Kuppuswamy, A. C. Snoeren, R. K. Gupta, "Evaluating the Effectiveness of Model-Based Power Characterization", USENIX ATC 2011. https://www.usenix.org/legacy/event/atc11/tech/final_files/McCullough.pdf
- **Status:** peer-reviewed conference
- **Read:** some sections, final PDF on the USENIX site, checked 2026-12.
- **Parts read:** the abstract, sections 1, 5.2, 6, 7 and 8, and figures 3 to 9.
- **Not read:** sections 2 to 4, and section 5 except 5.2 (related work, power characterization, power modeling, platform and benchmarks).
- **Establishes:** Full-system power models trained and tested on two halves of the same benchmark data (section 5.2, p. 8) reach 1 to 3 % mean relative error on a single core and 2 to 6 % on multicore benchmarks (section 1, p. 2, figures 3 and 6). On multicore benchmarks, linear models of a subsystem such as the CPU err by 10 to 14 % on average and up to 150 % on some workloads (section 1, p. 2, figure 7, p. 11). Two identical Core i5-540M parts differ by about 11 % in CPU power (section 7.1, p. 12, figure 9), which "fundamentally bounds" model accuracy (section 1, p. 2).
- **Used in Perf Sentinel for:** `K_E_RAPL`, `K_E_CLOUD_SPECPOWER` and `HOST_MODELED` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** a factor for uncalibrated SPECpower curves on cloud hosts, a per-request figure.

### Moawad et al. 2026

- **Citation:** Y. Moawad, K. West, V. Bountris, P. Thamm, Y. Elkhatib, L. Thamsen, "How Accurately Can the Energy Use of Spark Applications Be Estimated Based on Resource Utilisation?", 2026. arXiv:2608.09359
- **Status:** preprint, not peer-reviewed
- **Read:** full text of arXiv v1, checked 2026-12.
- **Establishes:** Against RAPL package and DRAM energy for Spark on Kubernetes (section 3.5, p. 4), linear utilisation models calibrated with the Kubernetes services running underestimate package energy by 16 to 30 % (table 2, p. 6), with standard deviations across workloads of 11 to 16 points (section 5, p. 5, and table 2). Calibrated with these services stopped, they underestimate it by 21 to 40 % (table 5, p. 9). The Cloud Carbon Footprint memory coefficient errs by about -1.5 % on AWS bare metal and +55 % on an on-premises cluster, with standard deviations of 9 and 24 points (table 3, p. 7).
- **Used in Perf Sentinel for:** `K_E_IO_PROXY`, `K_E_CLOUD_SPECPOWER` and `HOST_MODELED` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds).
- **Does not support:** an error against wall power (the reference is RAPL), a coefficient per I/O operation.

### Perdigão Batista et al. 2026

- **Citation:** C. Perdigão Batista, D. Conan, S. Chabridon, "Spanergy: Energy-Aware Distributed Tracing for Microservices", IEEE CCGrid 2026, pp. 276-286. doi:10.1109/CCGrid68966.2026.00036 (preprint arXiv:2607.24902).
- **Status:** peer-reviewed conference
- **Read:** full text of arXiv v1, checked 2026-12.
- **Not read:** the CCGrid version.
- **Establishes:** Spanergy attributes per-microservice measured power to trace spans (section IV-B). Its validation checks energy conservation (section V-D), not an independent per-request meter (whole text), and on one representative run the signals of its correlation matrix correlate with the wall meter at r = 0.32 to 0.61 (section V-F, figure 7). Enabling OpenTelemetry tracing "increased total experiment energy by 59.1%" (abstract), a relative overhead of 0.591 (95% CI 0.567 to 0.616, section V-F). The figure holds for the OpenTelemetry Demo under a fixed Locust workload of 6,410 requests (section V-A), with every trace kept ("this study does not apply any sampling", section V-G) and energy taken as per-process CPU power from RAPL through Scaphandre (section V-C). Without tracing, the services of the demo draw 175 J of CPU energy in total per run (figure 8).
- **Used in Perf Sentinel for:** `K_E_IO_PROXY` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [LIMITATIONS.md, tracing overhead](LIMITATIONS.md#tracing-overhead), [LIMITATIONS.md, uncertainty](LIMITATIONS.md#uncertainty-bounds-derived-term-by-term).
- **Does not support:** a per-operation energy coefficient or its error, a tracing overhead under sampling or for a whole host.

### Fieni et al. 2020

- **Citation:** G. Fieni, R. Rouvoy, L. Seinturier, "SmartWatts: Self-Calibrating Software-Defined Power Meter for Containers", IEEE/ACM CCGrid 2020, pp. 479-488. doi:10.1109/CCGrid49817.2020.00-45 (preprint arXiv:2001.02505).
- **Status:** peer-reviewed conference
- **Read:** full text of arXiv v1, checked 2026-12.
- **Not read:** the CCGrid version.
- **Establishes:** The authors write that SmartWatts "can ensure accurate real-time power estimations" with "less than 3.5 % of error on average, at a frequency of 2 Hz", "at the granularity of processes, containers and virtual machines" (section I, p. 1). The 3.5 % is given nowhere else in the paper (whole text). The results, obtained on one server (section V-A, p. 6), state the error in watts, per socket and not per container: 3.3 W on average for the CPU package, and up to 124 W (table I, p. 8), reached while the sensor starts up (section V-B, p. 7). The reference is RAPL: "The first line (rapl) refers to the ground truth power measurements we sample for the PKG and the DRAM" (section V-B, p. 6). The confidence interval of each container is obtained "by scaling down the observed global error" (section III-F, p. 4).
- **Used in Perf Sentinel for:** [What Perf Sentinel does not claim to know, the accuracy of splitting a host reading](#the-accuracy-of-splitting-a-host-reading).
- **Does not support:** a per-container error measured against an independent meter, an error against wall power.

### Kansal et al. 2010

- **Citation:** A. Kansal, F. Zhao, J. Liu, N. Kothari, A. A. Bhattacharya, "Virtual Machine Power Metering and Provisioning", ACM SoCC 2010, pp. 39-50. doi:10.1145/1807128.1807136
- **Status:** peer-reviewed conference
- **Read:** full text of the author copy hosted by Microsoft Research, checked 2026-12.
- **Establishes:** For Joulemeter, "no physical power meter can be connected to a VM": "Only the total physical server power can be measured" (section 6.3). The per-VM error of 0.4 W to 2.4 W is inferred, not measured, by "equally dividing the total error by the number of VMs" from the server-total error of its refined models, 1.6 W to 4.8 W (section 6.3).
- **Used in Perf Sentinel for:** [What Perf Sentinel does not claim to know, the accuracy of splitting a host reading](#the-accuracy-of-splitting-a-host-reading).
- **Does not support:** a measured per-VM or per-service error.

### Fan et al. 2007

- **Citation:** X. Fan, W.-D. Weber, L. A. Barroso, "Power provisioning for a warehouse-sized computer", ISCA 2007, pp. 13-23. doi:10.1145/1250662.1250665
- **Status:** peer-reviewed conference
- **Read:** some sections, Google-hosted copy, checked 2026-12.
- **Parts read:** sections 2, 3 and 5 (power provisioning, power estimation, power savings), with figures 2 and 3.
- **Not read:** sections 1, 4, 6, 7 and 8 (introduction, power usage characterization, provisioning strategies, related work, conclusions).
- **Establishes:** The utilization power model P = P_idle + (P_busy - P_idle)(2u - u^r), where u is the average CPU utilization and r is fitted to each class of machines, 1.4 in the paper's example (section 3.2 and figure 2). At the level of a power distribution unit of a few hundred servers, once a fixed offset is removed, the model's error stays below 1 % (section 3.2).
- **Used in Perf Sentinel for:** the power curve of the `attributed-vs-saved` diagram (`docs/diagrams/src/build/d_attributed.py`), shown in [ENERGY.md](ENERGY.md#what-the-numbers-are-not) and [METHODOLOGY.md](METHODOLOGY.md#avoidable-energy-is-an-attributional-share).
- **Does not support:** a per-machine or per-request accuracy (the 1 % is an aggregate with the offset removed).

### Barroso, Hölzle 2007

- **Citation:** L. A. Barroso, U. Hölzle, "The Case for Energy-Proportional Computing", IEEE Computer 40(12), pp. 33-37, 2007. doi:10.1109/MC.2007.443
- **Status:** industry report
- **Read:** full text, Google-hosted copy, checked 2026-12. The article is a cover feature of the magazine, written by two Google engineers, and the review it went through could not be confirmed.
- **Establishes:** Servers run most of the time between 10 and 50 % of their maximum utilization (p. 34, and figure 1), and an energy-efficient server of 2007 "still consumes about half its full power when doing virtually no work" (p. 35, and figure 2).
- **Used in Perf Sentinel for:** [METHODOLOGY.md, avoidable energy is an attributional share](METHODOLOGY.md#avoidable-energy-is-an-attributional-share), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [LIMITATIONS.md](LIMITATIONS.md#avoidable-is-an-attributional-share-not-a-saving).
- **Does not support:** the idle share of current servers.

### Tröpgen et al. 2024

- **Citation:** H. Tröpgen, R. Schöne, T. Ilsche, D. Hackenberg, "16 Years of SPEC Power: An Analysis of x86 Energy Efficiency Trends", IEEE CLUSTER Workshops 2024, pp. 76-80. doi:10.1109/CLUSTERWorkshops61563.2024.00020 (preprint arXiv:2411.07062).
- **Status:** peer-reviewed workshop
- **Read:** full text of arXiv v1, checked 2026-12.
- **Not read:** the IEEE version.
- **Establishes:** Over the 676 SPECpower_ssj2008 results kept after filtering, dated by hardware availability (section II), the yearly mean active-idle draw went from 70.1 % of full-load power in 2006 to 15.7 % in 2017, then back up to 25.7 % in 2024 (section IV).
- **Used in Perf Sentinel for:** [METHODOLOGY.md, avoidable energy is an attributional share](METHODOLOGY.md#avoidable-energy-is-an-attributional-share), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), the `attributed-vs-saved` diagram.
- **Does not support:** the installed fleet (SPEC submissions are self-selected).

### Shen et al. 2013

- **Citation:** K. Shen, A. Shriraman, S. Dwarkadas, X. Zhang, Z. Chen, "Power Containers: An OS Facility for Fine-Grained Power and Energy Management on Multicore Servers", ASPLOS 2013, pp. 65-76. doi:10.1145/2451116.2451124
- **Status:** peer-reviewed conference
- **Read:** full text, author copy hosted by the University of Rochester, checked 2026-12.
- **Establishes:** Request-level power accounting attributes only active power (full minus idle) to requests (section 3.1) and treats idle power as a constant (section 4). The authors announce "no more than 11% errors" (abstract), from an indirect validation, a direct one per request not being feasible (section 4.2). It compares the energy of all requests, divided by the duration, with the measured active power of the system (section 4.2). Its worst-case error, depending on the machine, is 6 to 9 % when online measurements recalibrate the model, 13 to 35 % when they do not, and 20 to 41 % when the model also leaves out shared chip power (section 4.2). The power predicted for new mixes of requests errs by up to 11 % (section 4.2), on one of these three machines (figure 10).
- **Used in Perf Sentinel for:** [METHODOLOGY.md, avoidable energy is an attributional share](METHODOLOGY.md#avoidable-energy-is-an-attributional-share).
- **Does not support:** the size of idle power on other hardware.

### Mytton et al. 2024

- **Citation:** D. Mytton, D. Lundén, J. Malmodin, "Network energy use not directly proportional to data volume: The power model approach for more reliable network energy consumption calculations", Journal of Industrial Ecology 28(4), pp. 966-980, 2024. doi:10.1111/jiec.13512
- **Status:** peer-reviewed journal
- **Read:** full text of the published version (CC BY), from the University of Oxford repository copy, numbered 1 to 15, checked 2026-12. The publisher site answers HTTP 403 to automated fetches.
- **Not read:** the Supporting Information.
- **Establishes:** Network energy is not directly proportional to data volume (section 7, p. 13), so simple energy intensity calculations in kWh per gigabyte are "insufficient for accurately estimating real-world network energy consumption", and the authors propose a power model approach instead (abstract). "Network data volumes can easily increase by 10 or 100 times without the power going up more than 10%" (section 4, p. 5), and a kWh/GB average "implies a simple linear power model which starts at zero power for zero data" (section 4, p. 6): such numbers are "useful only for retrospective analysis where total data transfer and total energy consumption are known" (section 7, p. 12). The core network of fixed lines is modeled as "a fixed, baseline power of 1.5 W plus a variable 0.03 W per megabit per second of installed capacity" (section 5.1, p. 9), from 2010-2015 equipment (section 6.1, p. 12). In its worked example, an hour of video at 4 Mbps on a fixed line draws 18.2 W, customer equipment included (section 5.5.1, p. 10), of which 18 W are drawn "regardless of usage" and the session "caused an additional 0.2 W (the marginal impact)" (section 5.5.1, p. 11). That example applies the 0.03 W to the 4 Mbps used, not to the 100 Mbps installed (section 5.5.1, p. 10). Mobile access keeps a baseline too, 70 to 90 % of the energy on 4G, but 5G, with its sleep mode, is "more proportional to usage" (table 1, p. 4). Averages reported by operators go from 0.39 kWh/GB in 2015 to 0.07 in 2020 at Telefónica, which has a significant cellular network (table 2 and section 4.1, p. 7), and from 2.2 in 2014 to 0.3 in 2019 at Sprint (section 4.1, p. 8), and the authors find it unclear whether their boundaries match (section 4.1, p. 7). The paper is "not proposing anything related to data centers" (section 5.5.2, p. 11).
- **Used in Perf Sentinel for:** the directional status of the transport term, the limit of its high bound, [LIMITATIONS.md, network transport energy](LIMITATIONS.md#network-transport-energy), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [design 05, network transport energy](design/05-GREENOPS-AND-CARBON.md#network-transport-energy).
- **Does not support:** any kWh/GB value for the transport term.

### Aslan et al. 2018

- **Citation:** J. Aslan, K. Mayers, J. G. Koomey, C. France, "Electricity Intensity of Internet Data Transmission: Untangling the Estimates", Journal of Industrial Ecology 22(4), pp. 785-798, 2018. doi:10.1111/jiec.12630
- **Status:** peer-reviewed journal
- **Read:** full text (CC BY 4.0), Europe PMC full-text record PMC13070060, checked 2026-12.
- **Not read:** the Supporting Information.
- **Establishes:** Published estimates for 2000 to 2015 "vary up to 5 orders of magnitude" (under "Introduction"). "Differences in system boundary, assumptions used, and year to which the data apply significantly affect such estimates", while the "methodology used is not a major source of error" (abstract). On a common boundary of IP core and access networks (under "Methodology"), "excluding data centers and edge devices" (under "Number of Hops"), the paper estimates 0.06 kWh/GB for 2015 for fixed-line networks (abstract), by updating a 2012 estimate for the network of BT in the UK (under "Discussion"). Another study that meets its criteria gives 0.023 kWh/GB for the same year, in Sweden (under "Number of Hops", and table 3). In developed countries, the intensity of fixed-line networks has "decreased by half approximately every 2 years since 2000" (abstract). These are averages, "rather than specific or marginal estimates" (under "Introduction").
- **Used in Perf Sentinel for:** the width of the transport range, [LIMITATIONS.md, network transport energy](LIMITATIONS.md#network-transport-energy).
- **Does not support:** a per-GB value for traffic between or inside data centers, a marginal value, a value after 2015.

### Sustainable Web Design v4

- **Citation:** Sustainable Web Design, "Estimating Digital Emissions", Sustainable Web Design Model version 4, by Wholegrain Digital, Mightybytes, Footsprint, EcoPing and the Green Web Foundation. https://sustainablewebdesign.org/estimating-digital-emissions/
- **Status:** tool documentation
- **Read:** full text of the methodology page, checked 2026-12.
- **Establishes:** Version 4 gives networks an operational energy intensity of 0.059 kWh/GB, against 0.055 for data centers and 0.080 for user devices (under "Operational emissions"), and an embodied one of 0.013 kWh/GB, against 0.012 and 0.081 (under "Embodied emissions").
- **Used in Perf Sentinel for:** `NETWORK_ENERGY_PER_BYTE_KWH_HIGH` in `score/carbon.rs`, the high side of the `transport` row of `FACTOR_TABLE` (`sourced`), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [LIMITATIONS.md, network transport energy](LIMITATIONS.md#network-transport-energy).
- **Does not support:** cross-region server traffic alone (the figure covers whole networks, access networks included).

### Cloud Carbon Footprint 2026

- **Citation:** Cloud Carbon Footprint, "Methodology", open-source project sponsored by Thoughtworks Inc. https://www.cloudcarbonfootprint.org/docs/methodology
- **Status:** tool documentation
- **Read:** full text, checked 2026-12.
- **Establishes:** CCF builds on Etsy's Cloud Jewels (under "Summary") and estimates compute energy from utilization between SPECpower-derived minimum and maximum watts per vCPU (under "Compute"). It uses "point estimates without confidence intervals" and adds that "we cannot guarantee their accuracy" (under "Summary"). Its network coefficient is 0.001 kWh/Gb in the main text (under "Chosen coefficient", in the networking part), listed as kilowatt-hours per gigabyte in its appendix (under "Appendix I: Energy Coefficients:").
- **Used in Perf Sentinel for:** `NETWORK_ENERGY_PER_BYTE_KWH_LOW` in `score/carbon.rs` (applied per gigabyte), the low side of the `transport` row of `FACTOR_TABLE`, the `cloud_specpower` method, [LIMITATIONS.md, cloud SPECpower precision bounds](LIMITATIONS.md#cloud-specpower-precision-bounds), [METHODOLOGY.md](METHODOLOGY.md#background-energy-and-sci-primer), [design 05](design/05-GREENOPS-AND-CARBON.md#network-transport-energy).
- **Does not support:** any accuracy figure.

### Cloud Carbon Footprint coefficients 2026

- **Citation:** `cloud-carbon-footprint/ccf-coefficients`, `coefficients-{aws,gcp,azure}-use.csv`, snapshot of 24 April 2026. https://github.com/cloud-carbon-footprint/ccf-coefficients
- **Status:** dataset
- **Read:** via `scripts/refresh-instance-power.py`, checked 2026-12.
- **Parts read:** the columns `Architecture`, `Min Watts` and `Max Watts` of the AWS, GCP and Azure files and the code that computes them.
- **Not read:** the `GB/Chip` column, the instance lists, the embodied emissions files.
- **Establishes:** Idle and maximum watts per processor microarchitecture, per cloud provider (columns `Architecture`, `Min Watts` and `Max Watts`). They average the power of SPECpower servers divided by their hardware threads (file `ccfcoef/specpower.py`), with a memory term taken off the maximum on GCP (file `ccfcoef/gcp/coefficients.py`), and are applied per vCPU (Cloud Carbon Footprint 2026, under "Compute").
- **Used in Perf Sentinel for:** the embedded cloud SPECpower table (`score/cloud_energy/table_data.rs`, `SPECPOWER_VINTAGE`), [INSTANCE-TYPES.md](INSTANCE-TYPES.md), [LIMITATIONS.md, cloud SPECpower precision bounds](LIMITATIONS.md#cloud-specpower-precision-bounds).
- **Does not support:** burstable instances, a memory premium (CCF publishes none).

### SPECpower_ssj2008 results

- **Citation:** Standard Performance Evaluation Corporation (SPEC), SPECpower_ssj2008 published results. https://www.spec.org/power_ssj2008/results/
- **Status:** dataset
- **Read:** via the Cloud Carbon Footprint coefficients, which derive from it, table of all results and one report opened (xFusion FusionServer 2288 V8, January 2026), checked 2026-12.
- **Parts read:** the headings and first rows of the table of all results, the results summary and measurement devices of one report.
- **Not read:** the rest of that report, the other reports and the benchmark documentation.
- **Establishes:** Measured server power at load levels from active idle to full load (columns `Target Load` and `Average Active Power (W)` of a report), per submitted system (columns `avg. watts @ 100%` and `avg. watts @ active idle` of the table of all results).
- **Used in Perf Sentinel for:** the server power curves behind the Cloud Carbon Footprint coefficients and the `cloud_specpower` method, [METHODOLOGY.md](METHODOLOGY.md#background-energy-and-sci-primer), [ENERGY.md, sources](ENERGY.md#sources).
- **Does not support:** the accuracy of the curve on a given cloud host (no source gives one).

### Etsy 2020

- **Citation:** Etsy, "Cloud Jewels: Estimating kWh in the Cloud", Code as Craft blog, 23 April 2020. https://codeascraft.com/2020/04/23/cloud-jewels-estimating-kwh-in-the-cloud/
- **Status:** industry report
- **Read:** full text of the post, opened in a browser at its current address on etsy.com, checked 2026-12. The site answers HTTP 403 to automated fetches.
- **Establishes:** Cloud Jewels is a set of conversion factors that Etsy made to turn cloud usage into approximate energy (under "Cloud Jewels: Estimating kWh in the Cloud"). Its server estimate goes from a minimum to a maximum wattage in proportion to the average CPU utilization (under "Server wattage estimate"). Cloud Carbon Footprint builds on it (Cloud Carbon Footprint 2026, under "Summary") and follows its compute formula (Cloud Carbon Footprint 2026, under "Compute").
- **Used in Perf Sentinel for:** the origin of the `cloud_specpower` interpolation, [LIMITATIONS.md, cloud SPECpower precision bounds](LIMITATIONS.md#cloud-specpower-precision-bounds).
- **Does not support:** any accuracy figure.

### Davy 2021

- **Citation:** B. Davy (Teads), "Estimating AWS EC2 Instances Power Consumption", 30 March 2021, Teads Engineering blog, republished by the author on The Stack. https://thestack.technology/power-consumption-of-aws-ec2-instances/
- **Status:** industry report
- **Read:** full text of the republication on The Stack (updated 4 April 2025), checked 2026-12.
- **Not read:** the Medium original, which answers HTTP 403 to automated fetches.
- **Establishes:** From AWS bare-metal instances measured with RAPL (section 3.1), which the author calls "not as accurate as a power analyzer" (section 4.4), Teads writes that "if our measurements are not too wrong it means that using SPECpower data for the c5 would greatly underestimate actual power consumption" (section 4.4). The author gives three possible reasons for this gap: SPECpower machines whose CPUs do not match exactly, biased measuring tools, and stress tests that are too short (section 4.4). In a CPU load test, the CPU and memory of the c5.metal, with 96 vCPUs, draw 187 W at rest, 271 W at 20 % load, 338 W at 50 % and 480 W at full load (section 4.1). At full load in the same test, those of the m5.metal and the r5.metal draw 398 W and 578 W (section 4.3). The article's table per vCPU goes from 2.0 W at rest to 5.7 W at full load on c5, 2.1 to 5.4 W on m5 and 3.2 to 7.2 W on r5 (section 4.5), in a straight line from rest to the average of four tests at 100 %, AVX-512 and memory included (sections 4.3 and 4.4).
- **Used in Perf Sentinel for:** [LIMITATIONS.md, cloud SPECpower precision bounds](LIMITATIONS.md#cloud-specpower-precision-bounds), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds).
- **Does not support:** a calibrated correction of SPECpower figures.

## Grid carbon intensity, PUE and grid data

*Used for:* the grid intensity I, the PUE and their bounds.

### Miller et al. 2022

- **Citation:** G. J. Miller, K. Novan, A. Jenn, "Hourly accounting of carbon emissions from electricity consumption", Environmental Research Letters 17(4), art. 044073, 2022. doi:10.1088/1748-9326/ac6147
- **Status:** peer-reviewed journal
- **Read:** full text of the publisher's web page (CC BY 4.0), checked 2026-12.
- **Not read:** the equations, shown as images, figures 1 and 4 beyond their captions, and the supplementary information, except the results of the regions left out of figure 2.
- **Establishes:** Against hourly accounting, annual-average accounting "can over- or under-estimate carbon inventories as much as 35%" in certain settings, with effectively no bias in others (abstract). On two hydro-only grids of Washington State, left out of figure 2 for readability, the bias goes from -29 % to +182 % (figure 2, caption, and figure S8 of the supplementary information), while the text of the supplement says 20 to 106 % (under "Results for regions omitted from the main text (CHPD and DOPD)"). Data centers in California are overestimated by 0.5 to 8 % (section 4.2). In most cases, monthly averages do not substantially reduce the bias (abstract). Averages by month and hour of the day reduce it substantially, without eliminating it (section 4.3).
- **Used in Perf Sentinel for:** `K_I_REAL_TIME`, `K_I_HOURLY_PROFILE` and `K_I_ANNUAL_TABLE` in `score/uncertainty.rs`, [LIMITATIONS.md, hourly carbon profiles](LIMITATIONS.md#hourly-carbon-profiles), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** the gain of the embedded average daily profiles (an analogy, as the docs say), the region behind the 35 %.

### Tranberg et al. 2019

- **Citation:** B. Tranberg, O. Corradi, B. Lajoie, T. Gibon, I. Staffell, G. B. Andresen, "Real-time carbon accounting method for the European electricity markets", Energy Strategy Reviews 26, art. 100367, 2019. doi:10.1016/j.esr.2019.100367 (preprint arXiv:1812.06679).
- **Status:** peer-reviewed journal
- **Read:** full text of the preprint (arXiv v3) and its supplementary material, checked 2026-12.
- **Not read:** the version published in Energy Strategy Reviews.
- **Establishes:** Hourly flow tracing over European areas in 2017 finds substantial differences between production and consumption intensities (abstract). Between annual averages, the gap goes up to about x1.8, in Austria, with 136 kgCO2eq/MWh for production against 248 for consumption (supplementary table 4, p. 14). In the same table (supplementary table 4, p. 14), the two annual averages stay within 10 % of each other in Spain (340 against 327), Finland (191 against 174), France (76 against 82) and Hungary (439 against 447).
- **Used in Perf Sentinel for:** `K_I_REAL_TIME` and `K_I_ANNUAL_TABLE` in `score/uncertainty.rs`, and the gap the latter states it does not cover, [METHODOLOGY.md, operational CO2](METHODOLOGY.md#operational-co2), [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19).
- **Does not support:** a bound on the difference between Ember and Electricity Maps values.

### Ember 2025

- **Citation:** Ember, yearly electricity data, global generation release (one row per country, year and source), CC BY 4.0. https://ember-energy.org/data/
- **Status:** dataset
- **Read:** via `scripts/refresh-carbon-data.py`, refreshed 2026-12-09, with Ember's [methodology](https://files.ember-energy.org/public-downloads/ember_electricity_data_methodology.pdf), checked 2026-12.
- **Parts read:** columns `ISO 3 code`, `Year`, `Electricity source`, `Emissions intensity (gCO2e/kWh)`, methodology p. 15 and 16.
- **Not read:** the other columns, and the rest of the methodology, country notes included.
- **Establishes:** Emissions intensity of electricity per country, in gCO2e/kWh, latest year per country (columns `Emissions intensity (gCO2e/kWh)` and `Year`, row "Total generation"). It is generation-based: the emissions are the generation multiplied by emissions factors (methodology, p. 15). The figures "aim to include full lifecycle emissions" (methodology, p. 15).
- **Used in Perf Sentinel for:** the nationally gridded rows of the annual table (`score/carbon_data.rs`, `CARBON_TABLE_VINTAGE` = `ember-2025`) and the levels of the hourly profiles, [METHODOLOGY.md, operational CO2](METHODOLOGY.md#operational-co2), [design 05, carbon intensity data](design/05-GREENOPS-AND-CARBON.md#carbon-intensity-data).
- **Does not support:** subnational grids, a consumption-based intensity.

### Electricity Maps 2024

- **Citation:** Electricity Maps, yearly and hourly carbon intensity data per zone, consumption-based. https://portal.electricitymaps.com/datasets
- **Status:** dataset
- **Read:** page checked 2026-12, through an [archived copy](https://web.archive.org/web/20251013155038/https://portal.electricitymaps.com/datasets?zone=US) of the dataset portal (13 October 2025), the [help center article](https://help.electricitymaps.com/en/articles/13169264-datasets-and-csv-downloads) on datasets and the [methodology](https://www.electricitymaps.com/data/methodology). The portal address now leads to the live map, and the files are kept for academic users and Scope 2 accounting.
- **Parts read:** the list of files on the archived portal page, the help center article, and part I of the methodology.
- **Not read:** the files themselves, which need an account. The levels embedded in Perf Sentinel were not re-derived from them.
- **Establishes:** Carbon intensity per grid zone (help center article, under "What CSV datasets include"), yearly and hourly (archived portal page, under "Datasets"). It is consumption-based (methodology, under "I. Foundational Methodological Choices").
- **Used in Perf Sentinel for:** the subnational rows of `MANUAL_CARBON_ROWS` in `score/carbon.rs` and the levels to which some hourly profiles are rescaled (`score/carbon_profiles.rs`: France, Germany, Brazil), [LIMITATIONS.md, hourly carbon profiles](LIMITATIONS.md#hourly-carbon-profiles).

### Electricity Maps API

- **Citation:** Electricity Maps API, live carbon intensity per zone, `lifecycle` or `direct` emission factor. https://app.electricitymaps.com/developer-hub/api/reference
- **Status:** dataset
- **Read:** via the client in `score/electricity_maps/`, with the [API documentation](https://app.electricitymaps.com/docs), opened in a browser, checked 2026-12. The client calls version 4 of the API, and the documentation describes version 5.
- **Parts read:** fields `carbonIntensity`, `isEstimated`, `estimationMethod`, pages on emission factors and on the migration from v4.
- **Not read:** the other endpoints of the API.
- **Establishes:** Live carbon intensity per zone (field `carbonIntensity`), with either a lifecycle factor or a direct one, which counts only the emissions "released directly from the operation of the power plant (like burning fuel)" (under "Emission factors").
- **Used in Perf Sentinel for:** the `real_time` intensity source when `[green.electricity_maps]` is configured, [CONFIGURATION.md](CONFIGURATION.md), [design 05](design/05-GREENOPS-AND-CARBON.md#electricity-maps-real-time-intensity-integration), [METHODOLOGY.md](METHODOLOGY.md#background-energy-and-sci-primer).

### ENTSO-E Transparency Platform

- **Citation:** ENTSO-E Transparency Platform, generation per production type in Europe, fed by the transmission system operators (EirGrid, TenneT, Svenska kraftnät, Elia, Fingrid, Terna, REE, PSE, Statnett and others). https://transparency.entsoe.eu/
- **Status:** dataset
- **Read:** page checked 2026-12, the platform's [description of generation per production type](https://transparencyplatform.zendesk.com/hc/en-us/articles/16648290299284-Actual-Generation-per-Production-Type-16-1-B-C), opened in a browser.
- **Parts read:** the descriptions of the generation published under articles 16.1.b and 16.1.c, and their notes by area.
- **Not read:** the data itself. The profile shapes embedded in Perf Sentinel were not re-derived from it.
- **Establishes:** Net generation by production type and per market time unit, estimated where it is not known (under "Aggregated generation per type"). It covers countries, control areas and bidding zones (column "Area" of the notes by area).
- **Used in Perf Sentinel for:** the shapes of the European hourly profiles, 2022 to 2024 (`score/carbon_profiles.rs`, including the per-operator credits of the flat-year European profiles), [LIMITATIONS.md, hourly carbon profiles](LIMITATIONS.md#hourly-carbon-profiles), [design 05, hourly profiles](design/05-GREENOPS-AND-CARBON.md#hourly-carbon-intensity-profiles).
- **Does not support:** measured shapes of the current year (the profiles are static averages).

### EIA Open Data

- **Citation:** U.S. Energy Information Administration, Open Data API, hourly generation by fuel type per balancing authority (PJM, MISO, CAISO, BPA and others). https://www.eia.gov/opendata/
- **Status:** dataset
- **Read:** page checked 2026-12, the open data portal and its page [About the EIA-930 data](https://www.eia.gov/electricity/930-content/about.html), opened in a browser.
- **Parts read:** the data elements, their descriptions, the time reporting and the file descriptions of the EIA-930 page.
- **Not read:** the API itself, which needs a key. The profile shapes embedded in Perf Sentinel were not re-derived from it.
- **Establishes:** Hourly net generation by energy source for each balancing authority of the Lower 48 states (under "Downloadable .csv files"), limited to the generating units that an authority manages or can see (under "Net generation and net generation by energy source").
- **Used in Perf Sentinel for:** the U.S. hourly profiles (`us-east-1`, `us-east-2`, `us-west-1`, `us-west-2` in `score/carbon_profiles.rs`), [LIMITATIONS.md, hourly carbon profiles](LIMITATIONS.md#hourly-carbon-profiles).

### AEMO and OpenNEM

- **Citation:** Australian Energy Market Operator, National Electricity Market 5-minute generation data, read through OpenNEM (now Open Electricity). https://openelectricity.org.au/
- **Status:** dataset
- **Read:** page checked 2026-12, the site's about page and the [networks guide](https://docs.openelectricity.org.au/guides/networks) of its documentation.
- **Parts read:** the description of the National Electricity Market in the networks guide, and the mission text of the about page.
- **Not read:** the data itself. The profile shape embedded in Perf Sentinel was not re-derived from it.
- **Establishes:** Generation data of the National Electricity Market at 5-minute steps (networks guide, under "Primary Networks").
- **Used in Perf Sentinel for:** the Sydney (`ap-southeast-2`) hourly profile in `score/carbon_profiles.rs`, [RELEASE-PROCEDURE.md](RELEASE-PROCEDURE.md).

### NESO Carbon Intensity API

- **Citation:** National Energy System Operator (formerly National Grid ESO), Carbon Intensity API for Great Britain, CC BY 4.0 and API terms. https://api.carbonintensity.org.uk
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/neso.rs`, with NESO's [forecast methodology](https://www.neso.energy/data-portal/national-carbon-intensity-forecast/national_carbon_intensity_forecast_methodology) (issue of May 2024), checked 2026-12.
- **Parts read:** the fields `from`, `intensity.actual` and `intensity.forecast`, and the whole methodology (3 pages).
- **Not read:** the regional and statistics endpoints of the API.
- **Establishes:** Half-hourly direct CO2 intensity of electricity consumed in Great Britain, imports included, upstream emissions left out (methodology, p. 1 and 2). Biomass counts at 120 gCO2/kWh (methodology, table 1, p. 2), a value reported as 120 ± 120 under 'consumption-based' accounting (methodology, note i, p. 3).
- **Used in Perf Sentinel for:** the shape of the UK (`eu-west-2`) hourly profile and the live `real_time` rows tagged `neso`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md), [design 05, hourly profiles](design/05-GREENOPS-AND-CARBON.md#hourly-carbon-intensity-profiles).

### Fraunhofer ISE Energy-Charts

- **Citation:** Fraunhofer Institute for Solar Energy Systems ISE, Energy-Charts. https://www.energy-charts.info/
- **Status:** dataset
- **Read:** page checked 2026-12, the [API documentation](https://api.energy-charts.info/) and the [CO2 emissions chart](https://www.energy-charts.info/charts/co2_emissions/chart.htm?l=en&c=DE), opened in a browser.
- **Parts read:** the description of the public power endpoint, and the title, source and yearly values of the emissions chart.
- **Not read:** the other charts and endpoints. The profile shape embedded in Perf Sentinel was not re-derived from them.
- **Establishes:** Public net electricity production per production type (API documentation, under "Public Power"), and the yearly CO2 emissions of electricity generation in Germany, from the Umweltbundesamt (under "Carbon dioxide emissions from electricity generation in Germany").
- **Used in Perf Sentinel for:** the shape of the Germany (`eu-central-1`) hourly profile, [design 05, hourly profiles](design/05-GREENOPS-AND-CARBON.md#hourly-carbon-intensity-profiles).

### RTE éCO2mix

- **Citation:** RTE, éCO2mix national real-time data (`eco2mix-national-tr`) on the ODRÉ open data platform, Licence Ouverte v2.0. https://odre.opendatasoft.com/
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/rte.rs`, with the dataset's description on ODRÉ and [RTE's page on CO2 per kWh](https://www.rte-france.com/donnees-publications/eco2mix-donnees-temps-reel/emissions-co2-par-kwh-produit-france), checked 2026-12.
- **Parts read:** the fields `taux_co2` and `date_heure`, the dataset's description, and the method text of RTE's page.
- **Not read:** the other fields of the dataset.
- **Establishes:** Direct emissions per kWh of French electricity production, estimated at 15-minute steps (field `taux_co2`, and the dataset's description). They come from combustion in thermal plants only, imports excluded (RTE's page, under "Emissions de gaz à effet de serre liées à la production d'électricité en France").
- **Used in Perf Sentinel for:** the shape of the France (`eu-west-3`) hourly profile and the live `real_time` rows tagged `rte_eco2mix`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md).

### Fingrid open data

- **Citation:** Fingrid, open data datasets 265 (consumption) and 266 (production) of Finland, CC BY 4.0. https://data.fingrid.fi/
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/fingrid.rs`, with the pages of datasets 265 and 266 and Fingrid's [method page](https://www.fingrid.fi/en/electricity-market-information/real-time-co2-emissions-estimate/), checked 2026-12.
- **Parts read:** the fields `startTime` and `value`, the pages of datasets 265 and 266, and the text and table 2 of the method page.
- **Not read:** the other datasets, and the history of coefficients in table 1 of the method page.
- **Establishes:** Emission factors of Finnish electricity production or consumption at 3-minute steps (row "Data period" of both dataset pages). They are direct: hydro, nuclear, wind and solar power count as emission-free, and the life cycle of plants and infrastructure is left out (method page, under "Real-time CO2 emissions estimate"). In consumption, imports count at country coefficients updated once a year (method page, under "Real-time CO2 emissions estimate"). Over a year, consumption goes up to x1.25 production, in 2021 (94 against 75 gCO2/kWh), and the real-time production factor stays within x1.16 of the official statistic from 2018 to 2024 (method page, table 2).
- **Used in Perf Sentinel for:** the live `real_time` rows tagged `fingrid`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md).

### Energinet Energi Data Service

- **Citation:** Energinet, Energi Data Service, dataset `CO2Emis`, Denmark `DK1` and `DK2`, CC BY 4.0. https://api.energidataservice.dk
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/energinet.rs`, with the dataset's description and Energinet's [declaration for 2023](https://www.energinet.dk/media/tsfjn5hj/24_06569-4-miljodeklaration-2023-arsgennemnsnit.pdf) (in Danish), checked 2026-12.
- **Parts read:** columns `Minutes5UTC`, `PriceArea`, `CO2Emission`, the dataset's description, and p. 4 of the declaration for 2023.
- **Not read:** the rest of the declaration, and the other datasets.
- **Establishes:** CO2 per kWh consumed in Denmark at 5-minute steps, imports included (dataset's description, under "CO2 Emission"). It is direct: the declarations this description refers to count only combustion, not fuel transport or the building and disposal of plants (declaration for 2023, p. 4).
- **Used in Perf Sentinel for:** the live `real_time` rows tagged `energinet`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md).

### REE e·sios

- **Citation:** Red Eléctrica (REE), e·sios, indicator 10355, mainland Spain, under the e·sios legal notice. https://api.esios.ree.es
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/esios.rs`, with the indicator's page on e·sios, opened in a browser, and REE's [note on CO2 emissions](https://api.esios.ree.es/documents/580/download?locale=es) (March 2021, in Spanish), checked 2026-12.
- **Parts read:** fields `value`, `datetime_utc`, `geo_id`, the indicator's information box, and REE's note, which does not name it.
- **Not read:** the other indicators.
- **Establishes:** CO2 of peninsular Spanish generation (field `geo_id`, 8741 for the peninsula) at 5-minute steps (under "CO2 ASOCIADO GENERACIÓN T.REAL"). REE's method counts direct emissions only (note, annex I, p. 5), and leaves out those of imported energy (note, annex I, p. 8).
- **Used in Perf Sentinel for:** the live `real_time` rows tagged `ree_esios`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md).

### Open Electricity

- **Citation:** Open Electricity (The Superpower Institute), API v4, Australian NEM regions and WEM, CC BY-NC 4.0. https://openelectricity.org.au/
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/open_electricity.rs`, with the [emissions](https://docs.openelectricity.org.au/guides/emissions) and [networks](https://docs.openelectricity.org.au/guides/networks) guides, checked 2026-12.
- **Parts read:** the metrics `energy` and `emissions` by `region` and `fueltech`, and the emissions and networks guides.
- **Not read:** the market and facility endpoints.
- **Establishes:** Direct emissions, "Scope 1", without life cycle or fuel extraction (emissions guide, under "Scope Limitations"). They cover the local generation of each region only, so no imports (emissions guide, under "Interconnector Flows"), at 5-minute steps in the NEM and the WEM (networks guide, under "Primary Networks"). Rooftop solar is included (field `solar_rooftop`), from a source at 30-minute steps (networks guide, under "Secondary Networks").
- **Used in Perf Sentinel for:** the live `real_time` rows tagged `open_electricity`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md).

### MAVIR

- **Citation:** MAVIR (Hungarian transmission system operator), charts of the CO2 emissions of domestic producers and of their ratio to gross domestic generation (chart 1000687), no open licence. https://www.mavir.hu/web/mavir/co2-kibocsatas-reszaranya-a-brutto-hazai-termelesben
- **Status:** dataset
- **Read:** some sections, the pages of the [ratio](https://www.mavir.hu/web/mavir/co2-kibocsatas-reszaranya-a-brutto-hazai-termelesben), of the [emissions](https://www.mavir.hu/web/mavir/hazai-termelok-co2-kibocsatas-mennyisege) and of the gross generation mix, opened in a browser, and the Hungarian and English exports of chart 1000687, checked 2026-12.
- **Parts read:** the titles, axes, legends and curves of the three charts for 28 and 29 December 2026, and the columns of the exports.
- **Not read:** the rest of the website, and the method, which none of these pages gives.
- **Establishes:** Greenhouse gas emissions per gross domestic generation, so without imports, and without household and prosumer solar (column "Measured ratio of greenhouse gas emission in gross domestic production - w/o HSPP and Prosumer PV generation"). The step is 15 minutes (column "Date"). The ratio is labelled in t/MW (under "CO2 kibocsátás részaránya a bruttó hazai termelésben"), and the emissions in t per 15 minutes, "t/15p" (under "Hazai termelők CO2 kibocsátás mennyisége"). By these labels, tonnes per MWh are four times the printed ratio, which MAVIR has not confirmed (all parts read). The emissions divided by the generation in MW give the ratio back within 1 % in 90 of 92 quarter hours of 28 and 29 December 2026 (all parts read). The titles read as emissions at the plants, but no page says whether the figure is direct, nor whether it counts biomass and the heat of cogeneration (all parts read).
- **Used in Perf Sentinel for:** the feed `[green.mavir]`, suspended since 0.58.4, [CONFIGURATION.md](CONFIGURATION.md), and the rows tagged `mavir` in reports of 0.32.0 to 0.58.3.
- **Does not support:** a carbon intensity of Hungarian electricity. On 28 and 29 December 2026, neither the printed ratio nor four times the ratio falls in the range Perf Sentinel expects from the generation mix, and the emissions rise when gas generation falls.

### em6

- **Citation:** em6 (Energy Market Services, Transpower), current carbon intensity, New Zealand, all rights reserved. https://api.em6.co.nz/ords/em6/data_api
- **Status:** dataset
- **Read:** via the feed client `score/grid_feed/em6.rs`, with the operator's [carbon methodology](https://web.archive.org/web/20260208071130/https://www.ems.co.nz/documents/817/em6_carbon_intensity_1.6.pdf) (version 1.6, November 2025, copy archived on 8 February 2026), checked 2026-12. The operator's site answers HTTP 403.
- **Parts read:** the fields `timestamp` and `nz_carbon_gkwh`, and the methodology up to its API examples.
- **Not read:** the API examples of the methodology, and the other em6 feeds.
- **Establishes:** CO2 of electricity generation in New Zealand, from emission factors given only to the units that produce CO2, hence direct (methodology, under "Methodology"), at 30-minute steps (field `timestamp`). It covers grid-connected generation, embedded generation not being visible (methodology, under "Limitations"), without battery discharge (methodology, under "Batteries").
- **Used in Perf Sentinel for:** the live `real_time` rows tagged `em6`, [ENERGY.md, sources](ENERGY.md#sources), [CONFIGURATION.md](CONFIGURATION.md).

### Uptime Institute 2024

- **Citation:** Uptime Institute, *Global Data Center Survey 2024*, and Uptime Institute Journal, "Large data centers are mostly more efficient, analysis confirms", 7 February 2024.
- **Status:** industry report
- **Read:** some sections, survey PDF with page numbers and the journal post on its web page, checked 2026-12.
- **Parts read:** pages 7 to 9 and figure 2 of the survey, its other mentions of PUE, and the whole journal post.
- **Not read:** the rest of the survey.
- **Establishes:** The 2024 survey gives an industry average PUE of 1.56 (p. 7), over the largest data center of each respondent (n = 526, figure 2, p. 8), and publishes means only, no dispersion (all parts read), apart from the remark that many recent builds reach 1.3 (p. 8). The journal post gives 1.58 for 2023, weighted per respondent, and a capacity-weighted figure of 1.47, on 2023 data (under "Influence of larger sites on PUE").
- **Used in Perf Sentinel for:** `K_PUE_GENERIC` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).
- **Does not support:** a spread around the average PUE.

### Uptime Institute 2025

- **Citation:** D. Donnellan, A. Lawrence, D. Bizo, O. Rogers, P. Judge, J. Davis, M. Smolaks, R. Weinschenk, *Uptime Institute Global Data Center Survey 2025*, UII Keynote Report 180, July 2025.
- **Status:** industry report
- **Read:** some sections, survey PDF with page numbers, checked 2026-12.
- **Parts read:** the PUE section, p. 7 and 8, with figure 2.
- **Not read:** the rest of the survey.
- **Establishes:** Respondents' annual PUE had a weighted average of 1.54 in 2025 (p. 7), with 681 respondents, after 1.58 in 2023 and 1.56 in 2024 (figure 2). It was the sixth consecutive year the figure barely moved (p. 7). Among respondents, 15 % report 1.3 or better, and the average is 1.48 for sites of about five years at most and 1.44 from 20 MW (p. 8).
- **Used in Perf Sentinel for:** `GENERIC_PUE` = 1.5 in `score/carbon.rs`, `K_PUE_GENERIC` in `score/uncertainty.rs`, [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

### Google 2026

- **Citation:** Google, "Data center efficiency". https://datacenters.google/efficiency/
- **Status:** industry report
- **Read:** full text of the page, checked 2026-12.
- **Establishes:** A fleet trailing-twelve-month PUE of 1.09 at Q4 2024 (under "2024 PUE Yearly Report") and at Q2 2026, with campuses from 1.04 to 1.15 at Q2 2026, among those with at least twelve months of data (under "2026 PUE Yearly Report").
- **Used in Perf Sentinel for:** the GCP PUE of 1.09 in `Provider::pue` (`score/carbon.rs`), `K_PUE_PROVIDER` in `score/uncertainty.rs`, [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).
- **Does not support:** the spread of other providers (extended to them by analogy).

### AWS 2024

- **Citation:** Amazon, "AWS Cloud" sustainability page. https://sustainability.aboutamazon.com/products-services/aws-cloud
- **Status:** industry report
- **Read:** page checked 2026-12.
- **Parts read:** the text under "Power usage effectiveness", and the PUE tables by geography and by AWS Region, with their CSV file.
- **Not read:** the rest of the page, and the PUE methodology it refers to.
- **Establishes:** A global average PUE of 1.15 for 2024 and 1.14 for 2025 (under "Power usage effectiveness", and row "Global" of the table). By AWS Region, it goes from 1.07 (Melbourne) to 1.46 (Hyderabad) in 2024, with 1.35 in Frankfurt and 1.42 in Mumbai (under "See available regions PUE and WUE").
- **Used in Perf Sentinel for:** the AWS PUE of 1.15 in `Provider::pue` (`score/carbon.rs`), [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

### Microsoft 2025

- **Citation:** Microsoft, "Datacenter efficiency". https://datacenters.microsoft.com/sustainability/efficiency/
- **Status:** industry report
- **Read:** full text of the page, opened in a browser, checked 2026-12. The site answers HTTP 403 to automated fetches.
- **Establishes:** A global PUE of 1.17 for FY25 (July 2024 to June 2025) and 1.16 for FY24 (row "Global"), over datacenters that Microsoft fully owns and controls and that were operational for 12 months at the time of calculation (under "What is WUE?", in the notes to the table). For FY25, Asia Pacific is at 1.28 and the two other regions at 1.16 (rows "Asia Pacific", "Americas" and "Europe, Middle East & Africa").
- **Used in Perf Sentinel for:** the Azure PUE of 1.17 in `Provider::pue` (`score/carbon.rs`), [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

### OVHcloud 2025

- **Citation:** OVHcloud, "PUE, WUE, REF values, Fiscal Year 2025". https://www.ovhcloud.com/sites/default/files/external_files/kpis_fy25.pdf
- **Status:** industry report
- **Read:** full text, checked 2026-12.
- **Establishes:** A group PUE of 1.24 for FY25 (row "OVH Group"), with datacenters from 1.19 (Strasbourg, Erith, Limburg) to 1.36 (Vint Hill, column "PUE").
- **Used in Perf Sentinel for:** the OVHcloud PUE of 1.24 in `Provider::pue` (`score/carbon.rs`), [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

### Scaleway 2025

- **Citation:** Scaleway, *Impact Report 2025*. https://www-uploads.scaleway.com/Impact_Report2025_22ee3a8232.pdf
- **Status:** industry report
- **Read:** some sections, PDF with page numbers, checked 2026-12.
- **Parts read:** pages 23 to 28, 31 and 32 (key indicators, data center table, PUE and WUE, French data centers).
- **Not read:** the rest of the report.
- **Establishes:** An average PUE of 1.375 in 2024 (p. 25) over ten datacenters, four in France, three in the Netherlands, three in Poland (p. 23), from 1.24 (WAW2) to 1.50 (WAW1 and WAW3, table of p. 25). The report does not say how this average is made (all parts read). From its table, the plain mean is 1.395 and the mean weighted by electricity about 1.29 to 1.30, DC5 taking 71 % of it at a PUE of 1.25 (computed here, table of p. 25).
- **Used in Perf Sentinel for:** the Scaleway PUE of 1.375 in `Provider::pue` (`score/carbon.rs`), [design 05, PUE values](design/05-GREENOPS-AND-CARBON.md#pue-values).

## Life cycle, embodied carbon and accounting frameworks

*Used for:* the embodied term M, the SCI frame of the carbon formula, the uncertainty model and the avoidable share.

### Boavizta

- **Citation:** Boavizta, BoaviztAPI documentation (pages "Error margin" and "Consumption profiles") and issue Boavizta/boaviztapi#214. https://doc.api.boavizta.org/, https://github.com/Boavizta/boaviztapi/issues/214
- **Status:** tool documentation
- **Read:** full text of the two documentation pages and of issue #214 with its comments, checked 2026-12.
- **Establishes:** BoaviztAPI's `min` and `max` cover the uncertainty of incomplete input only (under "Error margin from incomplete user input"), such as the configuration of the equipment (issue #214, under "Problem") or a default usage location (under "Error margin from default values"). They are computed at the lowest and the highest value, for example a low and a high amount of RAM (issue #214, under "Problem"). "We do not take into account the error margin from the impact factors in the API" (under "Error margin from the impact factors"), and error margins are "not yet implemented" for consumption profiles (under "Consumption profile"). An embodied GWP response for a server, end of life left out, spans x0.40 to x3.16 around its value, 252.48 to 2010.6 kgCO2e for 636.11 (issue #214, under "Problem").
- **Used in Perf Sentinel for:** `K_EMBODIED` in `score/uncertainty.rs`, [SCHEMA.md, carbon bounds](SCHEMA.md#carbon-bounds-v19), [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), the embodied term, [design 05, embodied carbon](design/05-GREENOPS-AND-CARBON.md#embodied-carbon-m-term).
- **Does not support:** the allocation of embodied carbon per request (no source exists, as the code says), a statistical confidence interval.

### Green Software Foundation 2024

- **Citation:** Green Software Foundation, *Software Carbon Intensity (SCI) Specification*, text version 1.1.0, https://sci.greensoftware.foundation/. Version 1.0 was published as ISO/IEC 21031:2024, *Information technology, Software Carbon Intensity (SCI) specification* (ISO/IEC JTC 1, March 2024).
- **Status:** standard or specification
- **Read:** full text of version 1.1.0 on the GSF site, checked 2026-12.
- **Not read:** the ISO text (paywall).
- **Establishes:** SCI = (O + M) per R (under "Methodology summary"). For the grid intensity of the operational emissions O, when the electricity consumption is connected to a grid, "the short run marginal, long run marginal, or average emissions grid intensity of that grid shall be used, which excludes any market-based measures" (under "Region-specific carbon intensity"). The share of embodied emissions of a software application is M = TE x TS x RS (under "Embodied emissions"). Modelled data is allowed when real data is lacking ("the SCI allows for data generated through modeling, using best estimates instead", under "Introduction").
- **Used in Perf Sentinel for:** the SCI frame `carbon = E x I + M`, applied as `E x PUE x I + M`, the embodied allocation, [METHODOLOGY.md](METHODOLOGY.md#background-energy-and-sci-primer), [ENERGY.md, where each number comes from](ENERGY.md#where-each-number-comes-from), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [LIMITATIONS.md, SCI semantics](LIMITATIONS.md#sci-v10-semantics-numerator-vs-intensity), [design 05](design/05-GREENOPS-AND-CARBON.md#sci-v10-alignment).
- **Does not support:** any coefficient, an uncertainty model or bounds.

### GHG Protocol 2011

- **Citation:** GHG Protocol, *Quantitative Inventory Uncertainty*, guidance to the Product Standard and the Corporate Value Chain (Scope 3) Standard, undated PDF (file created October 2011). https://ghgprotocol.org/sites/default/files/Quantitative%20Uncertainty%20Guidance.pdf
- **Status:** standard or specification
- **Read:** full text, the two equations and the figures read on the page images, checked 2026-12.
- **Establishes:** For activity data and emission factors, the log-normal distribution "is often determined to be a reasonable fit" (p. 1). The approximate 95 % geometric interval runs from mean / GSD² to mean x GSD² (note 21, p. 10). The uncertainty factors of one input give its GSD² as exp(√Σ(ln U)²), the basic factor included (p. 2), and those of the pedigree matrix "are ultimately based on expert judgment" (p. 1). Independent log-normal inputs propagate to a total by summing their squared ln GSD, each weighted by its squared sensitivity (p. 3). Its table 2 suggests basic uncertainty factors per category, 3.00 for infrastructure (table 2, p. 3), a minimal rating that "may vary by process type or other factors" (p. 2).
- **Used in Perf Sentinel for:** the `ghg_lognormal_bounds_v3` model and `K_EMBODIED` in `score/uncertainty.rs`, [METHODOLOGY.md, carbon bounds](METHODOLOGY.md#carbon-bounds), [LIMITATIONS.md, uncertainty](LIMITATIONS.md#uncertainty-bounds-derived-term-by-term), [REPORTING.md](REPORTING.md).
- **Does not support:** the factors of the other terms, the allocation of embodied carbon per request, a factor whose two sides differ, the sum of bounds between terms (two rules of Perf Sentinel's own, the second one conservative).

### GHG Protocol 2015

- **Citation:** M. Sotos (WRI), *GHG Protocol Scope 2 Guidance: An amendment to the GHG Protocol Corporate Standard*, WRI and WBCSD, 2015. https://ghgprotocol.org/scope-2-guidance
- **Status:** standard or specification
- **Read:** some sections, PDF of the GHG Protocol site with its corrections up to April 2025, checked 2026-12.
- **Parts read:** section 5.3 of chapter 5 (scope 2 boundary), section 6.5 and table 6.2 of chapter 6 (location-based emission factors).
- **Not read:** the other sections and chapters, and the appendices.
- **Establishes:** Scope 2 includes indirect emissions from generation only, those of upstream fuels, transmission and distribution going to scope 3 category 3 (section 5.3, p. 34), and location-based emission factors "should convey combustion-only (direct) GHG emission rates" (table 6.2, p. 47).
- **Used in Perf Sentinel for:** the comment on `EmissionFactorType::Direct` in `score/electricity_maps/config.rs`.

### Published request rates 2010-2026

- **Citation:** Public figures of 28 operators on their production traffic and server counts, 2010 to 2026: engineering blogs, High Scalability case studies, vendor deployment pages, one annual report, one conference paper (doi:10.1109/iiswc.2010.5649408) and one public metrics dashboard. Each operator and its link: [design 05, request rate behind the default](design/05-GREENOPS-AND-CARBON.md#request-rate-behind-the-default).
- **Status:** industry report
- **Read:** some sections, the sources listed in [the table of design 05](design/05-GREENOPS-AND-CARBON.md#request-rate-behind-the-default), checked 2026-12. The Travelport annual report was read through a summarizing tool.
- **Parts read:** for each of the 28 operators, the traffic and the server count.
- **Not read:** the rest of each source.
- **Establishes:** The average rate per physical server, once converted, spans 0.81 to 85 requests per second across the 28 operators, with a geometric mean of 7.3 (computed from [the table of design 05](design/05-GREENOPS-AND-CARBON.md#request-rate-behind-the-default)).
- **Used in Perf Sentinel for:** `K_EMBODIED_DEFAULT_RATE` in `score/uncertainty.rs`, the bounds of the default embodied value, [LIMITATIONS.md, uncertainty](LIMITATIONS.md#uncertainty-bounds-derived-term-by-term).
- **Does not support:** a measured 95 % interval (a convenience sample of operators who publish, their figures unaudited), a rate for lightly used internal applications.

### UNEP/SETAC 2011

- **Citation:** UNEP/SETAC Life Cycle Initiative, *Global Guidance Principles for Life Cycle Assessment Databases: A Basis for Greener Processes and Products* ("Shonan Guidance Principles"), eds. G. Sonnemann and B. Vigon, UNEP, Paris, 2011.
- **Status:** institutional guidance
- **Read:** some sections, the [PDF hosted by the IBICT repository](https://bdlis.ibict.br/bitstreams/0528d402-83f5-4770-b160-32c0db3d58d0/download), checked 2026-12.
- **Parts read:** the glossary definitions of the attributional and consequential approaches, p. 132 and 133.
- **Not read:** the rest of the guidance.
- **Establishes:** The glossary definitions of the attributional approach (p. 132) and the consequential approach (p. 133).
- **Used in Perf Sentinel for:** [METHODOLOGY.md, avoidable energy is an attributional share](METHODOLOGY.md#avoidable-energy-is-an-attributional-share), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [LIMITATIONS.md](LIMITATIONS.md#avoidable-is-an-attributional-share-not-a-saving).
- **Does not support:** a figure for what a fix saves.

### WBCSD 2023

- **Citation:** World Business Council for Sustainable Development, *Guidance on Avoided Emissions*, March 2023.
- **Status:** institutional guidance
- **Read:** some sections, the [Internet Archive copy of 23 March 2023](https://web.archive.org/web/20230323180039/https://www.wbcsd.org/contentwbc/download/15909/229494/1), checked 2026-12. The WBCSD archive site did not answer.
- **Parts read:** the definition of avoided emissions (p. 14 and 17) and the reporting principles (p. 10 and section 6.1.1, p. 40).
- **Not read:** the rest of the guidance, and its version 2.0 of July 2025 (download behind a registration form).
- **Establishes:** Avoided emissions are "the result of a comparative assessment between a scenario including the use of a given solution, and a hypothetical scenario where the solution is not present" (p. 14), and they "shall always be reported separately from" GHG inventory footprints (p. 10, and section 6.1.1, p. 40).
- **Used in Perf Sentinel for:** keeping avoidable figures next to the totals, never subtracted from them, [METHODOLOGY.md, avoidable energy is an attributional share](METHODOLOGY.md#avoidable-energy-is-an-attributional-share), [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not).
- **Does not support:** a direct requirement on Perf Sentinel (the guidance targets corporate claims and applies here by analogy).

## Database and software energy

*Used for:* the premise and the caveats of the per-operation coefficients, and ranking by relative figures.

### Tsirogiannis et al. 2010

- **Citation:** D. Tsirogiannis, S. Harizopoulos, M. A. Shah, "Analyzing the energy efficiency of a database server", ACM SIGMOD 2010, pp. 231-242. doi:10.1145/1807167.1807194
- **Status:** peer-reviewed conference
- **Read:** full text, the [copy hosted by the University of Antwerp](https://adrem.uantwerpen.be/sites/default/files/energy_sigmod10.pdf), checked 2026-12.
- **Establishes:** On one 8-core server of 2009 (sections 2 and 3) running analytic workloads (section 1.3), the CPU power of different database operators at the same CPU utilization can differ by as much as 60% (abstract), and the idle power of the whole server is about half of its peak power (section 1.1). On that server, with the power of the whole system counted (section 3), the highest performing configuration is also the most energy-efficient in almost all cases, and the exceptions gain less than 10% in energy efficiency (section 1).
- **Used in Perf Sentinel for:** the premise that operation classes differ in cost and the caveat on count-based ratios, [ENERGY.md, what the numbers are not](ENERGY.md#what-the-numbers-are-not), [LIMITATIONS.md, per-operation energy coefficients](LIMITATIONS.md#per-operation-energy-coefficients), [design 05, per-operation energy coefficients](design/05-GREENOPS-AND-CARBON.md#per-operation-energy-coefficients).
- **Does not support:** the SQL verb weights (the paper runs read queries only and compares no SQL verbs), a per-query energy figure, a conclusion on OLTP workloads (the authors say their results do not directly apply).

### Xu et al. 2010

- **Citation:** Z. Xu, Y.-C. Tu, X. Wang, "Exploring power-performance tradeoffs in database systems", IEEE ICDE 2010, pp. 485-496. doi:10.1109/ICDE.2010.5447840
- **Status:** peer-reviewed conference
- **Read:** full text of the [author copy at the University of South Florida](https://cse.usf.edu/~tuy/pub/ICDE10.pdf), a file of June 2009, checked 2026-12.
- **Not read:** the version published by IEEE.
- **Establishes:** The paper tests how much power a relational database server can save when the query optimizer accounts for the power cost of query plans, trading power against performance (abstract). It counts active power only, the idle power of the server left out (section V). Its cost function weighs the estimated power of a plan against its estimated time, and equals energy for one setting only, n = 1 (section IV.B, equation 1).
- **Used in Perf Sentinel for:** [LIMITATIONS.md, per-operation energy coefficients](LIMITATIONS.md#per-operation-energy-coefficients), [design 05, per-operation energy coefficients](design/05-GREENOPS-AND-CARBON.md#per-operation-energy-coefficients).
- **Does not support:** a cost per SQL verb, or an energy per operation (its costs per tuple, per page and per type of scan are powers, on one server, tables III and VI).

### Lella et al. 2024

- **Citation:** H. S. Lella, R. Chattaraj, S. Chimalakonda, M. Kurra, "Towards Comprehending Energy Consumption of Database Management Systems - A Tool and Empirical Study", EASE 2024, pp. 272-281. doi:10.1145/3661167.3661174 (preprint arXiv:2311.08961, "DBJoules").
- **Status:** peer-reviewed conference
- **Read:** full text of the preprint (arXiv v1), checked 2026-12.
- **Not read:** the EASE version.
- **Establishes:** In the preprint, DBJoules estimates CPU energy as TDP x CPU utilization x time, the utilization read with psutil (section III, equation 1), plus RAM energy at 0.375 W per GB of allocated memory (section III, equation 2), and supports Windows only (section V). On MySQL and PostgreSQL, its mean estimates for a SELECT, an INSERT, an UPDATE and a DELETE stay within a factor of 1.42, in an order that changes with the database, the dataset and the machine (table I, our ratios).
- **Used in Perf Sentinel for:** [design 05, per-operation energy coefficients](design/05-GREENOPS-AND-CARBON.md#per-operation-energy-coefficients).
- **Does not support:** a metered cost per SQL verb.

### Sehgal et al. 2010

- **Citation:** P. Sehgal, V. Tarasov, E. Zadok, "Evaluating Performance and Energy in File System Server Workloads", USENIX FAST 2010, pp. 253-266. https://static.usenix.org/events/fast10/tech/full_papers/sehgal.pdf
- **Status:** peer-reviewed conference
- **Read:** full text, checked 2026-12.
- **Establishes:** On the Filebench Web workload, Ext2 peaked at 8,160 operations per second at an average 239 W, while XFS peaked at 70,992 operations per second "with only 29% more power consumption" (section 5.1). The power is that of the whole system, disk included (section 4), read on in-line WattsUP meters (section 3.1). The Ext2 runs scatter, with a standard deviation "as high as 80%" after 30 runs, and with reads only, without the log appends of that workload, XFS lags Ext2 by 11 % (section 5.2). The ranking changes with the workload: with default options, XFS comes last on the file server (section 5.3) and mail server (section 5.4) workloads, and on the database workload the four file systems are equal except Ext2, about 20 % behind XFS (section 5.5). Inverted, the efficiency bars give 4.4 to 31 mJ per operation on the Web workload, 0.17 to 0.73 J on the mail server, 0.54 to 1.1 J on the file server and 1.6 to 1.9 J on the database, with default options and idle power included (our arithmetic, figures 3b, 5b, 4b and 6b), but operations per second are "not comparable across workloads" (section 5.1).
- **Used in Perf Sentinel for:** the argument that energy per operation is dominated by fixed power and the software stack, [design 05, per-operation energy coefficients](design/05-GREENOPS-AND-CARBON.md#per-operation-energy-coefficients), [LIMITATIONS.md, uncertainty](LIMITATIONS.md#uncertainty-bounds-derived-term-by-term).
- **Does not support:** a per-operation energy coefficient.

### Kp et al. 2026

- **Citation:** G. Kp, G. Pierre, R. Rouvoy, "Energy-Efficient Right-Sizing of Kafka-like Message Brokers for IoT Workloads", ACM/SPEC ICPE 2026, pp. 208-217. doi:10.1145/3777884.3797015
- **Status:** peer-reviewed conference
- **Read:** full text of the authors' copy on HAL ([hal-05512966](https://inria.hal.science/hal-05512966v1), CC BY 4.0), pages not numbered, opened in a browser, checked 2026-12.
- **Not read:** the ACM version, whose wording may differ.
- **Establishes:** On bare-metal servers of three generations (HDD, SATA SSD, NVMe), storage technology is "the most critical factor determining broker throughput" (section 1). On three NVMe brokers, the power of Kafka rises with load up to about 20 % of its maximum throughput and then stays relatively stable, while that of Redpanda rises up to about 50 % before it stabilizes (section 3.8, figure 9). The power comes from RAPL through Scaphandre, CPU package and DRAM only, and the authors use it for "comparative trends across configurations, not absolute data center power" (section 3.1). They model the power of a cluster as its number of nodes times the power of a node at full load (section 4.5). They give one check of that model, 369.6 W predicted against 399.4 W measured on six Kafka nodes with SAS SSDs (sections 5 and 5.2). The paper gives no energy per message (whole text).
- **Used in Perf Sentinel for:** why the messaging coefficient asserts nothing, [design 05, per-operation energy coefficients](design/05-GREENOPS-AND-CARBON.md#per-operation-energy-coefficients).
- **Does not support:** a per-publish energy coefficient, the power of a whole node or of its disks.

### Ruch 2025

- **Citation:** J. Ruch, *Towards Greener Software: Measuring Performance and Energy Efficiency of Enterprise Applications*, MSE project thesis, OST Eastern Switzerland University of Applied Sciences, 2025, advisor O. Zimmermann.
- **Status:** thesis
- **Read:** some sections, the [thesis PDF in the OST repository](https://orix.ost.ch/bitstreams/91a83306-b70f-48d8-b77d-057eb3257b08/download), checked 2026-12.
- **Parts read:** the abstract, chapters 1, 5 and 6, and the text of chapter 4 (measurement results).
- **Not read:** chapters 2 and 3 (background, measurement design), the figures and tables of chapter 4, the appendices.
- **Establishes:** Performance and energy consumption of the two Java and Spring Boot applications measured depend strongly on factors such as hardware, operating system and implementation details, while "the relative distribution of energy consumption is comparable across different test environments and enterprise applications" (abstract, p. 3). The gap between the two applications still moves with the machine: the controller of one uses about 15 times the energy of the other's on Windows, and about 6.5 times on Linux (section 4.3.2, p. 80).
- **Used in Perf Sentinel for:** ranking by relative figures rather than absolute wattage, [METHODOLOGY.md, academic grounding](METHODOLOGY.md#academic-grounding).
- **Does not support:** generalization beyond the applications measured.

## Statistics: correlation, rates and proportions

*Used for:* the cross-trace correlator, the Hub statistics and the Hub's detector precision.

### Benjamini, Yekutieli 2001

- **Citation:** Y. Benjamini, D. Yekutieli, "The control of the false discovery rate in multiple testing under dependency", The Annals of Statistics 29(4), pp. 1165-1188, 2001. doi:10.1214/aos/1013699998
- **Status:** peer-reviewed journal
- **Read:** some sections, the authors' copy of the published article, checked 2026-12.
- **Parts read:** the abstract, and sections 1, 2 and 5.
- **Not read:** sections 3 and 4 (applications, proof of Theorem 1.2) and the appendix.
- **Establishes:** When the test statistics are positively regression dependent on the subset of true null hypotheses (PRDS, section 1.3, p. 1168), the Benjamini-Hochberg step-up procedure controls the false discovery rate at (m0/m)·q or less (Theorem 1.2, p. 1168), discrete statistics included (abstract, p. 1165). Run with q divided by the sum of 1/i for i from 1 to m, it controls the rate under any dependence (Theorem 1.3, p. 1169, and section 5, p. 1182).
- **Used in Perf Sentinel for:** `fdr_method = "bh"` and `"by"` of the cross-trace correlator, `stats::q_values` in `detect/correlate_cross/stats.rs`, [04-DETECTION.md, significance test and publication](design/04-DETECTION.md#significance-test-and-publication), [LIMITATIONS.md, cross-trace correlation](LIMITATIONS.md#cross-trace-correlation).
- **Does not support:** a proof that the correlator's coincidence counts are PRDS (pairs that share a source share its count), or a false discovery rate across successive snapshots.

### Brown, Cai, DasGupta 2001

- **Citation:** L. D. Brown, T. T. Cai, A. DasGupta, "Interval Estimation for a Binomial Proportion", Statistical Science 16(2), pp. 101-133, 2001. doi:10.1214/ss/1009213286
- **Status:** peer-reviewed journal
- **Read:** some sections, the published PDF in an archived author copy, checked 2026-12.
- **Parts read:** the abstract (p. 101) and section 5, "Concluding Remarks" (p. 115).
- **Not read:** sections 1 to 4, the appendix, the comments and the rejoinder.
- **Establishes:** For a binomial proportion, the authors recommend the Wilson or the equal-tailed Jeffreys prior interval when n ≤ 40 and the Agresti-Coull interval when n ≥ 40, and they advise against the standard Wald interval, whose performance they find poor (section 5, p. 115).
- **Used in Perf Sentinel for:** the interval around the Hub's observed detector precision, `Wilson.Interval` in the Hub's [`Recaps/Wilson.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/Wilson.cs), [LIMITATIONS.md, what the detector precision claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-the-detector-precision-claims), [ACKNOWLEDGMENTS.md, ack kinds](ACKNOWLEDGMENTS.md#ack-kinds).
- **Does not support:** an interval for the findings nobody acknowledged: the interval treats the counted acks as binomial trials, which a voluntary, self-selected set of acks is not.

### Donges et al. 2016

- **Citation:** J. F. Donges, C.-F. Schleussner, J. F. Siegmund, R. V. Donner, "Event coincidence analysis for quantifying statistical interrelationships between event time series: On the role of flood events as triggers of epidemic outbreaks", The European Physical Journal Special Topics 225(3), pp. 471-487, 2016. doi:10.1140/epjst/e2015-50233-y (preprint arXiv:1508.03534v2).
- **Status:** peer-reviewed journal
- **Read:** full text of arXiv v2, checked 2026-12.
- **Not read:** the journal version.
- **Establishes:** The trigger coincidence rate, the share of B events followed by at least one A event within ΔT (Eq. 4, p. 4), and, when both series are independent and spread uniformly over the window (section 2.3.1, p. 6), a binomial upper tail for the number of coinciding events (Eqs. 18 and 21 for the trigger direction, p. 8). The analytical test assumes many events (Eq. 7, p. 6) and B events typically spaced much more widely than ΔT (Eq. 17, p. 8), and the paper names shared seasonality as a possible cause of significant coincidences between causally unrelated events (section 3, p. 15).
- **Used in Perf Sentinel for:** the trigger rate `confidence` and the coincidence test `stats::eca_test` of the cross-trace correlator in `detect/correlate_cross/stats.rs`, [04-DETECTION.md, significance test and publication](design/04-DETECTION.md#significance-test-and-publication), [LIMITATIONS.md, cross-trace correlation](LIMITATIONS.md#cross-trace-correlation).
- **Does not support:** a closed-form null for bursty streams or for a traffic peak that source and target share (the paper leaves clustered events to Monte Carlo and surrogate tests), the per-stratum form and its edge term, which are Perf Sentinel's own, or the binomial tail where Eq. 17 fails, which rests on Perf Sentinel's own argument.

### Fay 2010

- **Citation:** M. P. Fay, "Two-sided Exact Tests and Matching Confidence Intervals for Discrete Data", The R Journal 2(1), pp. 53-58, 2010. doi:10.32614/RJ-2010-008
- **Status:** peer-reviewed journal
- **Read:** full text of the article on the R Journal site, checked 2026-12.
- **Establishes:** Three two-sided p-values for a discrete statistic, central (twice the smaller tail, capped at 1), minlike and blaker, each with its matching confidence interval (under "Overview of two-sided exact tests", p. 53-54). The central p-value matches the Clopper-Pearson interval (under "Binomial: one-sample", p. 54), so the test and the interval never contradict each other (under "Overview of two-sided exact tests", p. 54). `poisson.test` of R (stats 2.11.0, p. 53) pairs a minlike p-value with a central interval and can contradict itself: for 2 events over 17,877 against 10 over 20,000, the p-value is 0.042 and the 95 % interval runs from 0.024 to 1.050 (under "Poisson: two-sample", p. 55). Given their total, two Poisson counts reduce to a binomial with θ = m1ρ/(m0 + m1ρ), and the inverse relation maps the binomial interval to a rate-ratio interval (under "Poisson: two-sample", equation 1, p. 55).
- **Used in Perf Sentinel for:** the central p-value and the matching interval of `RateRatio.Compare` in the Hub's [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs), [API.md, Recap](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/API.md#recap), [LIMITATIONS.md, what a trend claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-a-trend-claims).
- **Does not support:** the agreement of the p-value and the interval once the Hub widens the interval by `√φ`: the match holds for the exact interval only, so a p-value under 0.05 can sit beside a `flat` trend.

### Gu et al. 2008

- **Citation:** K. Gu, H. K. T. Ng, M. L. Tang, W. R. Schucany, "Testing the Ratio of Two Poisson Rates", Biometrical Journal 50(2), pp. 283-298, 2008. doi:10.1002/bimj.200710403
- **Status:** peer-reviewed journal
- **Read:** full text of the SMU technical report TR356, through its Wayback Machine copy, checked 2026-12.
- **Not read:** the journal version, whose wording and numbering may differ.
- **Establishes:** A Monte Carlo comparison, at α 0.05 and for event rates γ1 from 1 to 60 (section 4, p. 10), of one-sided tests of a rate ratio: asymptotic tests, tests on approximate p-values, the exact conditional test with and without mid-p, and the likelihood ratio test (section 2, p. 4-7). The exact conditional test is conservative for every ratio studied, and the simulated significance levels follow another pattern when γ1 is under about 10 (section 5.1, p. 11). The report finds the variance-stabilizing test W5 the most reliable asymptotic one (section 7, p. 19), and recommends it when ρ, the tested ratio divided by t1/t0, exceeds 1 (section 5.2, p. 14).
- **Used in Perf Sentinel for:** the conservativeness of the Hub's exact test, [LIMITATIONS.md, what a trend claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-a-trend-claims).
- **Does not support:** a minimum count below which the test should not run: the report gives none, and the Hub's floor is derived from the test itself.

### Hämäläinen, Webb 2019

- **Citation:** W. Hämäläinen, G. I. Webb, "A tutorial on statistically sound pattern discovery", Data Mining and Knowledge Discovery 33(2), pp. 325-377, 2019. doi:10.1007/s10618-018-0590-x (preprint arXiv:1709.03904v4).
- **Status:** peer-reviewed journal
- **Read:** some sections, arXiv v4, checked 2026-12.
- **Parts read:** sections 2.2.1 (lift), 6.1 and 6.2 (multiple testing) with table 4, and p. 3 on minimum support.
- **Not read:** the other sections, and the journal version.
- **Establishes:** Lift, P(A, B) / (P(A) P(B)), equals 1 under independence (section 2.2.1, Eq. 3, p. 6), and the tutorial reports rules found by minimum support and minimum confidence, on one benchmark dataset, that are in fact negative dependencies (section 1, p. 3). Benjamini-Hochberg needs independence or certain kinds of positive dependence, Benjamini-Yekutieli needs none (table 4, p. 41) at a cost in power (section 6.2, p. 41).
- **Used in Perf Sentinel for:** `lift` of the cross-trace correlator, [04-DETECTION.md, significance test and publication](design/04-DETECTION.md#significance-test-and-publication).
- **Does not support:** the correlator's lift as a contingency-table ratio: it is the coincidence analogue, observed co-occurrences over the count expected by chance.

### Wilson 1927

- **Citation:** E. B. Wilson, "Probable Inference, the Law of Succession, and Statistical Inference", Journal of the American Statistical Association 22(158), pp. 209-212, 1927. doi:10.1080/01621459.1927.10502953
- **Status:** peer-reviewed journal
- **Read:** full text, the JSTOR scan of pp. 209-212, public domain in the US since 2023, hosted at statisticshowto.com, checked 2026-12. The piece runs under the journal's "NOTES" heading, and whether JASA refereed it in 1927 could not be established.
- **Not read:** the Taylor & Francis version.
- **Establishes:** Solving (p0 − p)² = λ²pq/n for the true rate p (p. 209) gives an interval centred at (p0 + t/2)/(1 + t), with t = λ²/n, pulled toward 1/2 (p. 210). Wilson calls the statement built on this interval "the proper form of probable inference" (p. 210), against the usual one built on p0 ± λσ0 (p. 209). With no successes, the formula of the interval gives the upper bound λ²/(n + λ²) (p. 211). The sentence on that case prints this bound with an extra factor n, which the formula contradicts (p. 211).
- **Used in Perf Sentinel for:** the Wilson score interval around the Hub's observed detector precision, `Wilson.Interval` in the Hub's [`Recaps/Wilson.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/Wilson.cs), [LIMITATIONS.md, what the detector precision claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-the-detector-precision-claims), [ACKNOWLEDGMENTS.md, ack kinds](ACKNOWLEDGMENTS.md#ack-kinds).
- **Does not support:** any coverage property of the interval: the note computes none. Nor binomial trials for overdispersed data: Wilson widens λ when the dispersion is supernormal (p. 212).

### Przyborowski, Wilenski 1940

- **Citation:** J. Przyborowski, H. Wilenski, "Homogeneity of results in testing samples from Poisson series: with an application to testing clover seed for dodder", Biometrika 31(3-4), pp. 313-323, 1940. doi:10.1093/biomet/31.3-4.313
- **Status:** peer-reviewed journal
- **Read:** via Krishnamoorthy and Thomson 2004 (author copy of the published article), [Gu et al. 2008](#gu-et-al-2008) and [Fay 2010](#fay-2010), which describe the test, checked 2026-12. The title, volume, issue and pages were checked on Crossref, which dates the paper 1940 where Gu et al. write 1939.
- **Parts read:** Krishnamoorthy and Thomson 2004 (p. 23-25), Gu et al. 2008 (p. 2 and 7) and Fay 2010 (p. 55), on this test.
- **Not read:** the paper itself, which is not open access.
- **Establishes:** Through the secondary sources only: Krishnamoorthy and Thomson 2004 credit the paper with first proposing the conditional test of two Poisson means (Krishnamoorthy and Thomson 2004, section 1, p. 24), in which one count, given the total of both, is binomial with a success probability set by the two sample sizes and the ratio of the means (Krishnamoorthy and Thomson 2004, section 2, Eq. 2.1, p. 25). Fay 2010 writes the same law with the populations at risk and the ratio of the rates (Fay 2010, under "Poisson: two-sample", p. 55).
- **Used in Perf Sentinel for:** the exact conditional test of the Hub's trends and action confirmation, `RateRatio.Compare` in [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs), [API.md, Recap](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/API.md#recap).

### Spiegelhalter 2005

- **Citation:** D. J. Spiegelhalter, "Handling over-dispersion of performance indicators", Quality and Safety in Health Care 14(5), pp. 347-351, 2005. doi:10.1136/qshc.2005.013755
- **Status:** peer-reviewed journal
- **Read:** full text, the published PDF on PMC (PMC1744077) and its web-only appendix, checked 2026-12.
- **Establishes:** Performance indicators can vary more than chance alone predicts, and ignoring that over-dispersion can classify many institutions as abnormal when they are not (abstract, p. 347). Multiplicative and additive adjustments both give reasonable results, and the additive random-effects one appears to have a stronger conceptual foundation (abstract, p. 347). The multiplicative one inflates the control limits by √φ around a target (figure 4, p. 350, and appendix, equation 3), with φ the mean square of the Pearson residuals (appendix, equation 2). When no set of "in control" institutions can be selected, φ should be estimated with a robust technique, such as winsorised residuals (under "Estimating an over-dispersion factor", p. 349).
- **Used in Perf Sentinel for:** the `√φ` widening of the trend and confirmation interval, a multiplicative (quasi-Poisson) adjustment, `RateRatio.Dispersion` in the Hub's [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs), [LIMITATIONS.md, what a trend claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-a-trend-claims).
- **Does not support:** the Hub's exact procedure, which departs from the paper. The Hub divides the chi-square by the degrees of freedom, with one rate per period, keeps φ at 1 or more, does not winsorise the days, and widens an exact interval around the observed ratio on the log scale. The paper divides by the number of units and widens the control limits around a target. It compares institutions, leaves monitoring over time aside (p. 348), and prefers the additive model (p. 351).

## Detection quality and developer feedback

*Used for:* detection and the Hub's observed detector precision.

### Bessey et al. 2010

- **Citation:** A. Bessey, K. Block, B. Chelf, A. Chou, B. Fulton, S. Hallem, C. Henri-Gros, A. Kamsky, S. McPeak, D. Engler, "A Few Billion Lines of Code Later: Using Static Analysis to Find Bugs in the Real World", Communications of the ACM 53(2), pp. 66-75, 2010. doi:10.1145/1646353.1646374
- **Status:** peer-reviewed journal
- **Read:** full text, the web version on cacm.acm.org for the headings and the published PDF on a coauthor's Stanford page for the page numbers, the code, figures 1 and 2 and the table, checked 2026-12. It runs as a CACM "Contributed Article". CACM's March 2009 editor's letter ([Vardi 2009](https://cacm.acm.org/opinion/yes-it-can-be-done/)) says each submission goes to an associate editor who oversees a scholarly review process, and no review record of this article was seen.
- **Establishes:** Coverity's users label stored error reports as true errors or false positives, and the system is designed to reapply the labels when the same report comes back on a later run (under "Introduction", p. 69). By the authors' account, users label an error they do not understand as false, so a false-positive label can hide a true error (under "False Positives", p. 75). They aim for below 20% false positives on "stable" checkers (under "False Positives", p. 75). The article is a vendor experience report: anecdotes and targets, no measured false-positive rate (whole text).
- **Used in Perf Sentinel for:** the reading of the `false_positive` kind and of the Hub's observed detector precision, with the labelling bias it names, [LIMITATIONS.md, what the detector precision claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-the-detector-precision-claims), [ACKNOWLEDGMENTS.md, ack kinds](ACKNOWLEDGMENTS.md#ack-kinds).
- **Does not support:** the `false_positive` kind as a measure of technical error: by the authors' own account, misunderstood true errors get labeled false positives (Bugs, False Positives). Nor a measured false-positive rate: the article reports none.

### Imtiaz et al. 2019

- **Citation:** N. Imtiaz, B. Murphy, L. Williams, "How Do Developers Act on Static Analysis Alerts? An Empirical Study of Coverity Usage", IEEE ISSRE 2019, pp. 323-333. doi:10.1109/ISSRE.2019.00040
- **Status:** peer-reviewed conference
- **Read:** full text, camera-ready author copy, checked 2026-12.
- **Not read:** the IEEE version.
- **Establishes:** Coverity's triage labels separate "False Positive", an alert wrong through a tool limitation, from "Intentional", a correct alert on code written that way on purpose (section III.A). In five open-source projects, 15.2% to 56.5% of the alerts, depending on the project, were triaged in the Coverity defect database (section III.C and table II).
- **Used in Perf Sentinel for:** the three ack kinds and the split between `false_positive` and `intentional` in the Hub's observed detector precision, [LIMITATIONS.md, what the detector precision claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-the-detector-precision-claims), [ACKNOWLEDGMENTS.md, ack kinds](ACKNOWLEDGMENTS.md#ack-kinds).
- **Does not support:** a precision over all findings: developers triage only part of the alerts, and an alert that disappears is not a fixed one (section III.B).

### Sadowski et al. 2015

- **Citation:** C. Sadowski, J. van Gogh, C. Jaspan, E. Söderberg, C. Winter, "Tricorder: Building a Program Analysis Ecosystem", IEEE/ACM ICSE 2015, pp. 598-608. doi:10.1109/ICSE.2015.76
- **Status:** peer-reviewed conference
- **Read:** full text, the copy hosted by Google Research, checked 2026-12.
- **Not read:** the IEEE version.
- **Establishes:** Tricorder calls an effective false positive any report a user chooses not to take action to resolve, whatever its technical correctness (section III.A). Its not-useful rate per analyzer divides NOT USEFUL clicks by NOT USEFUL, PLEASE FIX and APPLY FIX clicks, so a finding that got none of these three clicks is left out, and a rate of 10% or more puts the analyzer on probation (section IV.E).
- **Used in Perf Sentinel for:** the Hub's observed detector precision, a share among the findings that got a typed ack, `effective_rate` in [API.md, detector precision](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/API.md#detector-precision), [LIMITATIONS.md, what the detector precision claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-the-detector-precision-claims), [ACKNOWLEDGMENTS.md, ack kinds](ACKNOWLEDGMENTS.md#ack-kinds).
- **Does not support:** an interval for the click-based rate: the paper gives none, and the statistically sound sample it mentions concerns the manual check before launch (section IV.C).

## Reference frameworks

*Used for:* the RGESN crosswalk and the equivalences of share cards.

### Arcep, Arcom, ADEME 2024

- **Citation:** Arcep, Arcom, ADEME, *Référentiel général de l'écoconception des services numériques* (RGESN), version 2024. https://www.arcep.fr/uploads/tx_gspublication/referentiel_general_ecoconception_des_services_numeriques_version_2024.pdf
- **Status:** institutional guidance
- **Read:** some sections, the French PDF on arcep.fr, checked 2026-12.
- **Parts read:** p. 2 to 14 (introduction, criteria), and practice sheets 2.6, 3.2, 4.9, 4.10, 6.1, 6.5, 7.1 and 8.10.
- **Not read:** the practice sheets of the other 70 criteria.
- **Establishes:** 78 eco-design criteria (p. 5) in 9 families (p. 14), in a document that calls itself non-binding (p. 2) and makes a published eco-design declaration a prerequisite for claiming its application (p. 7). Among them are a design review and a code review that aim to reduce environmental impact (practice sheet 2.6, p. 44), an architecture that adapts resources to demand (practice sheet 3.2, p. 52), limited server requests during user input (practice sheet 4.9, p. 71), form input validated on the user's device (practice sheet 4.10, p. 72), a weight and request budget per screen (practice sheet 6.1, p. 93), no loading of unused resources (practice sheet 6.5, p. 98), a server cache for the most-used data (practice sheet 7.1, p. 102), and asynchronous computation and transfers, when they can wait, moved away from electricity and infrastructure peaks (practice sheet 8.10, p. 120).
- **Used in Perf Sentinel for:** the detector-to-criteria crosswalk `FindingType::rgesn_criteria()` in `detect/mod.rs`, [METHODOLOGY.md, RGESN 2024 crosswalk](METHODOLOGY.md#rgesn-2024-crosswalk), [SCHEMA.md](SCHEMA.md).
- **Does not support:** a compliance claim (the crosswalk is interpretive, as the docs say).

### ADEME 2025

- **Citation:** ADEME, Base Carbone, version V23.6 (3 July 2025), Licence Ouverte 2.0, rows 43256, 43791, 20682 and 27013. https://data.ademe.fr/datasets/base-carboner
- **Status:** dataset
- **Read:** via `scripts/refresh-equivalences.py`, which validates the rows it reads, checked 2026-12.
- **Parts read:** name, total, unit, status, location and validity of rows 43256, 43791, 20682 and 27013, and the dataset version.
- **Not read:** the other rows and fields, and the documentation of the Base Carbone.
- **Establishes:** Emission factors for mainland France, one per row read: the TGV (2022), a car of average engine type, a meal and a smartphone of over 5.5 inches (field `Total_poste_non_décomposé`, in the unit of field `Unité_français`).
- **Used in Perf Sentinel for:** the French equivalences of share cards (`score/equivalence_data.rs`, `BASE_CARBONE_VINTAGE`), [SHARE-CARD.md, equivalences](SHARE-CARD.md#equivalences).

### DESNZ 2026

- **Citation:** UK Department for Energy Security and Net Zero, *Greenhouse gas conversion factors for company reporting*, 2026, version 1.2, Open Government Licence v3.0. https://www.gov.uk/government/collections/government-conversion-factors-for-company-reporting
- **Status:** dataset
- **Read:** via `scripts/refresh-equivalences.py`, on the flat-format XLSX file, checked 2026-12.
- **Parts read:** the name, unit and 2026 factor of four rows: national rail and average car, each with its well-to-tank row.
- **Not read:** the other rows of the file, and the other documents of the publication.
- **Establishes:** UK conversion factors, each with its well-to-tank part, for national rail travel per passenger-km (column `GHG Conversion Factor 2026`, rows `25_315_3147_11_1` and `26_911_3147_11_1`) and for an average car per km (same column, rows `4_301_3074_4_1` and `26_904_3074_4_1`).
- **Used in Perf Sentinel for:** the UK equivalences of share cards (`score/equivalence_data.rs`, `DESNZ_VINTAGE`), [SHARE-CARD.md, equivalences](SHARE-CARD.md#equivalences).

### EPA 2024

- **Citation:** U.S. Environmental Protection Agency, *Greenhouse Gas Equivalencies Calculator*, calculations and references, October 2024 revision, public domain. https://www.epa.gov/energy/greenhouse-gas-equivalencies-calculator-calculations-and-references
- **Status:** dataset
- **Read:** via `scripts/refresh-equivalences.py`, on the calculations and references page, checked 2026-12. That page does not name its revision. October 2024 comes from the calculator's [revision history](https://www.epa.gov/energy/greenhouse-gas-equivalencies-calculator-revision-history), whose latest entry changes this factor to the value read.
- **Parts read:** the section on miles driven by a gasoline-powered vehicle, and the latest entry of the revision history.
- **Not read:** the other equivalencies of the page.
- **Establishes:** The CO2e per mile driven by an average U.S. gasoline-powered passenger vehicle (under "Miles driven by the average gasoline-powered passenger vehicle").
- **Used in Perf Sentinel for:** the U.S. equivalences of share cards (`score/equivalence_data.rs`, `EPA_VINTAGE`), [SHARE-CARD.md, equivalences](SHARE-CARD.md#equivalences).

<a id="judgement-factors"></a>

## Figures

Every figure of the engine, with its value and the entries it rests on. A `judgement` row is Perf Sentinel's own choice: a source may inform a judgement, it does not set its value. A `sourced` row takes its value from the entries it rests on.

- **Shown** is the value as the docs write it. **Machine** is the exact value in the code's own unit, one per constant in the order of **Ident**, a factor written `(low, high)`, and `—` when the row has no single value.
- **Term** places the figure in the estimate (`E`, `I`, `PUE`, `M`, `network`) or outside it (`detection`, `model`).
- **Rests on** lists the entries that ground the figure. **Not supported by** lists the entries whose "Does not support" line applies to it. A figure can rest on no entry and still have entries that do not support it.
- **CI** reads `checked` when `scripts/check_sources_registry.py` reads each constant in its Rust file and compares it with **Machine**. It reads `not checked by CI` for a form the script cannot read: a `match` arm, a struct default, a string, a table row, a file of the Hub or the formula.

| Shown | Machine | Ident | File | Term | Kind | Why | Rests on | Not supported by | CI |
|---|---|---|---|---|---|---|---|---|---|
| ×/÷10 | 10 | `K_E_IO_PROXY` | `score/uncertainty.rs` | E | judgement | No study validates a per-operation energy coefficient. Informed by [Moawad et al. 2026](#moawad-et-al-2026) and [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026). The low side does not cover every case: in the OpenTelemetry Demo of [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026), CPU energy comes to about 27 mJ per user request, under a tenth of the 0.36 J this proxy gives one operation. File system operations, another kind, took from 4 mJ to 1.9 J each depending on the workload ([Sehgal et al. 2010](#sehgal-et-al-2010)). | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026) | [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026), [Sehgal et al. 2010](#sehgal-et-al-2010) | checked |
| ×/÷2 | 2 | `K_E_IO_PROXY_CALIBRATED` | `score/uncertainty.rs` | E | judgement | The calibration measurement plus its extrapolation to current traffic, no source. | — | — | checked |
| low ÷1.5, high ×3.5 | (1.5, 3.5) | `K_E_RAPL` | `score/uncertainty.rs` | E | judgement | No study gives this factor. The low side, the error of RAPL within its own scope, is informed by [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Jay et al. 2023](#jay-et-al-2023), [McCullough et al. 2011](#mccullough-et-al-2011), with the AMD caveat from [Schöne et al. 2021](#schöne-et-al-2021) and the EPYC 7H12 of [Pasianotto et al. 2026](#pasianotto-et-al-2026) that reads RAPL above its BMC. The high side combines that error with the RAPL-to-wall gap of [Guan et al. 2023](#guan-et-al-2023), ×3.3, against 1.5 to 1.9 in [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025) and 1.3 to 2.4 in [Pasianotto et al. 2026](#pasianotto-et-al-2026): `exp(sqrt((ln 1.5)² + (ln 3.3)²))` ≈ 3.5. It leaves out two unusual nodes with larger gaps, from ×2.0 at full load to ×8.0 at rest with the fans at full speed ([Hackenberg et al. 2015](#hackenberg-et-al-2015)), and ×5.2 to ×7.0 with eight idle GPUs ([Jay et al. 2023](#jay-et-al-2023)). It also leaves out about ×5 on a workstation near rest, for the package alone, which Kepler reads by default ([Khan et al. 2018](#khan-et-al-2018)). | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Jay et al. 2023](#jay-et-al-2023), [McCullough et al. 2011](#mccullough-et-al-2011), [Schöne et al. 2021](#schöne-et-al-2021), [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | [Hackenberg et al. 2015](#hackenberg-et-al-2015), [Jay et al. 2023](#jay-et-al-2023), [Schöne et al. 2021](#schöne-et-al-2021), [Raffin et al. 2025](#raffin-et-al-2025), [Pijnacker et al. 2025](#pijnacker-et-al-2025), [Manoledaki, Choochotkaew 2026](#manoledaki-choochotkaew-2026), [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | checked |
| ×/÷1.5 | 1.5 | `K_E_REDFISH_BMC` | `score/uncertainty.rs` | E | judgement | Chassis-level reading. [Khan et al. 2018](#khan-et-al-2018) finds IPMI readings imprecise machine by machine, without giving this factor. | [Khan et al. 2018](#khan-et-al-2018) | [Khan et al. 2018](#khan-et-al-2018) | checked |
| ×/÷2 | 2; (2, 2) | `K_E_CLOUD_SPECPOWER`, `HOST_MODELED` | `score/uncertainty.rs` | E | judgement | No accuracy figure exists for cloud SPECpower. Informed by [Moawad et al. 2026](#moawad-et-al-2026) and [McCullough et al. 2011](#mccullough-et-al-2011). The high side does not cover every case: on the c5 of [Davy 2021](#davy-2021), CPU and memory alone, read by RAPL, draw ×2.8 the embedded table's figure at rest, ×2.1 at 20 % load and ×1.2 at full load in a CPU load test, and the rest of the server comes on top. It is one company article with short tests, so the factor keeps its value, and on such an instance at low load the real power can sit above the high bound. | [Moawad et al. 2026](#moawad-et-al-2026), [McCullough et al. 2011](#mccullough-et-al-2011) | [McCullough et al. 2011](#mccullough-et-al-2011), [SPECpower_ssj2008 results](#specpower_ssj2008-results), [Cloud Carbon Footprint 2026](#cloud-carbon-footprint-2026), [Etsy 2020](#etsy-2020), [Davy 2021](#davy-2021) | checked |
| 1.5 | 1.5 | `GENERIC_PUE` | `score/carbon.rs` | PUE | sourced | The weighted average PUE of the Uptime Institute survey, 1.54 in 2025, rounded to one decimal. | [Uptime Institute 2025](#uptime-institute-2025) | — | checked |
| AWS 1.15, GCP 1.09, Azure 1.17, OVHcloud 1.24, Scaleway 1.375, `Outscale` and `Generic` take `GENERIC_PUE` | 1.15; 1.09; 1.17; 1.24; 1.375 | `Provider::pue` | `score/carbon.rs` | PUE | sourced | The average PUE each provider publishes for its own fleet: AWS for 2024, Google over twelve months, Microsoft and OVHcloud for FY25, Scaleway for 2024. Scaleway does not say how its average is made: the plain mean of its table is 1.395, the mean weighted by electricity about 1.29 to 1.30. One value serves every region of a provider. | [AWS 2024](#aws-2024), [Google 2026](#google-2026), [Microsoft 2025](#microsoft-2025), [OVHcloud 2025](#ovhcloud-2025), [Scaleway 2025](#scaleway-2025) | — | not checked by CI |
| ×/÷1.05 | 1.05 | `K_PUE_PROVIDER` | `score/uncertainty.rs` | PUE | judgement | The campus spread of [Google 2026](#google-2026), extended to every provider by analogy. The other providers' own figures spread more: ÷1.07 to ×1.27 around 1.15 across AWS Regions in 2024 ([AWS 2024](#aws-2024)), ×1.09 in Asia Pacific for Microsoft ([Microsoft 2025](#microsoft-2025)), ×1.10 at one OVHcloud site ([OVHcloud 2025](#ovhcloud-2025)), ÷1.11 to ×1.09 at Scaleway ([Scaleway 2025](#scaleway-2025)). Of these 44 regions and sites, the factor covers 25. | [Google 2026](#google-2026) | [Google 2026](#google-2026) | checked |
| ×/÷1.3 | 1.3 | `K_PUE_GENERIC` | `score/uncertainty.rs` | PUE | judgement | [Uptime Institute 2024](#uptime-institute-2024) publishes means only, no dispersion. [Uptime Institute 2025](#uptime-institute-2025) gives one point of it: 15 % of respondents report 1.3 or better, about ×/÷1.3 for a log-normal spread around 1.5. No source gives the high side. | [Uptime Institute 2024](#uptime-institute-2024), [Uptime Institute 2025](#uptime-institute-2025) | [Uptime Institute 2024](#uptime-institute-2024) | checked |
| ×/÷1.2 | 1.2 | `K_I_REAL_TIME` | `score/uncertainty.rs` | I | judgement | Informed by [Tranberg et al. 2019](#tranberg-et-al-2019): in the three European grids whose feed can count production only (ES, FI, FR), annual production and consumption averages differ by 10 % or less in 2017. [Fingrid open data](#fingrid-open-data) gives more for Finland in other years, up to ×1.25 in 2021, which the factor does not cover. A live value also drops the annual-to-hourly gap of [Miller et al. 2022](#miller-et-al-2022). Neither covers hourly gaps between production and consumption, grids outside Europe, or the life cycle that the operator feeds leave out. | [Miller et al. 2022](#miller-et-al-2022), [Tranberg et al. 2019](#tranberg-et-al-2019) | — | checked |
| ×/÷1.35 | 1.35 | `K_I_HOURLY_PROFILE` | `score/uncertainty.rs` | I | judgement | [Miller et al. 2022](#miller-et-al-2022) applied to average daily profiles by analogy, without covering the two hydro-only grids left out of its figure 2. | [Miller et al. 2022](#miller-et-al-2022) | [Miller et al. 2022](#miller-et-al-2022) | checked |
| ×/÷1.5 | 1.5 | `K_I_ANNUAL_TABLE` | `score/uncertainty.rs` | I | judgement | Informed by [Miller et al. 2022](#miller-et-al-2022) and [Tranberg et al. 2019](#tranberg-et-al-2019), without covering Tranberg's x1.8, nor the two hydro-only grids left out of figure 2 of Miller et al., where the annual average gives up to x2.8 the hourly inventory. | [Miller et al. 2022](#miller-et-al-2022), [Tranberg et al. 2019](#tranberg-et-al-2019) | [Tranberg et al. 2019](#tranberg-et-al-2019) | checked |
| `ember-2025` | ember-2025 | `CARBON_TABLE_VINTAGE` | `score/carbon_data.rs` | I | sourced | The nationally gridded rows of the annual table carry Ember's generation-based intensity, latest year per country. | [Ember 2025](#ember-2025) | [Ember 2025](#ember-2025) | not checked by CI |
| ×/÷3 | 3 | `K_EMBODIED` | `score/uncertainty.rs` | M | judgement | Informed by the [Boavizta](#boavizta) configuration envelope, x0.40 to x3.16, without covering its top, and equal to the minimal factor that [GHG Protocol 2011](#ghg-protocol-2011) suggests for infrastructure. It covers the server, not the request rate. No source exists for the allocation per request. | [Boavizta](#boavizta), [GHG Protocol 2011](#ghg-protocol-2011) | [Boavizta](#boavizta) | checked |
| ×/÷30 | 30 | `K_EMBODIED_DEFAULT_RATE` | `score/uncertainty.rs` | M | judgement | Informed by [Published request rates 2010-2026](#published-request-rates-2010-2026), a convenience sample. Combined with `K_EMBODIED` when the coefficient is the default one, about ×/÷36. | — | [Published request rates 2010-2026](#published-request-rates-2010-2026) | checked |
| low ÷1.5, high ×3.5 | (1.5, 3.5) | `HOST_MEASURED` | `score/uncertainty.rs` | E | judgement | An Alumet host figure is a RAPL reading, so it takes `K_E_RAPL`, see that row. | [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | [Raffin et al. 2025](#raffin-et-al-2025), [Guan et al. 2023](#guan-et-al-2023), [HM Green IT Lab jss2025](#hm-green-it-lab-jss2025), [Pasianotto et al. 2026](#pasianotto-et-al-2026) | checked |
| low ÷2, high ×1 | (2, 1) | `HOST_DECLARED` | `score/uncertainty.rs` | E | judgement | No source. | — | — | checked |
| 1e-7 kWh per operation | 1e-7 kWh | `ENERGY_PER_IO_OP_KWH` | `score/carbon.rs` | E | judgement | An order-of-magnitude approximation, not a measured value. Its bound is `K_E_IO_PROXY`. | — | [Moawad et al. 2026](#moawad-et-al-2026), [Perdigão Batista et al. 2026](#perdigão-batista-et-al-2026), [Sehgal et al. 2010](#sehgal-et-al-2010) | checked |
| SELECT 0.5, INSERT 1.5, UPDATE 1.5, DELETE 1.2, other 1.0 | 0.5; 1.5; 1.5; 1.2; 1.0 | `SQL_SELECT_COEFF`, `SQL_INSERT_COEFF`, `SQL_UPDATE_COEFF`, `SQL_DELETE_COEFF`, `SQL_OTHER_COEFF` | `score/carbon.rs` | E | judgement | "A heuristic, not benchmark measurements". No source measures a cost per SQL verb, and the only estimates per verb of this registry, those of [Lella et al. 2024](#lella-et-al-2024), follow the order of these weights in one case of eight only (MySQL and PostgreSQL). | — | [Tsirogiannis et al. 2010](#tsirogiannis-et-al-2010), [Xu et al. 2010](#xu-et-al-2010), [Lella et al. 2024](#lella-et-al-2024) | checked |
| HTTP below 10 KB 0.8, 10 KB to 1 MB 1.2, above 1 MB 2.0 | 0.8; 1.2; 2.0; 10240; 1048576 | `HTTP_SMALL_COEFF`, `HTTP_MEDIUM_COEFF`, `HTTP_LARGE_COEFF`, `HTTP_SMALL_THRESHOLD`, `HTTP_LARGE_THRESHOLD` | `score/carbon.rs` | E | judgement | Same heuristic as the SQL weights. | — | — | checked |
| messaging 1.0 | 1 | `energy_coefficient::Messaging` | `score/carbon.rs` | E | judgement | Unweighted on purpose: the coefficient asserts nothing. | — | [Kp et al. 2026](#kp-et-al-2026) | not checked by CI |
| 0.04 kWh/GB | 4e-11 kWh/B | `DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH` | `score/carbon.rs` | network | judgement | A conservative value chosen inside the sourced 0.001 to 0.059 kWh/GB range. | — | [Mytton et al. 2024](#mytton-et-al-2024) | checked |
| 0.001 kWh/GB | 1e-12 kWh/B | `NETWORK_ENERGY_PER_BYTE_KWH_LOW` | `score/carbon.rs` | network | sourced | The network coefficient of Cloud Carbon Footprint, applied per gigabyte. | [Cloud Carbon Footprint 2026](#cloud-carbon-footprint-2026) | [Mytton et al. 2024](#mytton-et-al-2024) | checked |
| 0.059 kWh/GB | 5.9e-11 kWh/B | `NETWORK_ENERGY_PER_BYTE_KWH_HIGH` | `score/carbon.rs` | network | sourced | The operational network intensity of the Sustainable Web Design model v4, a world average over whole networks, access networks included. We take it as the high end for server traffic between regions, which crosses no access network. It is not a ceiling: two operators reported more, 0.07 kWh/GB in 2020 and 0.3 in 2019 ([Mytton et al. 2024](#mytton-et-al-2024)). | [Sustainable Web Design v4](#sustainable-web-design-v4) | [Sustainable Web Design v4](#sustainable-web-design-v4), [Mytton et al. 2024](#mytton-et-al-2024) | checked |
| low ÷40, high ×1.475 | (40, 1.475) | `FACTOR_TABLE` `transport` | `score/uncertainty.rs` | network | sourced | The bracket around the 0.04 kWh/GB default: 0.04 over the 0.001 kWh/GB of Cloud Carbon Footprint below, the 0.059 kWh/GB of Sustainable Web Design v4 over 0.04 above. It frames server traffic between regions, not a call that crosses a mobile network. | [Cloud Carbon Footprint 2026](#cloud-carbon-footprint-2026), [Sustainable Web Design v4](#sustainable-web-design-v4) | [Mytton et al. 2024](#mytton-et-al-2024), [Sustainable Web Design v4](#sustainable-web-design-v4) | not checked by CI |
| 0.001 gCO2 per request | 0.001 gCO2 | `DEFAULT_EMBODIED_CARBON_PER_REQUEST_GCO2` | `score/carbon.rs` | M | judgement | Derived from an assumed server footprint, lifetime and request rate. The allocation per request has no source. | — | [Boavizta](#boavizta) | checked |
| 0.02 W/GB idle, 0.05 W/GB max | 0.02; 0.05 W/GB | `DRAM_PREMIUM_W_PER_GB_IDLE`, `DRAM_PREMIUM_W_PER_GB_MAX` | `score/cloud_energy/table.rs` | E | judgement | DRAM premium of the memory-optimized families. No published source giving these per-GB figures was found, and Cloud Carbon Footprint publishes no memory-class premium. | — | [Cloud Carbon Footprint coefficients 2026](#cloud-carbon-footprint-coefficients-2026) | checked |
| 24 hourly values each, in gCO2/kWh: `ca-central-1` 12 to 14, `ap-northeast-1` 430 to 485, `ap-southeast-1` 472.7 to 511.7, `ap-south-1` 629.8 to 702.7, `sa-east-1` 83.6 to 105.3 | — | `FLAT_YEAR_PROFILES` | `score/carbon_profiles.rs` | I | judgement | Hourly shapes estimated by hand, no traceable publication or derivation. The `ca-central-1` and `sa-east-1` levels come from `MANUAL_CARBON_ROWS` in `score/carbon.rs`. | — | — | not checked by CI |
| `n_plus_one_threshold` 5, `window_duration_ms` 500, `slow_query_threshold_ms` 500, `slow_query_min_occurrences` 3, `slow_query_window_minutes` 15, `max_fanout` 20, `chatty_service_min_calls` 15, `pool_saturation_concurrent_threshold` 10, `serialized_min_sequential` 3 | — | `DetectionConfig::default` | `config/mod.rs` | detection | judgement | "Thresholds are judgements" ([design 04](design/04-DETECTION.md#thresholds-are-judgements)). | — | — | not checked by CI |
| `n_plus_one_sql_critical_max` 0, `n_plus_one_http_warning_max` 3, `n_plus_one_messaging_warning_max` 3, `io_waste_ratio_max` 0.30 | — | `ThresholdsConfig::default` | `config/mod.rs` | detection | judgement | Quality gate defaults, no source. | — | — | not checked by CI |
| coefficient of variation 0.5 | 0.5 | `DEFAULT_MIN_CV` | `detect/sanitizer_aware.rs` | detection | judgement | Set from the asymmetry of harms and one lab case, no source. | — | — | checked |
| 0.75 and 0.80 | 0.75; 0.80 | `MIN_PERIOD_COVERAGE_FOR_OFFICIAL`, `LOW_TEMPORAL_COVERAGE_WARN_THRESHOLD` | `report/periodic/validator.rs` | model | judgement | Coverage required for an official disclosure, and an informational warning. No source. | — | — | checked |
| 2 and 10 | 2; 10 | `DISCLOSURE_N_PLUS_ONE_THRESHOLD`, `CRITICAL_OCCURRENCE_THRESHOLD` | `detect/n_plus_one.rs` | detection | judgement | The most sensitive defensible threshold for disclosure, and the critical severity threshold. No source. | — | — | checked |
| `window_ms` 600000, `lag_threshold_ms` 5000, `min_co_occurrences` 5, `min_confidence` 0, `fdr_alpha` 0.05, `fdr_method` `bh`, `max_tracked_pairs` 10000, `ingest_skew_ms` 60000 | — | `CorrelationConfig::default` | `detect/correlate_cross.rs` | detection | judgement | Cross-trace correlator defaults, no source. | — | — | not checked by CI |
| 30000 ms and 200 sources | 30000; 200 | `STRATUM_MS`, `EXACT_MAX_SOURCES` | `detect/correlate_cross/stats.rs` | detection | judgement | The 30 s stratum width keeps a burst inside one stratum from inflating the expectation of the whole window. The exact dynamic programme runs up to 200 sources, a normal approximation with continuity correction takes over beyond. | — | — | checked |
| 1000 operations, 10 and 0.1 | 1000; 10; 0.1 | `MIN_CALIBRATION_OPS`, `MAX_PLAUSIBLE_FACTOR`, `MIN_PLAUSIBLE_FACTOR` | `calibrate.rs` | E | judgement | "A judgement threshold, not a statistical bound". | — | — | checked |
| IIS 2, 5, 10 and waste ratio 0.10, 0.30, 0.50 | 2; 5; 10; 0.10; 0.30; 0.50 | `IIS_MODERATE`, `IIS_HIGH`, `IIS_CRITICAL`, `WASTE_RATIO_MODERATE`, `WASTE_RATIO_HIGH`, `WASTE_RATIO_CRITICAL` | `report/interpret.rs` | detection | judgement | Interpretation bands, "heuristic, not empirical". IIS 5 equals `n_plus_one_threshold` and IIS 10 `CRITICAL_OCCURRENCE_THRESHOLD` by choice, waste 0.30 equals `io_waste_ratio_max`. | — | — | checked |
| ratios 3 and 1.5, saturation 0.9, 2 earlier incidents, share 0.5, factor 2 | — | `HighIntensityRatio`, `MediumIntensityRatio`, `SaturationBoost`, `RecurrenceMinEarlier`, `RecurrenceHighShare`, `RecurrenceHighFactor` | Hub, [`Links/IncidentLinkRules.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Links/IncidentLinkRules.cs) | detection | judgement | Incident link rules of the Hub, no source. | — | — | not checked by CI |
| 5 typed acks | 5 | `DetectorPrecision.MinTypedAcks` | Hub, [`Recaps/DetectorPrecision.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/DetectorPrecision.cs) | detection | judgement | Typed acks a detector needs before the Hub shows its observed precision, [LIMITATIONS.md, what the detector precision claims](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LIMITATIONS.md#what-the-detector-precision-claims). A spec choice, no source. | — | — | not checked by CI |
| 7 days before the done day | 7 | `ActionConfirmation.PreDays` | Hub, [`Recaps/ActionConfirmation.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/ActionConfirmation.cs) | detection | judgement | The sealed days a done action's confirmation compares the days after it with, no source. | — | — | not checked by CI |
| 95 % interval, α 0.05 | 0.05 | `RateRatio.Compare` `alpha` | Hub, [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) | detection | judgement | The risk of the trend and confirmation test, the default both callers keep: a trend reads up or down only when the 95 % interval of the rate ratio lies wholly above or under 1, and a done action confirms only when its upper end is under 1. A conventional level, no source sets it. | — | — | not checked by CI |
| n ≥ ⌈ln(α/2) / ln(max(θ0, 1−θ0))⌉, 6 at equal exposures | — | `RateRatio.EnoughData` | Hub, [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) | detection | judgement | The smallest total of detections for which the heavier side of the split can reach α in the central test: below it no split can read up or down, and the trend reads `not_enough_data`. Derived from the central p-value of [Fay 2010](#fay-2010), applied to trends only. | [Fay 2010](#fay-2010) | [Gu et al. 2008](#gu-et-al-2008) | not checked by CI |
| interval widened ×/÷√φ on the log scale around the observed ratio, φ ≥ 1 | — | `RateRatio.Dispersion`, `RateRatio.Widen` | Hub, [`Recaps/RateRatio.cs`](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/PerfSentinelHub/Recaps/RateRatio.cs) | detection | judgement | Quasi-Poisson dispersion: φ is Pearson's chi-square of the daily counts against each period's own rate, per degree of freedom, never below 1, so the interval only widens and the p-value stays the exact one. A multiplicative adjustment of the kind [Spiegelhalter 2005](#spiegelhalter-2005) finds feasible. The `√φ` factor and the Pearson residuals are in the paper. The division by the degrees of freedom, the floor at 1, the absence of winsorising and the log scale around the observed ratio are the Hub's own. | [Spiegelhalter 2005](#spiegelhalter-2005) | [Spiegelhalter 2005](#spiegelhalter-2005) | not checked by CI |
| carbon = E × PUE × I + M | — | `carbon formula` | `score/carbon.rs` | model | sourced | The SCI frame of the Green Software Foundation: operational emissions, here energy times PUE times grid intensity, plus embodied emissions M. | [Green Software Foundation 2024](#green-software-foundation-2024) | — | not checked by CI |
| 95 % interval, value ÷ k to value × k, k = GSD² | ghg_lognormal_bounds_v3 | `UNCERTAINTY_MODEL` | `score/uncertainty.rs` | model | sourced | The log-normal convention of the GHG Protocol uncertainty guidance: its approximate 95 % geometric interval runs from the mean ÷ GSD² to the mean × GSD², and its equation for independent inputs gives the combination inside a term. Adding the bounds between terms is Perf Sentinel's own rule. | [GHG Protocol 2011](#ghg-protocol-2011) | [GHG Protocol 2011](#ghg-protocol-2011) | not checked by CI |

File paths of the engine are relative to `crates/sentinel-core/src/`.

## Corrections

Errors in Perf Sentinel's citations or figures, found and corrected.

| Date or version | What was published | What is corrected | Commit or version |
|---|---|---|---|
| 0.8.7 (2026-06-10) | A database-energy citation to a VLDB 2010 paper that does not exist | Replaced by the real paper, [Xu et al. 2010](#xu-et-al-2010), ICDE 2010 | `5aeb5124` |
| 0.8.7 (2026-06-10) | The 0.04 kWh/GB default presented as the midpoint of a range attributed to Mytton et al. 2024 and the Sustainable Web Design model, a range the paper does not contain | The default is now a conservative value below the Sustainable Web Design v4 figure of 0.059 kWh/GB | `38048510` |
| 0.8.7 (2026-06-10) | A misquoted Shift Project network intensity | The misquoted value was withdrawn. The Shift Project figures that replaced it could not be verified and are removed from the docs | `38048510` |
| 0.8.7 (2026-06-10) | `GENERIC_PUE` at 1.2 | 1.5, the Uptime Institute survey weighted average | `5861e648` |
| 0.8.7 | A Germany hourly profile frozen at its 2022 level (about 431 gCO2eq/kWh) | Rescaled to the Electricity Maps 2024 level (about 341) | CHANGELOG 0.8.7 |
| 0.8.7 | Table rows Paris 56, São Paulo 62, Belgium 187 gCO2eq/kWh | Paris 41, São Paulo 96, Belgium 165 | CHANGELOG 0.8.7 |
| v0.25.5 (2026-10-02) | The I/O proxy labelled "~0.1 µWh per I/O op", wrong by a factor of 1000 | "~0.1 mWh" | `079469c5` |
| v0.50.1 (2026-11-26) | SQL verb weights presented as derived from database-server benchmarks | "A heuristic, not benchmark measurements", and Tsirogiannis et al. 2010 no longer said to ground the verb weights | `0e6d0a15` |
| v0.50.1 (2026-11-26) | A sampling of Alumet said to be "measurably less error-prone", attributed to Raffin et al. | Withdrawn: the paper does not compare Alumet with Scaphandre. The citation now gives the TPDS 2025 DOI | `0e6d0a15` |
| v0.50.1 (2026-11-26) | "RAPL captures roughly half to two thirds of the wall-plug power" | Replaced by the single WattScope data point, 30 to 40 % on one server | `0e6d0a15` |
| v0.50.1 (2026-11-26) | DBJoules cited under its preprint title | Its EASE 2024 title and DOI | `0e6d0a15` |
| 2026-05-05 | Release notes credited Tsirogiannis et al. with verb-level coefficients and quoted an inter-operation variance for DBJoules | Removed from docs and code. The wording survives in an old CHANGELOG.md entry | `498929b2` |
| v0.50.2 (2026-12-03), then 0.51.0 | Khan et al. 2018 cited for a "reliable energy source", its 1.7 to 4.3 % read as the accuracy of RAPL | Scope stated: the figure is the error of a regression against IPMI power, and r = 0.99 comes from one workstation | `48442eda`, then `6ca35c92` |
| 0.51.0 (2026-12-06) | A fixed x2 bracket around every carbon figure | Bounds derived term by term | `5054561b` |
| 2026-12-16 | Package-only RAPL readers (Kepler active power, Alumet, Scaphandre) said to leave the node's idle power out, their avoidable share close to the marginal one | They leave out the package energy of idle CPU time, each busy second carries a slice of the package's idle power, and the share sits below the marginal saving at low load and above it at high load | `09d17365` |
| 2026-12-28 | Hackenberg et al. 2015 said to fit AC power with R > 0.9998 | The paper gives R² > 0.9998 (section IV, footnote 2) | `242078ae` |
| 2026-12-28 | Khan et al. 2018 cited as if RAPL gave "accurate enough results" without reserve | The authors write that RAPL can give them (section 8, p. 9:22) | `e5859d9f` |
| 2026-12-28 | Raffin and Trystram 2025 said not to re-measure RAPL against a wattmeter | They do not assess its accuracy again, but they use a wattmeter on laptops to find what the psys domain covers | `242078ae` |
| 2026-12-28 | Pijnacker et al. 2025 said to judge Kepler's per-container errors "fundamental", and to configure Kepler with the iDRAC readings "as ground truth" | They write that the errors "appear to be fundamental", and Kepler took its platform power from the same iDRAC that serves as the reference | `242078ae`, then `e5859d9f` |
| 2026-12-28 | The two experiments of the CNCF post on Kepler said to be run by contributors from organizations involved in the project | The post says that contributors to the project led them, from CERN and Red Hat, and nothing on the role of these organizations | `242078ae` |
| 2026-12-28 | The 10 to 14 % error of McCullough et al. 2011 given for subsystem models in general, and its full-system models called "calibrated" | It is the error on multicore benchmarks. On a single core, the CPU models err by 2 to 6 %. The full-system models are trained and tested on two halves of the same benchmark data (section 5.2) | `242078ae`, then `e5859d9f` |
| 2026-12-28 | Standard deviations of 10 to 16 points for the package error in Moawad et al. 2026, with no word on the calibration | 11 to 16 points (10.56 to 16.12 in table 2), for models calibrated with the Kubernetes services running. With these services stopped, the models underestimate by 21 to 40 % (table 5) | `242078ae`, then `e5859d9f` |
| 2026-12-28 | ×3.3 (Guan et al. 2023) called the largest RAPL-to-wall gap observed, in the reasons for `K_E_RAPL` | Three sources give more: up to ×8.0 (Hackenberg et al. 2015) and ×7.0 (Jay et al. 2023) on two unusual nodes, and about ×5 for the package alone on a workstation near rest (Khan et al. 2018). The factor leaves them out. Its value does not change | `0f9edc2c`, then `363cf17d` |
| 2026-12-28 | Fieni et al. 2020 cited as if SmartWatts estimated power with "less than 3.5 % of error on average" without reserve | The authors write that it "can ensure" such estimations (section I, p. 1) | `7497ed19` |
| 2026-12-28 | Shen et al. 2013 said to account for the power of requests with errors of at most 11 % against a wattmeter on the machines measured | No request is measured directly. The abstract announces "no more than 11% errors", the error of a prediction of system power for new mixes of requests, on one machine. The summed request energy errs by up to 9 % with online recalibration, and up to 35 or 41 % without it, depending on the model (section 4.2) | `7497ed19`, then `de1a5194` |
| 2026-12-28 | Davy 2021 said to conclude that SPECpower data "would greatly underestimate" the power of the c5 instances | The author writes it under the condition "if our measurements are not too wrong", and names CPUs that do not match exactly as a possible reason for the gap (section 4.4) | `7497ed19`, then `de1a5194` |
| 2026-12-28 | Miller et al. 2022 cited as if monthly averages never reduced the bias of annual accounting substantially | The authors write "in most cases" (abstract). For residential buildings, monthly averages can reduce it by over 50 % on average (section 4.3) | `a3790814`, then `c1583f3d` |
| 2026-12-28 | The ENTSO-E Transparency Platform said to publish hourly generation for the bidding zones | The page read gives generation per market time unit, without saying how long it is, for countries, control areas and bidding zones | `a3790814`, then `c1583f3d` |
| 2026-12-28 | MAVIR's ratio said to count direct CO2 | The export speaks of greenhouse gases, per gross domestic generation, and does not say whether they are direct | `a3790814`, then `c1583f3d` |
| 2026-12-28 | BoaviztAPI's `min` and `max` said to cover configuration uncertainty only | They also cover other default values, such as the usage location (documentation, under "Error margin from default values"). The embodied range behind `K_EMBODIED` comes from the configuration, and its value does not change | `af980042`, then `0da4eb99` |
| 2026-12-28 | The SCI specification said to let a short run marginal, long run marginal or average grid intensity be used | For consumption connected to a grid, it says that one of the three "shall be used", market-based measures excluded | `af980042`, then `0da4eb99` |
| 2026-12-28 | The definition and the reporting rule of WBCSD 2023 cited at p. 13 and p. 9 | They are on p. 14 and p. 10, and the rule is also in section 6.1.1, p. 40 | `af980042`, then `0da4eb99` |
| 2026-12-28 | The sum of the bounds between terms said to follow the GHG Protocol guidance, in REPORTING.md | The guidance propagates a total by the squared shares of its inputs, assumed independent (p. 3). The sum is Perf Sentinel's own rule, and no bound changes | `0da4eb99` |
| 2026-12-28 | Xu et al. 2010 said to choose query plans by estimated energy | Their optimizer weighs the estimated power of a plan against its estimated time, which is its energy only for n = 1 (section IV.B) | `0da4eb99` |
| 2026-12-28 | Sehgal et al. 2010 cited for the gap between Ext2 and XFS without the authors' reserves, and for an energy per operation that would not depend on the content of the operation | The Ext2 runs have a standard deviation "as high as 80%" after 30 runs, and with reads only XFS lags Ext2 by 11 % (section 5.2) | `0da4eb99` |
| 2026-12-28 | The analytical test of Donges et al. 2016 said, here, in design 04 and in LIMITATIONS, to assume coincidence windows that do not overlap, and shared seasonality named as a cause of coincidences without reserve | The paper asks for B events typically spaced much more widely than the window (Eq. 17), and writes that seasonality "could lead" to significant coincidences (section 3, p. 15) | `ab0f2eb5`, then `8dcc54a3` |
| 2026-12-28 | Fay 2010 cited for a reduction of two Poisson rates to a binomial without its condition, under the number of the inverse formula | It holds given the total of the two counts, and equation 1 is the inverse formula, the one that maps the interval (p. 55) | `ab0f2eb5` |
| 2026-12-28 | Gu et al. 2008 said to simulate 1 to 60 expected events, and to recommend the test W5 without condition | 1 to 60 is the event rate γ1, equal to the expected count of its group only at equal observation times (section 4, p. 10). W5 is recommended when ρ exceeds 1, and two tests on approximate p-values otherwise (section 5.2, p. 14) | `ab0f2eb5` |
| 2026-12-28 | Spiegelhalter 2005 said to find the additive adjustment "on a stronger conceptual foundation" without reserve | The author writes that it "appears to have" one (abstract, p. 347) | `ab0f2eb5` |
| 2026-12-28 | The EPA factor per mile said to be that of an average U.S. passenger vehicle | It is that of the average gasoline-powered one (under "Miles driven by the average gasoline-powered passenger vehicle"). The embedded value does not change | `959637cc` |
| 2026-12-28 | Imtiaz et al. 2019 said to find 15.2% to 56.5% of the alerts "triaged at all" | The share is that of the alerts triaged in the Coverity defect database (section III.C). Developers may fix an alert without triaging it there (section III.A) | `8dcc54a3` |
| 2026-12-28 | The 0.059 kWh/GB transport bound called a ceiling, and the 0.04 kWh/GB default an upper bound for server traffic between regions | The first is a world average over whole networks, and two operators reported more, 0.07 kWh/GB at Telefónica in 2020 and 0.3 at Sprint in 2019 (Mytton et al. 2024, table 2 and section 4.1). The second is Perf Sentinel's judgement. Neither value changes | `176ddf29` |
| 0.32.0 to 0.58.3 (2026-12-29) | MAVIR's ratio read as tCO2 per MWh, its unit said to be printed nowhere | The chart axes read "t/MW" and "t/15p", so the intensity was four times too low by those labels. The corrected value does not follow the Hungarian generation mix either: the feed is suspended, and the regions named `hu` or `hu-central` take the annual figure of [Ember](#ember-2025) | `fefee7e8` |
