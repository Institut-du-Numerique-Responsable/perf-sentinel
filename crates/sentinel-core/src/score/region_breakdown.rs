//! Per-region accumulation, folding, model-tag selection, and final
//! [`CarbonReport`] assembly. Consumed by [`super::carbon_compute`].

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::carbon::{
    self, CO2_MODEL, CO2_MODEL_ALUMET, CO2_MODEL_CLOUD_SPECPOWER, CO2_MODEL_EMAPS,
    CO2_MODEL_GRID_OPERATOR, CO2_MODEL_KEPLER, CO2_MODEL_REDFISH, CO2_MODEL_SCAPHANDRE,
    CO2_MODEL_V2, CO2_MODEL_V3, CarbonEstimate, CarbonReport, GENERIC_PUE, IntensitySource,
    REGION_STATUS_KNOWN, REGION_STATUS_OUT_OF_TABLE, REGION_STATUS_UNRESOLVED, RealTimeProvider,
    RegionBreakdown, UNKNOWN_REGION, lookup_region_lower,
};
use super::uncertainty::{Bounds, UNCERTAINTY_MODEL, embodied_factor, transport_bounds};

/// Per-region CO₂ accumulator. `intensity_sum_per_op / total_ops`
/// gives the ops-weighted mean intensity for the breakdown row.
///
/// The five measured-source bools plus the calibration flag are
/// independent observations (a single region can mix every source), so a
/// state machine or enum would not model the domain faithfully. Kept as
/// a flat flag bag with a targeted `struct_excessive_bools` allow.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)]
pub(super) struct RegionAccumulator {
    pub(super) co2_gco2: f64,
    pub(super) total_ops: usize,
    /// Sum of per-op intensities (NOT `ops * intensity`). Mean = sum / `total_ops`.
    pub(super) intensity_sum_per_op: f64,
    /// Highest-fidelity intensity source seen for this region.
    pub(super) max_intensity_source: IntensitySource,
    pub(super) any_alumet: bool,
    pub(super) any_scaphandre: bool,
    pub(super) any_kepler_ebpf: bool,
    pub(super) any_redfish_bmc: bool,
    pub(super) any_cloud_specpower: bool,
    /// Whether any span in this region used a calibrated proxy energy.
    pub(super) any_calibrated: bool,
    /// Latest `Electricity Maps` `isEstimated` flag observed for this
    /// region, captured when the source flips to `RealTime`. All spans
    /// in a single batch resolve against the same per-region snapshot,
    /// so this is constant across spans in practice.
    pub(super) realtime_estimated: Option<bool>,
    /// Latest `Electricity Maps` `estimationMethod` tag observed.
    pub(super) realtime_estimation_method: Option<String>,
    /// Live API behind the `RealTime` intensity of this region.
    pub(super) realtime_provider: Option<RealTimeProvider>,
}

/// Aggregated "which intensity sources / measured-energy backends did
/// the report see?" flags, collected in [`build_region_breakdowns`]
/// and consumed by [`select_co2_model_tag`].
///
/// The eight booleans are independent observations that can freely
/// combine (e.g. a single run can see both hourly and cloud `SPECpower`
/// at the same time), so a state machine or enum would not model the
/// domain faithfully. Kept as a flat flag bag with a targeted
/// `struct_excessive_bools` allow.
#[derive(Default, Clone, Copy)]
#[allow(clippy::struct_excessive_bools)]
pub(super) struct ReportFlags {
    any_hourly: bool,
    any_monthly_hourly: bool,
    any_alumet: bool,
    any_scaphandre: bool,
    any_kepler_ebpf: bool,
    any_redfish_bmc: bool,
    any_cloud_specpower: bool,
    any_calibrated: bool,
    any_realtime: bool,
    /// A `RealTime` region came from a grid operator feed rather than
    /// Electricity Maps.
    any_realtime_grid: bool,
}

impl ReportFlags {
    /// Whether any span used a calibrated proxy energy. Read apart from
    /// [`select_co2_model_tag`], which drops `+cal` behind a measured or
    /// real-time tag.
    pub(super) const fn any_calibrated(self) -> bool {
        self.any_calibrated
    }

    /// The proxy model tag of the window's intensity profile, calibrated or
    /// not, the label of a proxy energy group.
    pub(super) fn proxy_tag(self, calibrated: bool) -> &'static str {
        select_proxy_co2_model_tag(self.any_monthly_hourly, self.any_hourly, calibrated)
    }
}

/// Fold the per-region accumulators into a breakdown vector, collect
/// the cross-region flags needed for model-tag selection, and compute
/// the total operational CO₂. Regions whose name is not in the
/// embedded carbon table get a dedicated out-of-table row with the
/// generic PUE fallback. The synthetic "unknown" bucket is appended
/// if there are any unresolvable ops.
pub(super) fn build_region_breakdowns(
    per_region: BTreeMap<String, RegionAccumulator>,
    unknown_ops: usize,
) -> (Vec<RegionBreakdown>, ReportFlags, f64) {
    let mut regions: Vec<RegionBreakdown> = Vec::with_capacity(per_region.len() + 1);
    let mut flags = ReportFlags::default();
    let mut operational_gco2: f64 = 0.0;
    for (region, acc) in per_region {
        operational_gco2 += acc.co2_gco2;
        update_flags_from_accumulator(&mut flags, &acc);
        regions.push(build_single_region_row(region, acc));
    }
    if unknown_ops > 0 {
        tracing::debug!(
            "{unknown_ops} I/O ops had no resolvable region and were excluded \
             from operational CO₂ estimates. Set [green] default_region or \
             [green.service_regions] to attribute them."
        );
        regions.push(RegionBreakdown {
            status: REGION_STATUS_UNRESOLVED.to_string(),
            region: UNKNOWN_REGION.to_string(),
            grid_intensity_gco2_kwh: 0.0,
            pue: 0.0,
            io_ops: unknown_ops,
            co2_gco2: 0.0,
            intensity_source: IntensitySource::Annual,
            intensity_estimated: None,
            intensity_estimation_method: None,
            intensity_provider: None,
        });
    }
    (regions, flags, operational_gco2)
}

/// Merge a single accumulator's intensity source and measured-energy
/// flags into the aggregate [`ReportFlags`].
fn update_flags_from_accumulator(flags: &mut ReportFlags, acc: &RegionAccumulator) {
    match acc.max_intensity_source {
        IntensitySource::RealTime => {
            if acc
                .realtime_provider
                .is_some_and(|p| p != RealTimeProvider::ElectricityMaps)
            {
                flags.any_realtime_grid = true;
            } else {
                flags.any_realtime = true;
            }
        }
        IntensitySource::MonthlyHourly => {
            flags.any_monthly_hourly = true;
            flags.any_hourly = true;
        }
        IntensitySource::Hourly => {
            flags.any_hourly = true;
        }
        IntensitySource::Annual => {}
    }
    flags.any_alumet |= acc.any_alumet;
    flags.any_scaphandre |= acc.any_scaphandre;
    flags.any_kepler_ebpf |= acc.any_kepler_ebpf;
    flags.any_redfish_bmc |= acc.any_redfish_bmc;
    flags.any_cloud_specpower |= acc.any_cloud_specpower;
    flags.any_calibrated |= acc.any_calibrated;
}

/// Build a single `RegionBreakdown` row from a finished accumulator.
/// Known regions (present in the embedded carbon table) use the
/// canonical PUE. Out-of-table regions use the generic PUE when a
/// custom profile produced non-zero CO₂, and a zeroed row otherwise.
///
/// Takes `acc` by value so the optional `realtime_estimation_method`
/// `String` can move directly into the row instead of being cloned.
fn build_single_region_row(region: String, acc: RegionAccumulator) -> RegionBreakdown {
    if let Some((_, pue)) = lookup_region_lower(&region) {
        // Time-weighted mean intensity for display. Guaranteed non-zero
        // ops because the accumulator was only inserted after
        // incrementing total_ops.
        let mean_intensity = acc.intensity_sum_per_op / acc.total_ops as f64;
        let intensity_source = acc.max_intensity_source;
        let total_ops = acc.total_ops;
        let co2_gco2 = acc.co2_gco2;
        let (intensity_estimated, intensity_estimation_method, intensity_provider) =
            realtime_metadata_for_row(intensity_source, acc);
        return RegionBreakdown {
            status: REGION_STATUS_KNOWN.to_string(),
            region,
            grid_intensity_gco2_kwh: mean_intensity,
            pue,
            io_ops: total_ops,
            co2_gco2,
            intensity_source,
            intensity_estimated,
            intensity_estimation_method,
            intensity_provider,
        };
    }
    // Out-of-table region: name resolved but not in our table. When a
    // custom hourly profile produced non-zero CO₂ (via the generic PUE
    // fallback), report the actual accumulated values so
    // sum(regions[].co2_gco2) == operational_gco2.
    let has_co2 = acc.co2_gco2 > 0.0;
    if !has_co2 {
        tracing::debug!(
            "Region '{region}' is not in the embedded carbon table; \
             {ops} I/O ops contribute 0 to operational CO₂. \
             See docs/CONFIGURATION.md for the list of supported regions.",
            ops = acc.total_ops
        );
    }
    let mean_intensity = if acc.total_ops > 0 && has_co2 {
        acc.intensity_sum_per_op / acc.total_ops as f64
    } else {
        0.0
    };
    let pue_display = if has_co2 { GENERIC_PUE } else { 0.0 };
    let intensity_source = if has_co2 {
        acc.max_intensity_source
    } else {
        IntensitySource::Annual
    };
    let total_ops = acc.total_ops;
    let co2_gco2 = acc.co2_gco2;
    let (intensity_estimated, intensity_estimation_method, intensity_provider) =
        realtime_metadata_for_row(intensity_source, acc);
    RegionBreakdown {
        status: REGION_STATUS_OUT_OF_TABLE.to_string(),
        region,
        grid_intensity_gco2_kwh: mean_intensity,
        pue: pue_display,
        io_ops: total_ops,
        co2_gco2,
        intensity_source,
        intensity_estimated,
        intensity_estimation_method,
        intensity_provider,
    }
}

/// Surface the Electricity Maps estimation flags only when the
/// row's effective `intensity_source` is `RealTime`. Other sources
/// (annual, hourly, monthly hourly) carry no estimation metadata
/// and must serialize without the optional fields.
///
/// Consumes the accumulator so the optional `String` moves out
/// without an extra allocation.
fn realtime_metadata_for_row(
    source: IntensitySource,
    acc: RegionAccumulator,
) -> (Option<bool>, Option<String>, Option<RealTimeProvider>) {
    if source == IntensitySource::RealTime {
        // Electricity Maps stays implicit so its rows keep their earlier shape.
        let provider = acc
            .realtime_provider
            .filter(|p| *p != RealTimeProvider::ElectricityMaps);
        (
            acc.realtime_estimated,
            acc.realtime_estimation_method,
            provider,
        )
    } else {
        (None, None, None)
    }
}

/// Pick the top-level `co2.model` tag given the aggregate flags.
///
/// Precedence (most to least precise): real-time (Electricity Maps, then
/// a grid operator feed when no region used Electricity Maps), Alumet, Scaphandre,
/// Kepler, Redfish, cloud `SPECpower`, monthly/hourly proxy, annual
/// proxy. The `+cal` suffix only applies to the proxy branches. The
/// measured branches all short-circuit earlier, so the calibration flag
/// is implicitly suppressed when any measured source is active.
pub(super) fn select_co2_model_tag(flags: ReportFlags) -> &'static str {
    if flags.any_realtime {
        CO2_MODEL_EMAPS
    } else if flags.any_realtime_grid {
        CO2_MODEL_GRID_OPERATOR
    } else if flags.any_alumet {
        CO2_MODEL_ALUMET
    } else if flags.any_scaphandre {
        CO2_MODEL_SCAPHANDRE
    } else if flags.any_kepler_ebpf {
        CO2_MODEL_KEPLER
    } else if flags.any_redfish_bmc {
        CO2_MODEL_REDFISH
    } else if flags.any_cloud_specpower {
        CO2_MODEL_CLOUD_SPECPOWER
    } else {
        select_proxy_co2_model_tag(
            flags.any_monthly_hourly,
            flags.any_hourly,
            flags.any_calibrated,
        )
    }
}

/// Resolve the proxy-tier `co2.model` tag once every measured branch
/// has been ruled out by the caller.
fn select_proxy_co2_model_tag(
    monthly_hourly: bool,
    hourly: bool,
    calibrated: bool,
) -> &'static str {
    if monthly_hourly {
        if calibrated {
            carbon::CO2_MODEL_V3_CAL
        } else {
            CO2_MODEL_V3
        }
    } else if hourly {
        if calibrated {
            carbon::CO2_MODEL_V2_CAL
        } else {
            CO2_MODEL_V2
        }
    } else if calibrated {
        carbon::CO2_MODEL_V1_CAL
    } else {
        CO2_MODEL
    }
}

/// Region-blind avoidable share: `window_total` (operational CO₂ or energy)
/// scaled by the fraction of accounted I/O ops that are avoidable, clamped
/// to 1.0.
///
/// Units-neutral and shared by [`finalize_carbon_report`],
/// `GreenSummary::avoidable_energy_kwh` and the canonical-disclosure rescale
/// (`score::canonical`) so the operational and canonical avoidable figures
/// cannot drift on the formula. Callers pass the accounted avoidable ops, the
/// ones whose spans resolved a region, so both sides of the ratio cover the
/// same spans. The clamp stays as a guard.
#[must_use]
pub(crate) fn avoidable_share(
    window_total: f64,
    avoidable_io_ops: usize,
    accounted_io_ops: usize,
) -> f64 {
    if accounted_io_ops > 0 {
        let ratio = (avoidable_io_ops as f64 / accounted_io_ops as f64).min(1.0);
        window_total * ratio
    } else {
        0.0
    }
}

/// The uncertainty side of a window, built by the span loop of
/// `carbon_compute`: the bounds of the operational term, `mid` equal to
/// `operational_gco2`, and the energy model tags of its groups.
pub(super) struct UncertaintyInputs {
    pub(super) operational: Bounds,
    pub(super) energy_models: Vec<String>,
}

/// Final assembly of the [`CarbonReport`] struct: SCI v1.0 numerator
/// (E × I + M + T), avoidable CO₂ via region-blind ratio, and the
/// methodology tag that records network transport in the numerator.
/// The bounds of the operational, embodied and transport terms add up into
/// `total`, and `avoidable` takes the operational bounds at its ratio.
#[allow(clippy::too_many_arguments)]
pub(super) fn finalize_carbon_report(
    traces_len: usize,
    operational_gco2: f64,
    total_transport_gco2: f64,
    total_io_ops: usize,
    avoidable_io_ops: usize,
    unknown_ops: usize,
    embodied_per_request_gco2: f64,
    model: &'static str,
    uncertainty: UncertaintyInputs,
) -> CarbonReport {
    let UncertaintyInputs {
        operational,
        energy_models,
    } = uncertainty;
    // SCI v1.0 embodied carbon term M = traces × per-trace constant.
    // Region-independent, emitted unconditionally when we have at least
    // one trace (empty case is early-returned in the caller).
    let embodied_gco2 = traces_len as f64 * embodied_per_request_gco2;

    // Total = SCI v1.0 numerator (E × I) + M + T, summed over all analyzed
    // traces. NOT the SCI per-R intensity, that is `sci_per_trace` below.
    let total = operational
        .plus(Bounds::of(
            embodied_gco2,
            embodied_factor(embodied_per_request_gco2),
        ))
        .plus(transport_bounds(total_transport_gco2));

    // Avoidable CO₂ via region-blind ratio. Numerator and denominator both
    // exclude the unknown bucket (operational_gco2 already excludes it).
    // Embodied is NOT included in avoidable: hardware emissions are fixed
    // regardless of whether the application does N+1 queries.
    let accounted_io_ops = total_io_ops.saturating_sub(unknown_ops);
    let ratio = avoidable_share(1.0, avoidable_io_ops, accounted_io_ops);
    let avoidable = operational.scaled(ratio);

    let transport_gco2 = if total_transport_gco2 > 0.0 {
        Some(total_transport_gco2)
    } else {
        None
    };
    let total_methodology = carbon::METHODOLOGY_SCI_NUMERATOR_TRANSPORT;

    // SCI per-R intensity: the numerator divided by the functional unit
    // R = 1 trace. This is the SCI score proper. traces_len >= 1 here (the
    // empty case is early-returned in the caller), but guard defensively.
    let sci_per_trace = (traces_len > 0).then(|| {
        CarbonEstimate::from_bounds(
            total.scaled(1.0 / traces_len as f64),
            model,
            carbon::METHODOLOGY_SCI_INTENSITY,
        )
    });

    CarbonReport {
        total: CarbonEstimate::from_bounds(total, model, total_methodology),
        avoidable: CarbonEstimate::from_bounds(
            avoidable,
            model,
            carbon::METHODOLOGY_OPERATIONAL_RATIO,
        ),
        operational_gco2,
        operational_gco2_low: Some(operational.low),
        operational_gco2_high: Some(operational.high),
        embodied_gco2,
        transport_gco2,
        database_gco2: None,
        messaging_gco2: None,
        sci_per_trace,
        functional_unit: "trace".to_string(),
        uncertainty_model: UNCERTAINTY_MODEL.to_string(),
        energy_models,
    }
}

/// Sort the per-region breakdown by `co2_gco2` descending with an
/// alphabetical tiebreak. BTreeMap-based accumulation gives stable
/// f64 sums upstream. This final sort is purely cosmetic and the
/// result stays deterministic.
pub(super) fn sort_regions_by_co2_desc(regions: &mut [RegionBreakdown]) {
    regions.sort_by(|a, b| {
        b.co2_gco2
            .partial_cmp(&a.co2_gco2)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.region.cmp(&b.region))
    });
}
