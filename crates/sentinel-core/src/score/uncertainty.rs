//! Per-term uncertainty bounds for the carbon estimate.
//!
//! Each term of the estimate carries a multiplicative factor `k` read as a
//! 95 percent geometric interval, `[value / k, value * k]`, with `k = GSD^2`.
//! This follows the log-normal convention of the GHG Protocol guidance
//! "Quantitative Inventory Uncertainty". Two rules combine the factors, each
//! in its own place.
//!
//! 1. Inside a term, factors multiply as independent log-normal variables,
//!    so `ln k = sqrt(sum (ln k_i)^2)`. This is the operational term
//!    `E * PUE * I`. See [`combine`]. Low and high sides combine apart, so a
//!    one-sided energy factor such as a declared ceiling adds nothing on its
//!    tight side. The symmetric PUE and intensity factors still widen the
//!    combined result, which is why [`host_factor`] of a declared host has a
//!    high side of about 1.62 and not 1.
//! 2. Between terms, bounds add: `low = sum low_j` and `high = sum high_j`.
//!    See [`Bounds::plus`]. This assumes the errors of the terms may all go
//!    the same way. It is conservative, the band never narrows when a term is
//!    added, and it grows with the share of each term. It also admits
//!    asymmetric bounds, which the transport term and the declared host
//!    ceilings need. A weighted combination of squared shares (delta method)
//!    was rejected: with factors as wide as 10 it narrows the band and it is
//!    not monotone.
//!
//! Terms that share a coefficient form a group and are combined as one,
//! never as independent terms. The factors are constants of this module, and
//! each one cites its basis or says "judgement". [`FACTOR_TABLE`] republishes
//! them with the same labels.

use serde::Serialize;

use super::carbon::{
    CO2_MODEL_ALUMET, CO2_MODEL_CLOUD_SPECPOWER, CO2_MODEL_KEPLER, CO2_MODEL_REDFISH,
    CO2_MODEL_SCAPHANDRE, DEFAULT_EMBODIED_CARBON_PER_REQUEST_GCO2,
    DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH, GENERIC_PUE, IntensitySource,
    NETWORK_ENERGY_PER_BYTE_KWH_HIGH, NETWORK_ENERGY_PER_BYTE_KWH_LOW,
};
use crate::report::is_declared_model;

/// Identifier of the uncertainty model, published next to the bounds.
/// The disclosure publishes [`FACTOR_TABLE`] under this identifier and
/// readers rely on that pairing. The identifier also covers the combination
/// rules: rule 1 inside a term, rule 2 across terms, the widest PUE and
/// intensity factors per energy group, the host and proxy path factors
/// ([`host_factor`], [`proxy_path_factor`]) and the embodied one
/// ([`embodied_factor`]). Changing a row of the table, a
/// factor, a term or one of these rules requires a new identifier.
pub const UNCERTAINTY_MODEL: &str = "ghg_lognormal_bounds_v3";

/// The note the CLI and the TUI print under the CO₂ figures, keyed on the
/// `uncertainty_model` of the report they read. A report from before the
/// bounds carries the old nominal x2 band, a v1 report bounds a RAPL reading
/// within the counters' scope only, and a v1 or v2 report leaves out the
/// request rate behind the default embodied value. The model id comes from
/// the input, so an unknown one is never echoed.
#[must_use]
pub fn bounds_note(uncertainty_model: &str) -> &'static str {
    match uncertainty_model {
        UNCERTAINTY_MODEL => {
            "Note: CO\u{2082} low and high bounds add up the multiplicative uncertainty of each \
             term (ghg_lognormal_bounds_v3). The operational term spans about \u{00d7}10 on the \
             uncalibrated I/O proxy, and the embodied term about \u{00d7}36 on its default value, \
             \u{00d7}3 on a declared one. See docs/LIMITATIONS.md."
        }
        "ghg_lognormal_bounds_v2" => {
            "Note: CO\u{2082} low and high bounds add up the multiplicative uncertainty of each \
             term (ghg_lognormal_bounds_v2). They leave out the request rate behind the default \
             embodied value, which later versions cover. See docs/LIMITATIONS.md."
        }
        "ghg_lognormal_bounds_v1" => {
            "Note: CO\u{2082} low and high bounds add up the multiplicative uncertainty of each \
             term (ghg_lognormal_bounds_v1). On a RAPL reading they leave out the wall energy \
             the counters miss, which later versions cover. See docs/LIMITATIONS.md."
        }
        "" => {
            "Note: this report predates per-term bounds. CO\u{2082} low and high are a nominal \
             \u{00d7}2 band (low = mid/2, high = mid\u{00d7}2), not a derived bound. \
             See docs/LIMITATIONS.md."
        }
        _ => {
            "Note: CO\u{2082} low and high bounds come from an uncertainty model this version \
             does not describe. See docs/LIMITATIONS.md."
        }
    }
}

/// Energy factor of the I/O proxy, a bracket of `/10` and `x10`.
/// Judgement: the docs already call the coefficient an order of magnitude and
/// no study validates a per-operation coefficient. Moawad 2026 (preprint) and
/// Perdigão Batista 2026 (Spanergy, IEEE `CCGrid` 2026) show wide gaps. The low
/// side does not cover light operations: in its runs of the `OpenTelemetry` Demo,
/// CPU energy comes to about 27 mJ per user request, under a tenth of the 0.36 J
/// of one operation.
/// The `FACTOR_TABLE` row labelled Spanergy a preprint up to
/// `ghg_lognormal_bounds_v1`.
pub const K_E_IO_PROXY: f64 = 10.0;

/// Energy factor of the I/O proxy once calibrated against a measurement.
/// Judgement: the calibration measurement (1.5), plus the extrapolation of the
/// calibration window to the current traffic (load, verb mix).
pub const K_E_IO_PROXY_CALIBRATED: f64 = 2.0;

/// Energy factor of RAPL readings (Alumet, Scaphandre, Kepler). The central
/// value stays the reading, and the two sides differ.
///
/// Low side `/1.5`, the error of RAPL within its own scope. Judgement informed
/// by Hackenberg 2015 (near perfect correlation, absolute calibration not
/// confirmed), Jay 2023 (offset not constant, slope 1.17) and `McCullough`
/// 2011 (CPU models at 10 to 14 percent on multicore benchmarks). AMD caveat:
/// Schöne 2021, the values are modeled, and one EPYC 7H12 in Pasianotto 2026
/// reads RAPL at 112 to 144 percent of its BMC.
///
/// High side `x3.5`, that error combined as a log-normal with the scope gap:
/// the PUE applies to IT energy at the wall, and RAPL sees the CPU packages,
/// plus DRAM where the reader includes it (Kepler reads the package by
/// default). The wall or node power sits 2.5 to 3.3 times above RAPL in
/// Guan 2023, 1.5 to 1.9 times in the HM Green IT Lab data (jss2025) and 1.27
/// to 2.44 times on 18 of 19 nodes in Pasianotto 2026. `x3.5` is
/// `exp(sqrt(ln(1.5)^2 + ln(3.3)^2))`, rounded. It leaves out two unusual nodes
/// with larger gaps, up to 8.0 times with the fans at full speed (Hackenberg
/// 2015) and 7.0 times with eight idle GPUs (Jay 2023), and a workstation near
/// rest, about 5 times for the package alone (Khan 2018). Judgement.
pub const K_E_RAPL: Factor = Factor {
    low: 1.5,
    high: 3.5,
};

/// Energy factor of Redfish BMC readings.
/// Judgement. The reading is taken at the chassis, and Khan 2018 finds IPMI
/// power readings imprecise machine by machine.
pub const K_E_REDFISH_BMC: f64 = 1.5;

/// Energy factor of the cloud `SPECpower` table.
/// Judgement informed by a utilisation model that is not calibrated per
/// machine, the CCF memory coefficient (up to +55 percent, Moawad 2026
/// (preprint)) and `McCullough` 2011. It does not cover an AWS c5 at rest,
/// 2.8 times the table for CPU and memory alone (Davy 2021).
pub const K_E_CLOUD_SPECPOWER: f64 = 2.0;

/// PUE factor of a provider value.
/// Judgement informed by Google, which reports campuses from 1.04 to 1.15
/// around a fleet at 1.09. That spread is extended by analogy to every
/// provider PUE. The figures the others publish per region or site spread more,
/// up to 1.27 times the fleet for one AWS Region in 2024.
pub const K_PUE_PROVIDER: f64 = 1.05;

/// PUE factor of the generic value.
/// Judgement. The Uptime 2024 survey gives a mean of 1.56, and an Uptime Journal
/// post of February 2024 gives 1.47 weighted by capacity on 2023 data. Neither
/// publishes a dispersion. The 2025 survey gives one point of it, 15 percent of
/// respondents at 1.3 or better.
pub const K_PUE_GENERIC: f64 = 1.3;

/// Intensity factor of a live feed (Electricity Maps and grid operator feeds).
/// Judgement informed by Tranberg 2019, where annual production and consumption
/// averages differ by 10 percent or less in 2017 in the four European grids
/// whose feed can count production only (ES, FI, FR, HU). It does not cover
/// Finland in 2021 (1.25 times, Fingrid), hourly gaps, nor the life cycle that
/// the operator feeds leave out.
pub const K_I_REAL_TIME: f64 = 1.2;

/// Intensity factor of an hourly profile.
/// Judgement informed by Miller 2022, where annual accounting departs from
/// actual hourly accounting by up to 35 percent (abstract). The embedded
/// profiles are average daily shapes, so that magnitude applies to them by
/// analogy, and their own gain is not measured.
pub const K_I_HOURLY_PROFILE: f64 = 1.35;

/// Intensity factor of the annual table.
/// Judgement informed by Miller 2022 and Tranberg 2019. It does not cover
/// the gap of up to x1.8 that Tranberg 2019 finds between production and
/// consumption intensity for one country (Austria, 136 against 248
/// kgCO2eq/MWh), nor two hydro-only grids of Miller 2022, where the annual
/// average gives up to 2.8 times the hourly inventory.
pub const K_I_ANNUAL_TABLE: f64 = 1.5;

/// Factor of the embodied carbon term: the server footprint and its lifetime.
/// Judgement informed by the Boavizta configuration envelope x0.40 to x3.16
/// (issue 214), and equal to the minimal factor the GHG Protocol guidance
/// suggests for infrastructure. No source exists for the allocation per
/// request.
pub const K_EMBODIED: f64 = 3.0;

/// Factor of the request rate the default embodied value assumes, about 8
/// requests per second and per server. Judgement informed by the rates 28
/// operators published, a convenience sample. Derivation in
/// `docs/design/05-GREENOPS-AND-CARBON.md`.
pub const K_EMBODIED_DEFAULT_RATE: f64 = 30.0;

/// A multiplicative factor with one value per side. Both are at least 1 (checked
/// in debug builds by [`Factor::symmetric`], [`combine`] and [`Bounds::of`]) and
/// the bounds read `low = mid / factor.low` and `high = mid * factor.high`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Factor {
    pub low: f64,
    pub high: f64,
}

impl Factor {
    /// No uncertainty on either side.
    pub const ONE: Self = Self {
        low: 1.0,
        high: 1.0,
    };

    /// The same factor `k` on both sides.
    #[must_use]
    pub const fn symmetric(k: f64) -> Self {
        debug_assert!(k >= 1.0, "a factor is at least 1");
        Self { low: k, high: k }
    }

    /// Whether both sides are at least 1, false for NaN.
    const fn is_valid(self) -> bool {
        self.low >= 1.0 && self.high >= 1.0
    }
}

/// Factor of a host figure measured by Alumet, a RAPL reading like the
/// operational groups, so it takes [`K_E_RAPL`]. The high side covers the wall
/// energy RAPL misses, up to a gap of x3.3. The low side covers the error of the
/// reading, which can sit above its reference (one EPYC 7H12 in Pasianotto
/// 2026), so the reading is no strict lower bound.
pub const HOST_MEASURED: Factor = K_E_RAPL;

/// Factor of a host figure built from a declared `SPECpower` ceiling. The
/// ceiling is an upper bound, so this energy factor adds nothing above it, and
/// the `/2` is judgement. The symmetric PUE and intensity factors that
/// [`host_factor`] combines with it still widen the high side to about 1.62.
pub const HOST_DECLARED: Factor = Factor {
    low: 2.0,
    high: 1.0,
};

/// Factor of a host figure modeled from the `SPECpower` table, same as the
/// cloud `SPECpower` energy factor.
pub const HOST_MODELED: Factor = Factor::symmetric(K_E_CLOUD_SPECPOWER);

/// Rule 1: the factors of one term multiply as independent log-normal
/// variables, side by side. An empty slice gives [`Factor::ONE`].
#[must_use]
pub fn combine(factors: &[Factor]) -> Factor {
    debug_assert!(
        factors.iter().all(|f| f.is_valid()),
        "a factor is at least 1"
    );
    let side = |pick: fn(&Factor) -> f64| {
        factors
            .iter()
            .map(|f| pick(f).ln().powi(2))
            .sum::<f64>()
            .sqrt()
            .exp()
    };
    Factor {
        low: side(|f| f.low),
        high: side(|f| f.high),
    }
}

/// A value with its low and high bounds. The default is all zeros.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bounds {
    pub low: f64,
    pub mid: f64,
    pub high: f64,
}

impl Bounds {
    /// The bounds of `mid` under the factor `f`.
    #[must_use]
    pub fn of(mid: f64, f: Factor) -> Self {
        debug_assert!(f.is_valid(), "a factor is at least 1");
        Self {
            low: mid / f.low,
            mid,
            high: mid * f.high,
        }
    }

    /// Rule 2: bounds of two terms add component by component.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self {
            low: self.low + other.low,
            mid: self.mid + other.mid,
            high: self.high + other.high,
        }
    }

    /// The same bounds scaled by `s`, for a share of a term.
    #[must_use]
    pub fn scaled(self, s: f64) -> Self {
        Self {
            low: self.low * s,
            mid: self.mid * s,
            high: self.high * s,
        }
    }
}

/// The energy factor of a group. `measured_model` is the model tag of a
/// measured source, or `None` for the I/O proxy. An unknown measured tag takes
/// the proxy factor, the cautious choice.
#[must_use]
pub fn energy_factor(measured_model: Option<&str>, calibrated: bool) -> Factor {
    let k = match measured_model {
        Some(CO2_MODEL_ALUMET | CO2_MODEL_SCAPHANDRE | CO2_MODEL_KEPLER) => return K_E_RAPL,
        Some(CO2_MODEL_REDFISH) => K_E_REDFISH_BMC,
        Some(CO2_MODEL_CLOUD_SPECPOWER) => K_E_CLOUD_SPECPOWER,
        None if calibrated => K_E_IO_PROXY_CALIBRATED,
        _ => K_E_IO_PROXY,
    };
    Factor::symmetric(k)
}

/// The intensity factor of the source that produced the grid intensity.
#[must_use]
pub fn intensity_factor(source: IntensitySource) -> Factor {
    Factor::symmetric(match source {
        IntensitySource::RealTime => K_I_REAL_TIME,
        IntensitySource::Hourly | IntensitySource::MonthlyHourly => K_I_HOURLY_PROFILE,
        IntensitySource::Annual => K_I_ANNUAL_TABLE,
    })
}

/// The factor of the embodied term for a coefficient in gCO₂eq per request. A
/// declared one covers the server alone. The default also carries the request
/// rate it assumes. An operator who declares exactly the default gets the wider
/// factor, so the published coefficient alone tells a reader which one applies.
#[must_use]
pub fn embodied_factor(per_request_gco2: f64) -> Factor {
    let server = Factor::symmetric(K_EMBODIED);
    if (per_request_gco2 - DEFAULT_EMBODIED_CARBON_PER_REQUEST_GCO2).abs() < 1e-12 {
        combine(&[server, Factor::symmetric(K_EMBODIED_DEFAULT_RATE)])
    } else {
        server
    }
}

/// The PUE factor: the provider one for a finite PUE other than the generic
/// PUE, the generic one otherwise. A PUE that is not finite (NaN or infinite)
/// takes the generic factor, the wider and so the prudent one.
#[must_use]
pub fn pue_factor(pue: f64) -> Factor {
    let is_provider = pue.is_finite() && (pue - GENERIC_PUE).abs() >= 1e-9;
    Factor::symmetric(if is_provider {
        K_PUE_PROVIDER
    } else {
        K_PUE_GENERIC
    })
}

/// The bounds of the transport term, from the sourced network coefficients of
/// `carbon.rs` so the two ranges can never diverge.
#[must_use]
pub fn transport_bounds(transport_gco2: f64) -> Bounds {
    Bounds {
        low: transport_gco2 * NETWORK_ENERGY_PER_BYTE_KWH_LOW / DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH,
        mid: transport_gco2,
        high: transport_gco2 * NETWORK_ENERGY_PER_BYTE_KWH_HIGH
            / DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH,
    }
}

/// The factor of a host figure (database or broker) taken as a whole. The host
/// figure does not keep the path that converted it, so the PUE and the
/// intensity take their widest values.
#[must_use]
pub fn host_factor(model: &str) -> Factor {
    let energy = if is_declared_model(model) {
        HOST_DECLARED
    } else if model == CO2_MODEL_ALUMET {
        HOST_MEASURED
    } else {
        HOST_MODELED
    };
    combine(&[
        energy,
        Factor::symmetric(K_PUE_GENERIC),
        Factor::symmetric(K_I_ANNUAL_TABLE),
    ])
}

/// The factor of the I/O proxy path with the widest PUE and intensity, for a
/// figure that cannot say which energy path produced it.
#[must_use]
pub fn proxy_path_factor() -> Factor {
    combine(&[
        Factor::symmetric(K_E_IO_PROXY),
        Factor::symmetric(K_PUE_GENERIC),
        Factor::symmetric(K_I_ANNUAL_TABLE),
    ])
}

/// Whether a factor rests on a published source or on judgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    Sourced,
    Judgement,
}

impl Basis {
    /// The label published in the disclosure, the same as the serde name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sourced => "sourced",
            Self::Judgement => "judgement",
        }
    }
}

/// One published row of the factor table.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct FactorRow {
    pub term: &'static str,
    pub low_factor: f64,
    pub high_factor: f64,
    pub basis: Basis,
    /// The references behind the row. Empty only for a pure judgement.
    pub source: &'static str,
}

const fn table_row(term: &'static str, f: Factor, basis: Basis, source: &'static str) -> FactorRow {
    FactorRow {
        term,
        low_factor: f.low,
        high_factor: f.high,
        basis,
        source,
    }
}

/// The factors applied, one row per term, as published in the disclosure.
/// The table is published under [`UNCERTAINTY_MODEL`], so any change to a
/// row requires a new model identifier.
pub const FACTOR_TABLE: [FactorRow; 16] = [
    table_row(
        "energy_io_proxy",
        Factor::symmetric(K_E_IO_PROXY),
        Basis::Judgement,
        "Moawad 2026 (preprint); Spanergy 2026",
    ),
    table_row(
        "energy_io_proxy_calibrated",
        Factor::symmetric(K_E_IO_PROXY_CALIBRATED),
        Basis::Judgement,
        "",
    ),
    table_row(
        "energy_rapl",
        K_E_RAPL,
        Basis::Judgement,
        "Hackenberg 2015; Jay 2023; McCullough 2011; Guan 2023; HM Green IT Lab jss2025; Pasianotto 2026",
    ),
    table_row(
        "energy_redfish_bmc",
        Factor::symmetric(K_E_REDFISH_BMC),
        Basis::Judgement,
        "Khan 2018",
    ),
    table_row(
        "energy_cloud_specpower",
        Factor::symmetric(K_E_CLOUD_SPECPOWER),
        Basis::Judgement,
        "Moawad 2026 (preprint); McCullough 2011",
    ),
    table_row(
        "pue_provider",
        Factor::symmetric(K_PUE_PROVIDER),
        Basis::Judgement,
        "Google data center efficiency (campus spread extended by analogy to every provider)",
    ),
    table_row(
        "pue_generic",
        Factor::symmetric(K_PUE_GENERIC),
        Basis::Judgement,
        "Uptime 2024",
    ),
    table_row(
        "intensity_real_time",
        Factor::symmetric(K_I_REAL_TIME),
        Basis::Judgement,
        "",
    ),
    table_row(
        "intensity_hourly_profile",
        Factor::symmetric(K_I_HOURLY_PROFILE),
        Basis::Judgement,
        "Miller 2022",
    ),
    table_row(
        "intensity_annual_table",
        Factor::symmetric(K_I_ANNUAL_TABLE),
        Basis::Judgement,
        "Miller 2022; Tranberg 2019",
    ),
    table_row(
        "embodied",
        Factor::symmetric(K_EMBODIED),
        Basis::Judgement,
        "Boavizta #214 (configuration envelope, per-request allocation unsourced); GHG Protocol 2011",
    ),
    // Combined with `embodied` when the coefficient is the default one.
    table_row(
        "embodied_default_request_rate",
        Factor::symmetric(K_EMBODIED_DEFAULT_RATE),
        Basis::Judgement,
        "Published request rates per server, 28 operators (convenience sample)",
    ),
    // The same ratios `transport_bounds` applies, from the `carbon.rs` network
    // coefficients, 40 and 1.475.
    table_row(
        "transport",
        Factor {
            low: DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH / NETWORK_ENERGY_PER_BYTE_KWH_LOW,
            high: NETWORK_ENERGY_PER_BYTE_KWH_HIGH / DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH,
        },
        Basis::Sourced,
        "Cloud Carbon Footprint; Sustainable Web Design v4",
    ),
    table_row(
        "host_measured_alumet",
        HOST_MEASURED,
        Basis::Judgement,
        "Guan 2023; HM Green IT Lab jss2025; Pasianotto 2026",
    ),
    table_row("host_declared_ceiling", HOST_DECLARED, Basis::Judgement, ""),
    table_row(
        "host_modeled_specpower",
        HOST_MODELED,
        Basis::Judgement,
        "Moawad 2026 (preprint); McCullough 2011",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind of report gets the note of its own bounds, and the model id
    /// of an unknown model is not echoed back.
    #[test]
    fn the_bounds_note_follows_the_model_of_the_report() {
        assert!(bounds_note(UNCERTAINTY_MODEL).contains(UNCERTAINTY_MODEL));
        let v1 = bounds_note("ghg_lognormal_bounds_v1");
        assert!(
            v1.contains("ghg_lognormal_bounds_v1") && v1.contains("leave out"),
            "{v1}"
        );
        let v2 = bounds_note("ghg_lognormal_bounds_v2");
        assert!(
            v2.contains("ghg_lognormal_bounds_v2") && v2.contains("request rate"),
            "{v2}"
        );
        assert!(bounds_note("").contains("nominal"));
        let other = bounds_note("\u{1b}[2Jinjected_v9");
        assert!(other.contains("does not describe"), "{other}");
        assert!(!other.contains("injected"), "{other}");
    }

    fn k(values: &[f64]) -> Factor {
        combine(
            &values
                .iter()
                .map(|&v| Factor::symmetric(v))
                .collect::<Vec<_>>(),
        )
    }

    /// The rows of [`FACTOR_TABLE`] as published, copied by hand.
    const PINNED_ROWS: [(&str, f64, f64, Basis, &str); 16] = [
        (
            "energy_io_proxy",
            10.0,
            10.0,
            Basis::Judgement,
            "Moawad 2026 (preprint); Spanergy 2026",
        ),
        ("energy_io_proxy_calibrated", 2.0, 2.0, Basis::Judgement, ""),
        (
            "energy_rapl",
            1.5,
            3.5,
            Basis::Judgement,
            "Hackenberg 2015; Jay 2023; McCullough 2011; Guan 2023; HM Green IT Lab jss2025; Pasianotto 2026",
        ),
        (
            "energy_redfish_bmc",
            1.5,
            1.5,
            Basis::Judgement,
            "Khan 2018",
        ),
        (
            "energy_cloud_specpower",
            2.0,
            2.0,
            Basis::Judgement,
            "Moawad 2026 (preprint); McCullough 2011",
        ),
        (
            "pue_provider",
            1.05,
            1.05,
            Basis::Judgement,
            "Google data center efficiency (campus spread extended by analogy to every provider)",
        ),
        ("pue_generic", 1.3, 1.3, Basis::Judgement, "Uptime 2024"),
        ("intensity_real_time", 1.2, 1.2, Basis::Judgement, ""),
        (
            "intensity_hourly_profile",
            1.35,
            1.35,
            Basis::Judgement,
            "Miller 2022",
        ),
        (
            "intensity_annual_table",
            1.5,
            1.5,
            Basis::Judgement,
            "Miller 2022; Tranberg 2019",
        ),
        (
            "embodied",
            3.0,
            3.0,
            Basis::Judgement,
            "Boavizta #214 (configuration envelope, per-request allocation unsourced); GHG Protocol 2011",
        ),
        (
            "embodied_default_request_rate",
            30.0,
            30.0,
            Basis::Judgement,
            "Published request rates per server, 28 operators (convenience sample)",
        ),
        (
            "transport",
            40.0,
            1.475,
            Basis::Sourced,
            "Cloud Carbon Footprint; Sustainable Web Design v4",
        ),
        (
            "host_measured_alumet",
            1.5,
            3.5,
            Basis::Judgement,
            "Guan 2023; HM Green IT Lab jss2025; Pasianotto 2026",
        ),
        ("host_declared_ceiling", 2.0, 1.0, Basis::Judgement, ""),
        (
            "host_modeled_specpower",
            2.0,
            2.0,
            Basis::Judgement,
            "Moawad 2026 (preprint); McCullough 2011",
        ),
    ];

    /// Pins the whole published table, with the model id it is published
    /// under. A literal copy on purpose: the test fails on any change to a
    /// row, and the change must come with a new `UNCERTAINTY_MODEL` id.
    #[test]
    fn the_factor_table_is_pinned_to_its_model_id() {
        const ADVICE: &str = "FACTOR_TABLE is published under UNCERTAINTY_MODEL, so changing any \
            row (term, factors, basis or source), adding one or removing one requires a new \
            UNCERTAINTY_MODEL id. Change the id, then update this pin to the new id and rows.";
        assert_eq!(UNCERTAINTY_MODEL, "ghg_lognormal_bounds_v3", "{ADVICE}");
        assert_eq!(FACTOR_TABLE.len(), PINNED_ROWS.len(), "{ADVICE}");
        for (row, (term, low, high, basis, source)) in FACTOR_TABLE.iter().zip(PINNED_ROWS) {
            assert_eq!(row.term, term, "row {term}: {ADVICE}");
            // The transport ratios come from float division, hence the margin.
            assert!(
                (row.low_factor - low).abs() < 1e-9 && (row.high_factor - high).abs() < 1e-9,
                "row {term}: {} and {} against {low} and {high}. {ADVICE}",
                row.low_factor,
                row.high_factor
            );
            assert_eq!(row.basis, basis, "row {term}: {ADVICE}");
            assert_eq!(row.source, source, "row {term}: {ADVICE}");
        }
    }

    #[test]
    fn proxy_group_spans_about_ten_and_a_half() {
        assert!((k(&[10.0, 1.05, 1.5]).high - 10.3659).abs() < 1e-3);
        assert!((k(&[10.0, 1.3, 1.5]).high - 10.5138).abs() < 1e-3);
        assert!((k(&[10.0, 1.3, 1.5]).low - 10.5138).abs() < 1e-3);
    }

    /// A RAPL group under the PUE factor `pue` and the annual intensity table.
    fn rapl_group(pue: f64) -> Factor {
        combine(&[
            K_E_RAPL,
            Factor::symmetric(pue),
            Factor::symmetric(K_I_ANNUAL_TABLE),
        ])
    }

    #[test]
    fn a_rapl_group_spans_1_8_to_1_9_below_and_3_7_to_3_8_above() {
        let (provider, generic) = (rapl_group(1.05), rapl_group(1.3));
        assert!((provider.low - 1.7780).abs() < 1e-3 && (provider.high - 3.7346).abs() < 1e-3);
        assert!((generic.low - 1.8787).abs() < 1e-3 && (generic.high - 3.8291).abs() < 1e-3);
    }

    /// The high side of the RAPL factor is the in-scope error combined with the
    /// wall-to-RAPL gap of Guan 2023 (x3.3), rounded.
    #[test]
    fn the_rapl_high_side_combines_its_own_error_with_the_scope_gap() {
        assert!((k(&[1.5, 3.3]).high - K_E_RAPL.high).abs() < 0.05);
        assert_eq!(K_E_RAPL.low, 1.5);
    }

    #[test]
    fn half_proxy_half_measured_window_high_is_about_7_2() {
        let b = Bounds::of(50.0, k(&[10.0, 1.3, 1.5])).plus(Bounds::of(50.0, rapl_group(1.3)));
        assert!((b.high / b.mid - 7.1714).abs() < 1e-3);
        assert!((b.low / b.mid - 0.31370).abs() < 1e-4);
    }

    #[test]
    fn a_declared_embodied_value_is_times_three() {
        assert_eq!(embodied_factor(0.002), Factor::symmetric(3.0));
        let b = Bounds::of(6.0, embodied_factor(0.002));
        assert_eq!((b.low, b.high), (2.0, 18.0));
    }

    /// The default also assumes a request rate, so its bound is wider.
    #[test]
    fn the_default_embodied_value_also_covers_its_request_rate() {
        let f = embodied_factor(DEFAULT_EMBODIED_CARBON_PER_REQUEST_GCO2);
        assert_eq!(f, k(&[3.0, 30.0]));
        assert!((f.low - 35.667).abs() < 1e-3 && (f.high - 35.667).abs() < 1e-3);
    }

    #[test]
    fn transport_alone_matches_the_published_transport_bounds() {
        let b = transport_bounds(0.04);
        assert!((b.low - 0.001).abs() < 1e-12 && (b.high - 0.059).abs() < 1e-12);
    }

    #[test]
    fn a_declared_ceiling_adds_nothing_above_itself() {
        assert_eq!(HOST_DECLARED.high, 1.0);
        let f = host_factor(crate::report::DB_WASTE_MODEL_SPECPOWER);
        assert!((f.high - k(&[1.3, 1.5]).high).abs() < 1e-12); // 1.6208
        assert!((f.low - 2.3275).abs() < 1e-3);
    }

    #[test]
    fn a_measured_alumet_host_takes_the_rapl_factor() {
        assert_eq!(HOST_MEASURED, K_E_RAPL);
        assert_eq!(host_factor("alumet_rapl"), rapl_group(K_PUE_GENERIC));
    }

    #[test]
    fn high_over_mid_grows_with_the_proxy_share() {
        let mut last = 0.0;
        for p in 0..=10 {
            let proxy = f64::from(p) * 10.0;
            let b = Bounds::of(proxy, k(&[10.0, 1.3, 1.5]))
                .plus(Bounds::of(100.0 - proxy, k(&[1.5, 1.3, 1.5])));
            assert!(b.high / b.mid >= last);
            last = b.high / b.mid;
        }
    }

    #[test]
    fn adding_a_term_never_lowers_high_nor_narrows_the_band() {
        let base = Bounds::of(80.0, k(&[10.0, 1.3, 1.5]));
        for term in [
            Bounds::of(20.0, k(&[1.5, 1.05, 1.2])),
            transport_bounds(3.0),
            Bounds::of(5.0, HOST_DECLARED),
        ] {
            let sum = base.plus(term);
            assert!(sum.high >= base.high);
            assert!(sum.high - sum.low >= base.high - base.low);
        }
    }

    #[test]
    fn zero_mid_gives_zero_bounds_and_an_empty_combine_is_one() {
        assert_eq!(Bounds::of(0.0, k(&[10.0])), Bounds::default());
        assert_eq!(combine(&[]), Factor::ONE);
    }

    #[test]
    fn the_factor_table_matches_the_constants() {
        let row = |t: &str| FACTOR_TABLE.iter().find(|r| r.term == t).unwrap();
        assert_eq!(row("energy_io_proxy").high_factor, K_E_IO_PROXY);
        assert_eq!(row("transport").low_factor, 40.0);
        assert_eq!(row("host_declared_ceiling").high_factor, 1.0);
        // sourced rows always name their source; judgement rows may name the references that inform them
        assert!(
            FACTOR_TABLE
                .iter()
                .all(|r| r.basis == Basis::Judgement || !r.source.is_empty())
        );
    }

    #[test]
    fn the_basis_label_is_its_serde_name() {
        for basis in [Basis::Sourced, Basis::Judgement] {
            assert_eq!(
                serde_json::to_value(basis).unwrap(),
                serde_json::json!(basis.as_str())
            );
        }
    }

    #[test]
    fn the_transport_row_is_exactly_forty_and_one_point_four_seven_five() {
        let row = FACTOR_TABLE.iter().find(|r| r.term == "transport").unwrap();
        assert_eq!((row.low_factor, row.high_factor), (40.0, 1.475));
    }

    #[test]
    fn a_pue_that_is_not_finite_takes_the_wider_generic_factor() {
        for pue in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(pue_factor(pue), Factor::symmetric(K_PUE_GENERIC));
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "a factor is at least 1")]
    fn a_factor_below_one_is_rejected_in_debug_builds() {
        let _ = combine(&[Factor {
            low: 0.5,
            high: 2.0,
        }]);
    }

    #[test]
    fn each_energy_path_takes_its_factor() {
        for model in [CO2_MODEL_ALUMET, CO2_MODEL_SCAPHANDRE, CO2_MODEL_KEPLER] {
            assert_eq!(energy_factor(Some(model), false), K_E_RAPL);
        }
        assert_eq!(
            energy_factor(Some(CO2_MODEL_REDFISH), false),
            Factor::symmetric(K_E_REDFISH_BMC)
        );
        assert_eq!(
            energy_factor(Some(CO2_MODEL_CLOUD_SPECPOWER), true),
            Factor::symmetric(K_E_CLOUD_SPECPOWER)
        );
        assert_eq!(
            energy_factor(None, true),
            Factor::symmetric(K_E_IO_PROXY_CALIBRATED)
        );
        assert_eq!(energy_factor(None, false), Factor::symmetric(K_E_IO_PROXY));
        // an unknown measured tag falls back to the proxy, even when calibrated
        assert_eq!(
            energy_factor(Some("unknown"), true),
            Factor::symmetric(K_E_IO_PROXY)
        );
    }

    #[test]
    fn intensity_and_pue_factors_follow_their_source() {
        assert_eq!(
            intensity_factor(IntensitySource::RealTime),
            Factor::symmetric(K_I_REAL_TIME)
        );
        assert_eq!(
            intensity_factor(IntensitySource::Hourly),
            Factor::symmetric(K_I_HOURLY_PROFILE)
        );
        assert_eq!(
            intensity_factor(IntensitySource::MonthlyHourly),
            Factor::symmetric(K_I_HOURLY_PROFILE)
        );
        assert_eq!(
            intensity_factor(IntensitySource::Annual),
            Factor::symmetric(K_I_ANNUAL_TABLE)
        );
        assert_eq!(pue_factor(GENERIC_PUE), Factor::symmetric(K_PUE_GENERIC));
        assert_eq!(pue_factor(1.15), Factor::symmetric(K_PUE_PROVIDER));
    }

    #[test]
    fn a_modeled_host_and_the_proxy_path_take_their_widest_group() {
        let modeled = host_factor("cloud_specpower");
        assert!((modeled.low - modeled.high).abs() < 1e-12);
        assert!((modeled.high - k(&[2.0, 1.3, 1.5]).high).abs() < 1e-12);
        assert!((proxy_path_factor().high - k(&[10.0, 1.3, 1.5]).high).abs() < 1e-12);
    }

    #[test]
    fn scaled_bounds_scale_every_component() {
        let b = Bounds::of(10.0, Factor::symmetric(2.0)).scaled(0.5);
        assert_eq!(
            b,
            Bounds {
                low: 2.5,
                mid: 5.0,
                high: 10.0
            }
        );
    }
}
