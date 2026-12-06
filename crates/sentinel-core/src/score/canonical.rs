//! Canonical-threshold avoidable computation for periodic disclosure.
//!
//! The operator's `n_plus_one_threshold` decides which N+1 patterns become
//! findings, so raising it shrinks the avoidable energy/carbon a disclosure
//! would report. To keep that knob from lowering the public figure, the daemon
//! archives the avoidable at a fixed canonical threshold
//! ([`DISCLOSURE_N_PLUS_ONE_THRESHOLD`]) alongside the
//! operator-threshold one. Daemon-only (the `disclose` subcommand reads
//! pre-computed tiers). The anti-gaming invariant tests run under the
//! `daemon` feature (`cargo test -p perf-sentinel-core --features daemon`).

use crate::correlate::Trace;
use crate::detect::{DISCLOSURE_N_PLUS_ONE_THRESHOLD, DetectConfig, n_plus_one, redundant};
use crate::report::{AvoidableTier, DisclosureDbWaste, DisclosureWaste, GreenSummary};
use crate::score::host_static::HostPlacement;

use super::AvoidableIoOps;
use super::UnaccountedSpans;
use super::region_breakdown::avoidable_share;
use super::uncertainty::{Bounds, UNCERTAINTY_MODEL, host_factor};
use super::{accounted_avoidable_io_ops, dedup_avoidable_io_ops_by_service};

/// Re-run N+1 at [`DISCLOSURE_N_PLUS_ONE_THRESHOLD`] (then redundant against
/// that set) over every trace, and dedup the avoidable I/O ops (total, SQL
/// and messaging), first over every span, then without the ops `unaccounted`
/// leaves outside every region. Only the N+1 threshold is overridden. The
/// window, the sanitizer mode and its variance threshold stay as configured.
#[must_use]
pub(crate) fn compute_canonical_avoidable(
    traces: &[Trace],
    detect_config: &DetectConfig,
    unaccounted: &UnaccountedSpans,
) -> (AvoidableIoOps, AvoidableIoOps) {
    let mut findings = Vec::new();
    for trace in traces {
        let mut n1 = n_plus_one::detect_n_plus_one(
            trace,
            DISCLOSURE_N_PLUS_ONE_THRESHOLD,
            detect_config.window_ms,
            detect_config.sanitizer_aware_classification,
            detect_config.sanitizer_aware_min_cv,
        );
        let mut redundant = redundant::detect_redundant(trace, &n1);
        findings.append(&mut n1);
        findings.append(&mut redundant);
    }
    let ops = dedup_avoidable_io_ops_by_service(&findings).0;
    let accounted = if unaccounted.is_empty() {
        ops
    } else {
        accounted_avoidable_io_ops(&findings, unaccounted)
    };
    (ops, accounted)
}

/// Spans left in the unknown bucket per I/O kind, summed over every pair.
fn unknown_by_kind(unaccounted: &UnaccountedSpans) -> [usize; 3] {
    unaccounted
        .values()
        .flat_map(std::collections::BTreeMap::values)
        .fold([0; 3], |acc, c| {
            [acc[0] + c[0], acc[1] + c[1], acc[2] + c[2]]
        })
}

/// Build both avoidable tiers from the scored operational [`GreenSummary`]
/// plus a canonical detection pass. Operational carbon reuses the summary's
/// `co2.avoidable`. Canonical carbon is rescaled from `operational_gco2` via
/// [`avoidable_share`] (same denominator). No second carbon pass.
///
/// The application pool and the in-total host pools are disjoint. The
/// application energy is priced at the all-operations ratio, and each
/// database or broker host at its own subsystem ratio (SQL or messaging),
/// the canonical legs at the canonical threshold, so a host is never
/// priced at the ratio of operations it does not serve.
///
/// Bounds, under [`UNCERTAINTY_MODEL`] only: the operational tier takes the
/// low and high of `co2.avoidable`. The canonical tier rescales
/// `operational_gco2_low` and `_high` at the canonical share and adds each
/// in-total host leg at the factor of its model ([`CanonicalHostLegs`]).
/// A summary without carbon, from before the bounds, under another model or
/// missing an operational bound leaves the canonical bounds `None`, and the
/// first three leave the operational ones `None` too.
#[must_use]
pub(crate) fn compute_disclosure_waste(
    traces: &[Trace],
    operational: &GreenSummary,
    detect_config: &DetectConfig,
) -> DisclosureWaste {
    let accounted = operational.accounted_io_ops;
    let app_energy = operational.application_energy_kwh();
    let operational_gco2 = operational.co2.as_ref().map_or(0.0, |r| r.operational_gco2);
    let operational_avoidable_gco2 = operational.co2.as_ref().map_or(0.0, |r| r.avoidable.mid);

    let (canonical, canonical_accounted) =
        compute_canonical_avoidable(traces, detect_config, &operational.unaccounted_spans);
    let canonical_io = canonical.total;
    // An estimated host figure covers the region-resolved spans only, so its
    // canonical leg takes the resolved pair, as `build_waste_figure` does.
    let unknown = unknown_by_kind(&operational.unaccounted_spans);
    let sql = operational.total_sql_io_ops;
    let msg = operational.total_messaging_io_ops;
    let database = build_db_waste_tiers(
        operational,
        (sql, canonical.sql),
        (sql.saturating_sub(unknown[0]), canonical_accounted.sql),
    );
    let messaging = build_msg_waste_tiers(
        operational,
        (msg, canonical.messaging),
        (
            msg.saturating_sub(unknown[2]),
            canonical_accounted.messaging,
        ),
    );
    let hosts = CanonicalHostLegs::of([database.as_ref(), messaging.as_ref()]);
    // Bounds exist only under the uncertainty model this binary publishes.
    let bounded_co2 = operational
        .co2
        .as_ref()
        .filter(|r| r.uncertainty_model == UNCERTAINTY_MODEL);
    let canonical_bounds = bounded_co2.and_then(|r| {
        let share = |gco2: f64| avoidable_share(gco2, canonical_accounted.total, accounted);
        Some((
            share(r.operational_gco2_low?) + hosts.gco2_low,
            share(r.operational_gco2_high?) + hosts.gco2_high,
        ))
    });
    let (canonical_low, canonical_high) = canonical_bounds.unzip();
    let (operational_low, operational_high) = bounded_co2
        .map(|r| (r.avoidable.low, r.avoidable.high))
        .unzip();

    DisclosureWaste {
        canonical: AvoidableTier {
            n_plus_one_threshold: DISCLOSURE_N_PLUS_ONE_THRESHOLD,
            avoidable_io_ops: canonical_io,
            avoidable_kwh: avoidable_share(app_energy, canonical_accounted.total, accounted)
                + hosts.kwh,
            avoidable_gco2: avoidable_share(operational_gco2, canonical_accounted.total, accounted)
                + hosts.gco2,
            avoidable_gco2_low: canonical_low,
            avoidable_gco2_high: canonical_high,
        },
        operational: AvoidableTier {
            n_plus_one_threshold: detect_config.n_plus_one_threshold,
            avoidable_io_ops: operational.avoidable_io_ops,
            avoidable_kwh: operational.avoidable_energy_kwh(),
            avoidable_gco2: operational_avoidable_gco2,
            avoidable_gco2_low: operational_low,
            avoidable_gco2_high: operational_high,
        },
        database,
        messaging,
    }
}

/// Sum of the canonical waste legs of the host blocks inside the totals, and
/// the bounds of the carbon leg. Each host block bounds its own leg by the
/// factor of its model, and the bounds of the hosts add up. The operational
/// legs are already in `co2.avoidable` and [`GreenSummary::avoidable_energy_kwh`].
#[derive(Default)]
struct CanonicalHostLegs {
    kwh: f64,
    gco2: f64,
    gco2_low: f64,
    gco2_high: f64,
}

impl CanonicalHostLegs {
    fn of(blocks: [Option<&DisclosureDbWaste>; 2]) -> Self {
        blocks
            .into_iter()
            .flatten()
            .filter(|b| b.in_totals)
            .fold(Self::default(), |acc, b| {
                let gco2 = b.canonical_waste_gco2.unwrap_or(0.0);
                let bounds = Bounds::of(gco2, host_factor(&b.model));
                Self {
                    kwh: acc.kwh + b.canonical_waste_kwh,
                    gco2: acc.gco2 + gco2,
                    gco2_low: acc.gco2_low + bounds.low,
                    gco2_high: acc.gco2_high + bounds.high,
                }
            })
    }
}

/// The figure fields both waste twins share, borrowed from either.
struct WasteTierInput<'a> {
    energy_kwh: f64,
    model: &'a str,
    waste_kwh: f64,
    waste_gco2: Option<f64>,
    energy_gco2: Option<f64>,
    in_totals: bool,
    placement: Option<HostPlacement>,
}

/// Both tiers from one window figure. The canonical tier reuses the same
/// energy with the ratio recomputed at the canonical threshold. Its gCO₂
/// scales the ratio-independent `energy_gco2` base, so an operator
/// threshold that zeroes the operational figure cannot zero the canonical
/// carbon leg.
///
/// `ops` is `(total, canonical avoidable)` over every span, the ratio a
/// measured or declared host serving them all is priced at. `accounted` is
/// the same pair over the region-resolved spans an estimate covers.
fn build_waste_tiers(
    figure: &WasteTierInput<'_>,
    ops: (usize, usize),
    accounted: (usize, usize),
) -> DisclosureDbWaste {
    let (total, canonical_avoidable) = if figure.model == crate::report::DB_WASTE_MODEL_ESTIMATED {
        accounted
    } else {
        ops
    };
    #[allow(clippy::cast_precision_loss)] // counts, far below 2^53
    let canonical_ratio = if total == 0 {
        0.0
    } else {
        (canonical_avoidable as f64 / total as f64).min(1.0)
    };
    DisclosureDbWaste {
        energy_kwh: figure.energy_kwh,
        model: figure.model.to_string(),
        operational_waste_kwh: figure.waste_kwh,
        operational_waste_gco2: figure.waste_gco2,
        canonical_waste_kwh: figure.energy_kwh * canonical_ratio,
        energy_gco2: figure.energy_gco2,
        canonical_waste_gco2: figure.energy_gco2.map(|g| g * canonical_ratio),
        in_totals: figure.in_totals,
        placement: figure.placement,
    }
}

/// The [`WasteTierInput`] of a database or messaging figure, two types that
/// carry the same fields.
macro_rules! tier_input {
    ($figure:expr) => {
        WasteTierInput {
            energy_kwh: $figure.energy_kwh,
            model: &$figure.model,
            waste_kwh: $figure.waste_kwh,
            waste_gco2: $figure.waste_gco2,
            energy_gco2: $figure.energy_gco2,
            in_totals: $figure.in_totals,
            placement: $figure.placement,
        }
    };
}

fn build_db_waste_tiers(
    operational: &GreenSummary,
    ops: (usize, usize),
    accounted: (usize, usize),
) -> Option<DisclosureDbWaste> {
    let db = operational.database_waste.as_ref()?;
    Some(build_waste_tiers(&tier_input!(db), ops, accounted))
}

fn build_msg_waste_tiers(
    operational: &GreenSummary,
    ops: (usize, usize),
    accounted: (usize, usize),
) -> Option<crate::report::DisclosureMsgWaste> {
    let mw = operational.messaging_waste.as_ref()?;
    Some(build_waste_tiers(&tier_input!(mw), ops, accounted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::score::carbon::{CarbonEstimate, CarbonReport};
    use crate::test_helpers::{make_n_plus_one_events, make_trace};

    fn detect_config(n_plus_one_threshold: u32) -> DetectConfig {
        let mut cfg = DetectConfig::from(&Config::default());
        cfg.n_plus_one_threshold = n_plus_one_threshold;
        cfg
    }

    /// Anti-gaming invariant: the canonical avoidable count is identical
    /// whether the operator's threshold is sensitive (2) or so high it finds
    /// nothing (50). The 6-occurrence fixture yields `6 - 1 = 5` avoidable
    /// ops at the canonical threshold regardless.
    #[test]
    fn canonical_avoidable_independent_of_operational_threshold() {
        let traces = vec![make_trace(make_n_plus_one_events())];

        let none = UnaccountedSpans::new();
        let (low, low_accounted) = compute_canonical_avoidable(&traces, &detect_config(2), &none);
        let (high, _) = compute_canonical_avoidable(&traces, &detect_config(50), &none);

        assert_eq!(
            low, high,
            "canonical count must not depend on operator config"
        );
        assert_eq!(low.total, 5);
        assert_eq!(low.sql, 5);
        assert_eq!(low_accounted, low);
    }

    /// The canonical numerator takes out at most as many ops as the
    /// `(trace, service)` pair left in the unknown bucket, of the finding's
    /// own kind, while the count keeps them all. Another service or another
    /// kind takes nothing out.
    #[test]
    fn canonical_accounted_leaves_out_ops_with_no_region() {
        let traces = vec![make_trace(make_n_plus_one_events())];
        let unknown = |service: &str, counts: [usize; 3]| {
            UnaccountedSpans::from([(
                "trace-1".to_string(),
                std::collections::BTreeMap::from([(service.to_string(), counts)]),
            )])
        };
        let accounted = |unaccounted: &UnaccountedSpans| {
            compute_canonical_avoidable(&traces, &detect_config(50), unaccounted)
                .1
                .total
        };
        // The 6 SQL spans of the N+1, 5 of them avoidable.
        let (ops, all_out) = compute_canonical_avoidable(
            &traces,
            &detect_config(50),
            &unknown("order-svc", [6, 0, 0]),
        );
        assert_eq!(ops.total, 5);
        assert_eq!(all_out, AvoidableIoOps::default());
        assert_eq!(accounted(&unknown("order-svc", [2, 0, 0])), 3);
        assert_eq!(accounted(&unknown("order-svc", [0, 3, 0])), 5);
        assert_eq!(accounted(&unknown("billing-svc", [6, 0, 0])), 5);
    }

    /// With the operator threshold at 50 the operational tier sees zero
    /// avoidable, while the canonical tier still reports the waste with its
    /// energy and carbon shares.
    #[test]
    fn disclosure_waste_keeps_canonical_when_operational_hidden() {
        let traces = vec![make_trace(make_n_plus_one_events())];
        let operational = GreenSummary {
            total_io_ops: 6,
            avoidable_io_ops: 0,
            accounted_io_ops: 6,
            energy_kwh: 2.0,
            co2: Some(CarbonReport {
                total: CarbonEstimate::sci_numerator(12.0),
                avoidable: CarbonEstimate::operational_ratio(0.0),
                operational_gco2: 12.0,
                operational_gco2_low: None,
                operational_gco2_high: None,
                embodied_gco2: 0.0,
                transport_gco2: None,
                database_gco2: None,
                messaging_gco2: None,
                sci_per_trace: None,
                functional_unit: String::new(),
                uncertainty_model: String::new(),
                energy_models: Vec::new(),
            }),
            ..GreenSummary::disabled(0)
        };

        let waste = compute_disclosure_waste(&traces, &operational, &detect_config(50));

        // Operator tier is empty (threshold 50 finds nothing).
        assert_eq!(waste.operational.n_plus_one_threshold, 50);
        assert_eq!(waste.operational.avoidable_io_ops, 0);
        assert!(waste.operational.avoidable_gco2.abs() < 1e-12);
        assert!(waste.operational.avoidable_kwh.abs() < 1e-12);

        // Canonical tier still reports the waste: 5 ops out of 6 accounted.
        assert_eq!(waste.canonical.n_plus_one_threshold, 2);
        assert_eq!(waste.canonical.avoidable_io_ops, 5);
        // 12.0 gCO2 * (5 / 6)
        assert!((waste.canonical.avoidable_gco2 - 10.0).abs() < 1e-9);
        // 2.0 kWh * (5 / 6)
        assert!((waste.canonical.avoidable_kwh - (2.0 * 5.0 / 6.0)).abs() < 1e-9);
    }

    /// Same anti-gaming property for the database block: an operator
    /// threshold that hides every finding zeroes the operational figure
    /// but the canonical tier recomputes the SQL ratio at the pinned
    /// threshold against the same energy.
    #[test]
    fn disclosure_database_waste_recomputes_canonical_ratio() {
        let traces = vec![make_trace(make_n_plus_one_events())];
        let mut operational = GreenSummary::disabled(6);
        operational.total_sql_io_ops = 6;
        operational.database_waste = Some(crate::report::DatabaseWaste {
            energy_kwh: 1.2,
            waste_kwh: 0.0,
            waste_gco2: None,
            // gCO2 of the whole energy: the base the canonical carbon
            // leg scales, unaffected by the zeroed operational ratio.
            energy_gco2: Some(6.0),
            region: None,
            sql_waste_ratio: 0.0,
            model: "alumet_rapl".to_string(),
            in_totals: true,
            placement: Some(HostPlacement::Dedicated),
        });

        let waste = compute_disclosure_waste(&traces, &operational, &detect_config(50));

        let db = waste.database.expect("database tiers");
        assert_eq!(db.model, "alumet_rapl");
        // The host flags ride along unchanged.
        assert!(db.in_totals);
        assert_eq!(db.placement, Some(HostPlacement::Dedicated));
        assert!((db.energy_kwh - 1.2).abs() < 1e-12);
        // Operator threshold 50 finds nothing: operational waste is zero.
        assert!(db.operational_waste_kwh.abs() < 1e-12);
        // Canonical: 5 avoidable SQL of 6 total SQL against 1.2 kWh.
        assert!((db.canonical_waste_kwh - 1.2 * 5.0 / 6.0).abs() < 1e-9);
        // The canonical carbon leg is unaffected by the zeroed operator ratio:
        // 6.0 gCO2 of energy × the canonical 5/6 ratio.
        assert!((db.canonical_waste_gco2.expect("carbon leg") - 5.0).abs() < 1e-9);
    }

    /// In-total hosts are priced at their own subsystem ratio, never at the
    /// all-operations ratio of the application pool, and the canonical
    /// legs do not move with the operator threshold.
    #[test]
    fn in_total_hosts_add_their_own_legs_to_both_tiers() {
        let traces = vec![make_trace(make_n_plus_one_events())];
        let host = |energy_kwh: f64, waste_kwh: f64, energy_gco2: f64, waste_gco2: f64| {
            crate::report::DatabaseWaste {
                energy_kwh,
                waste_kwh,
                waste_gco2: Some(waste_gco2),
                energy_gco2: Some(energy_gco2),
                region: Some("eu-west-3".to_string()),
                sql_waste_ratio: 0.0,
                model: "alumet_rapl".to_string(),
                in_totals: true,
                placement: Some(HostPlacement::Dedicated),
            }
        };
        let db = host(1.2, 1.0, 6.0, 5.0);
        let broker = host(0.6, 0.15, 3.0, 0.75);
        let operational = GreenSummary {
            total_io_ops: 10,
            avoidable_io_ops: 6,
            accounted_io_ops: 10,
            accounted_avoidable_io_ops: 6,
            total_sql_io_ops: 6,
            total_messaging_io_ops: 4,
            // 2.0 kWh of services plus both hosts.
            energy_kwh: 3.8,
            co2: Some(CarbonReport {
                total: CarbonEstimate::sci_numerator(21.0),
                avoidable: CarbonEstimate::operational_ratio(12.95),
                operational_gco2: 12.0,
                operational_gco2_low: None,
                operational_gco2_high: None,
                embodied_gco2: 0.0,
                transport_gco2: None,
                database_gco2: Some(6.0),
                messaging_gco2: Some(3.0),
                sci_per_trace: None,
                functional_unit: String::new(),
                uncertainty_model: String::new(),
                energy_models: Vec::new(),
            }),
            database_waste: Some(db.clone()),
            messaging_waste: Some(crate::report::MessagingWaste {
                energy_kwh: broker.energy_kwh,
                waste_kwh: broker.waste_kwh,
                waste_gco2: broker.waste_gco2,
                energy_gco2: broker.energy_gco2,
                region: broker.region,
                messaging_waste_ratio: 0.25,
                model: broker.model,
                in_totals: true,
                placement: broker.placement,
            }),
            ..GreenSummary::disabled(0)
        };

        let low = compute_disclosure_waste(&traces, &operational, &detect_config(2));
        let high = compute_disclosure_waste(&traces, &operational, &detect_config(50));

        // Canonical: 5 of 10 ops on the 2.0 kWh application pool, plus the
        // database at the canonical SQL ratio 5/6. The fixture has no
        // publish span, so the broker's canonical leg is zero. Pricing the
        // whole 3.8 kWh at the all-ops ratio would give 1.9.
        assert!((low.canonical.avoidable_kwh - 2.0).abs() < 1e-9);
        assert!((low.canonical.avoidable_gco2 - 11.0).abs() < 1e-9);
        assert!((low.canonical.avoidable_kwh - high.canonical.avoidable_kwh).abs() < 1e-15);
        assert!((low.canonical.avoidable_gco2 - high.canonical.avoidable_gco2).abs() < 1e-15);
        // Operational: 6 of 10 on the application pool plus each host's
        // own operational waste. Its gCO2 is co2.avoidable as scored.
        assert!((low.operational.avoidable_kwh - (1.2 + 1.0 + 0.15)).abs() < 1e-9);
        assert!((low.operational.avoidable_gco2 - 12.95).abs() < 1e-12);

        // A host figure outside the totals adds no leg.
        let mut outside = operational;
        outside.energy_kwh = 2.0;
        outside.database_waste.as_mut().unwrap().in_totals = false;
        outside.messaging_waste.as_mut().unwrap().in_totals = false;
        let waste = compute_disclosure_waste(&traces, &outside, &detect_config(2));
        assert!((waste.canonical.avoidable_kwh - 1.0).abs() < 1e-9);
        assert!((waste.canonical.avoidable_gco2 - 6.0).abs() < 1e-9);
        assert!((waste.operational.avoidable_kwh - 1.2).abs() < 1e-9);
    }

    /// A window with one declared database host, for the bounds tests. The 6
    /// SQL spans of the N+1 make the canonical ratio 5 / 6, so the host's
    /// canonical carbon leg is 5 gCO2 of its 6.
    fn bounded_summary(in_totals: bool, uncertainty_model: &str) -> GreenSummary {
        use crate::report::DB_WASTE_MODEL_SPECPOWER;
        let mut avoidable = CarbonEstimate::operational_ratio(8.0);
        avoidable.low = 0.7;
        avoidable.high = 30.0;
        GreenSummary {
            total_io_ops: 6,
            accounted_io_ops: 6,
            total_sql_io_ops: 6,
            energy_kwh: 2.0,
            co2: Some(CarbonReport {
                total: CarbonEstimate::sci_numerator(18.0),
                avoidable,
                operational_gco2: 10.0,
                operational_gco2_low: Some(1.0),
                operational_gco2_high: Some(100.0),
                embodied_gco2: 0.0,
                transport_gco2: None,
                database_gco2: Some(6.0),
                messaging_gco2: None,
                sci_per_trace: None,
                functional_unit: String::new(),
                uncertainty_model: uncertainty_model.to_string(),
                energy_models: Vec::new(),
            }),
            database_waste: Some(crate::report::DatabaseWaste {
                energy_kwh: 1.2,
                waste_kwh: 0.2,
                waste_gco2: Some(1.0),
                energy_gco2: Some(6.0),
                region: Some("eu-west-3".to_string()),
                sql_waste_ratio: 0.0,
                model: DB_WASTE_MODEL_SPECPOWER.to_string(),
                in_totals,
                placement: Some(HostPlacement::Dedicated),
            }),
            ..GreenSummary::disabled(0)
        }
    }

    fn bounds_of(tier: &AvoidableTier) -> (f64, f64) {
        (
            tier.avoidable_gco2_low.expect("low bound"),
            tier.avoidable_gco2_high.expect("high bound"),
        )
    }

    /// The operational tier takes the bounds of `co2.avoidable` as scored.
    /// The canonical tier rescales the operational bounds at the canonical
    /// share, then adds each in-total host leg divided or multiplied by the
    /// factor of that host's model, so a declared host keeps its one-sided
    /// ceiling.
    #[test]
    fn canonical_tier_bounds_scale_the_operational_bounds_and_add_host_legs() {
        use crate::report::DB_WASTE_MODEL_SPECPOWER;
        let traces = vec![make_trace(make_n_plus_one_events())];
        let operational = bounded_summary(true, UNCERTAINTY_MODEL);

        let waste = compute_disclosure_waste(&traces, &operational, &detect_config(2));

        let factor = host_factor(DB_WASTE_MODEL_SPECPOWER);
        let db_canonical = waste
            .database
            .as_ref()
            .and_then(|db| db.canonical_waste_gco2)
            .expect("database carbon leg");
        let (low, high) = bounds_of(&waste.canonical);
        // The canonical ratio is 5 of 6 accounted ops on the application pool.
        assert!(
            (low - (avoidable_share(1.0, 5, 6) + db_canonical / factor.low)).abs() < 1e-9,
            "{low}"
        );
        assert!(
            (high - (avoidable_share(100.0, 5, 6) + db_canonical * factor.high)).abs() < 1e-9,
            "{high}"
        );
        // The declared ceiling widens the low side more than the high side.
        assert!(factor.low > factor.high);
        let mid = waste.canonical.avoidable_gco2;
        assert!(low <= mid && mid <= high, "{low} {mid} {high}");

        // The operational tier is the avoidable estimate of the report.
        assert_eq!(bounds_of(&waste.operational), (0.7, 30.0));

        // A host outside the totals adds no leg to either bound.
        let outside = bounded_summary(false, UNCERTAINTY_MODEL);
        let waste = compute_disclosure_waste(&traces, &outside, &detect_config(2));
        let (low, high) = bounds_of(&waste.canonical);
        assert!((low - avoidable_share(1.0, 5, 6)).abs() < 1e-9, "{low}");
        assert!((high - avoidable_share(100.0, 5, 6)).abs() < 1e-9, "{high}");
    }

    /// Without bounds of the current model the tiers carry none, rather than
    /// a bracket made up from the mid value: no carbon report, a report from
    /// before the bounds, another model, or a report missing either
    /// operational bound.
    #[test]
    fn a_window_without_bounds_archives_none() {
        let traces = vec![make_trace(make_n_plus_one_events())];
        let no_co2 = GreenSummary {
            co2: None,
            ..bounded_summary(true, UNCERTAINTY_MODEL)
        };
        let without = |strip: fn(&mut CarbonReport)| {
            let mut summary = bounded_summary(true, UNCERTAINTY_MODEL);
            strip(summary.co2.as_mut().unwrap());
            summary
        };
        // The operational tier reads `co2.avoidable`, so a report missing an
        // operational bound still bounds it (`Some`), and the others do not.
        let windows = [
            ("no co2", no_co2, None),
            ("empty model", bounded_summary(true, ""), None),
            (
                "other model",
                bounded_summary(true, "another_model_v2"),
                None,
            ),
            (
                "no operational low",
                without(|co2| co2.operational_gco2_low = None),
                Some((0.7, 30.0)),
            ),
            (
                "no operational high",
                without(|co2| co2.operational_gco2_high = None),
                Some((0.7, 30.0)),
            ),
        ];
        for (name, operational, operational_bounds) in &windows {
            let waste = compute_disclosure_waste(&traces, operational, &detect_config(2));
            assert_eq!(waste.canonical.avoidable_gco2_low, None, "{name}");
            assert_eq!(waste.canonical.avoidable_gco2_high, None, "{name}");
            let (low, high) = operational_bounds.unzip();
            assert_eq!(waste.operational.avoidable_gco2_low, low, "{name}");
            assert_eq!(waste.operational.avoidable_gco2_high, high, "{name}");
        }
    }

    /// The canonical host legs add up host by host, each bounded by the
    /// factor of its own model: a measured Alumet host keeps a low bound
    /// close to its figure and widens the high side, a declared broker the
    /// reverse. A host outside the totals adds nothing.
    #[test]
    fn canonical_host_legs_add_each_host_at_its_own_factor() {
        use crate::report::BROKER_WASTE_MODEL_SPECPOWER;
        use crate::score::carbon::CO2_MODEL_ALUMET;
        let host = |model: &str, gco2: f64, in_totals: bool| DisclosureDbWaste {
            model: model.to_string(),
            canonical_waste_kwh: gco2 / 10.0,
            canonical_waste_gco2: Some(gco2),
            in_totals,
            ..DisclosureDbWaste::default()
        };
        let database = host(CO2_MODEL_ALUMET, 4.0, true);
        let broker = host(BROKER_WASTE_MODEL_SPECPOWER, 2.0, true);
        let measured = host_factor(CO2_MODEL_ALUMET);
        let declared = host_factor(BROKER_WASTE_MODEL_SPECPOWER);
        assert!(measured.low < measured.high, "{measured:?}");
        assert!(declared.low > declared.high, "{declared:?}");

        let legs = CanonicalHostLegs::of([Some(&database), Some(&broker)]);
        assert!((legs.kwh - 0.6).abs() < 1e-12);
        assert!((legs.gco2 - 6.0).abs() < 1e-12);
        let low = 4.0 / measured.low + 2.0 / declared.low;
        let high = 4.0 * measured.high + 2.0 * declared.high;
        assert!((legs.gco2_low - low).abs() < 1e-12, "{}", legs.gco2_low);
        assert!((legs.gco2_high - high).abs() < 1e-12, "{}", legs.gco2_high);

        let outside = host(BROKER_WASTE_MODEL_SPECPOWER, 2.0, false);
        let legs = CanonicalHostLegs::of([Some(&database), Some(&outside)]);
        assert!((legs.gco2_low - 4.0 / measured.low).abs() < 1e-12);
        assert!((legs.gco2_high - 4.0 * measured.high).abs() < 1e-12);
    }

    #[test]
    fn db_waste_tiers_zero_sql_yields_zero_canonical() {
        // total_sql_io_ops == 0: the canonical ratio is 0, so both canonical
        // legs collapse to zero without dividing by zero.
        let mut operational = GreenSummary::disabled(0);
        operational.total_sql_io_ops = 0;
        operational.database_waste = Some(crate::report::DatabaseWaste {
            energy_kwh: 1.0,
            waste_kwh: 0.0,
            waste_gco2: None,
            energy_gco2: Some(3.0),
            region: None,
            sql_waste_ratio: 0.0,
            model: "estimated".to_string(),
            in_totals: false,
            placement: None,
        });
        let db = build_db_waste_tiers(&operational, (0, 0), (0, 0)).expect("tiers");
        assert!(db.canonical_waste_kwh.abs() < 1e-12);
        assert!(db.canonical_waste_gco2.expect("carbon leg").abs() < 1e-12);
    }

    /// A clean service with a region and a service with none running a
    /// 10-call N+1: the estimated database figure covers the clean SQL energy
    /// only, so its canonical leg is 0, not that energy at 9 / 20.
    #[test]
    fn estimated_db_canonical_leg_leaves_out_ops_with_no_region() {
        use crate::test_helpers::make_sql_event;
        use std::sync::Arc;
        let sql =
            |trace: &str, service: &str, region: Option<&str>, target: fn(usize) -> String| {
                (0..10)
                    .map(|i| {
                        let mut e = make_sql_event(
                            trace,
                            &format!("{trace}{i}"),
                            &target(i),
                            "2025-07-10T14:32:01.001Z",
                        );
                        e.service = Arc::from(service);
                        e.cloud_region = region.map(Arc::from);
                        e
                    })
                    .collect::<Vec<_>>()
            };
        // Ten distinct tables on A, one template ten times on B.
        let traces = vec![
            make_trace(sql("ta", "a", Some("eu-west-3"), |i| {
                format!("SELECT * FROM a{i}")
            })),
            make_trace(sql("tb", "b", None, |i| {
                format!("SELECT * FROM b WHERE id = {i}")
            })),
        ];
        let ctx = crate::score::carbon::CarbonContext::default();
        let (_, operational, _) = crate::score::score_green(&traces, Vec::new(), Some(&ctx));
        assert_eq!(
            operational
                .database_waste
                .as_ref()
                .map(|d| d.model.as_str()),
            Some(crate::report::DB_WASTE_MODEL_ESTIMATED)
        );

        let waste = compute_disclosure_waste(&traces, &operational, &detect_config(50));
        assert_eq!(waste.canonical.avoidable_io_ops, 9);
        assert!(waste.canonical.avoidable_kwh.abs() < 1e-15);
        let db = waste.database.expect("database tiers");
        assert!(
            db.canonical_waste_kwh.abs() < 1e-15,
            "{}",
            db.canonical_waste_kwh
        );
    }
}
