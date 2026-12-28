# Scientific sources

## How to read an entry

| Status | Covers |
|---|---|
| peer-reviewed journal | an article accepted by a journal after review |
| dataset | Ember, SPECpower_ssj2008 |

An entry follows this template.

    ### Khan et al. 2018

    - **Citation:** <authors>, "<title>", <venue>, <year>.

## What Perf Sentinel does not claim to know

### A general claim

[Alpha et al. 2020](#alpha-et-al-2020) does not support a general claim.

## Energy measurement

*Used for:* Energy E

### Alpha et al. 2020

- **Citation:** A. Alpha, B. Beta, "A title", Journal of Fixtures 1(2), 2020. doi:10.0000/fixture.1
- **Status:** peer-reviewed journal
- **Read:** full text, author copy, checked 2026-12.
- **Establishes:** One sentence true to the source (section 2, p. 4).
- **Used in Perf Sentinel for:** `K_E_FIXTURE` in `score/uncertainty.rs`, [ENERGY.md](ENERGY.md#sources).
- **Does not support:** a general claim.

### Alpha et al. 2020

- **Citation:** A. Alpha, B. Beta, "A title", Journal of Fixtures 1(2), 2020. doi:10.0000/fixture.1
- **Status:** peer-reviewed journal
- **Read:** full text, author copy, checked 2026-12.
- **Establishes:** One sentence true to the source (section 2, p. 4).
- **Used in Perf Sentinel for:** `K_E_FIXTURE` in `score/uncertainty.rs`, [ENERGY.md](ENERGY.md#sources).
- **Does not support:** a general claim.

### Dão, Zeta 2021

- **Citation:** Dão and Zeta, a dataset page. https://example.org/data
- **Status:** dataset
- **Read:** via `scripts/refresh-fixture.py`, checked 2026-12.
- **Parts read:** the `value` column.
- **Not read:** the other columns.
- **Establishes:** A table of values (column `value`).
- **Used in Perf Sentinel for:** the `FIXTURE_TABLE` constant.

## Statistics

No entry yet.

## Judgement factors

These values are Perf Sentinel's own choices.
