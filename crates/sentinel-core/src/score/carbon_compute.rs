//! Single-pass carbon scoring over a batch of traces. Produces the
//! [`CarbonReport`], the per-region breakdown, and the multi-region flag.
//!
//! The main entry point is [`compute_carbon_report`]. Everything else in
//! this module is a per-span helper that keeps the hot loop in
//! [`process_span_for_carbon`] readable.

use std::collections::BTreeMap;

use crate::correlate::Trace;
use crate::detect::Finding;

use super::carbon::{
    CarbonContext, CarbonReport, ENERGY_PER_IO_OP_KWH, GENERIC_PUE, IntensitySource,
    RealTimeProvider, RegionBreakdown, energy_coefficient, extract_hostname,
    hourly_profile_for_region_lower, is_valid_region_id, lookup_region_lower, per_op_gco2,
    resolve_region,
};
use super::carbon_profiles;
use super::region_breakdown::{
    RegionAccumulator, UncertaintyInputs, build_region_breakdowns, finalize_carbon_report,
    select_co2_model_tag, sort_regions_by_co2_desc,
};
use super::uncertainty::{Bounds, Factor, combine, energy_factor, intensity_factor, pue_factor};

/// `trace_id` to service to the number of that service's spans left in the
/// unknown bucket (no region, or folded by the region cap), per I/O kind in
/// [`io_kind_slot`] order. Those spans sit outside `accounted_io_ops`, so the
/// avoidable numerator takes out at most as many ops of the same kind.
pub(crate) type UnaccountedSpans = BTreeMap<String, BTreeMap<String, [usize; 3]>>;

/// Slot of an I/O kind in an [`UnaccountedSpans`] count: SQL, HTTP, messaging.
pub(crate) const fn io_kind_slot(event_type: &crate::event::EventType) -> usize {
    match event_type {
        crate::event::EventType::Sql => 0,
        crate::event::EventType::HttpOut => 1,
        crate::event::EventType::Messaging => 2,
    }
}

/// Maximum number of distinct regions allowed in a single scoring pass.
///
/// Caps `compute_carbon_report`'s per-region `BTreeMap` to prevent memory
/// exhaustion from attacker-controlled `cloud.region` values. 256 is far
/// beyond any realistic cloud deployment footprint. Overflow events are
/// folded into the synthetic `unknown` bucket.
const MAX_REGIONS: usize = 256;

/// Mutable state threaded through the span-processing loop in
/// [`compute_carbon_report`]. Broken out so the per-span and
/// per-region helpers can take a single `&mut` argument instead of
/// 5 separate ones.
#[derive(Default)]
struct CarbonRunState {
    per_region: BTreeMap<String, RegionAccumulator>,
    per_service: BTreeMap<String, ServiceCarbonAccumulator>,
    unknown_ops: usize,
    /// The `(trace, service)` counts behind `unknown_ops`, see [`UnaccountedSpans`].
    unaccounted: UnaccountedSpans,
    /// Region-resolved SQL and messaging spans, the populations
    /// `sql_energy_kwh` and `messaging_energy_kwh` cover.
    sql_ops: usize,
    messaging_ops: usize,
    overflow_warned: bool,
    total_transport_gco2: f64,
    multi_region_active: bool,
    /// Energy of the region-resolved SQL spans (the same population as
    /// `energy_kwh`/`co2`). Feeds the estimated `database_waste`.
    sql_energy_kwh: f64,
    /// Operational gCO₂ of the region-resolved SQL spans.
    sql_gco2: f64,
    /// Same pair for messaging spans, feeding the estimated
    /// `messaging_waste`.
    messaging_energy_kwh: f64,
    messaging_gco2: f64,
    /// Operational gCO₂ of the region-resolved spans per energy group, the
    /// input of the operational bounds.
    uncertainty: GroupAccumulator,
}

/// The energy path of a span. Spans of one group share the energy
/// coefficient, so their errors move together and the group is bounded as
/// one term.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum EnergyGroup {
    Proxy,
    ProxyCalibrated,
    Measured(&'static str),
}

/// Operational gCO₂ of one group, with the widest PUE and intensity factors
/// seen among its spans.
struct GroupSums {
    gco2: f64,
    intensity: Factor,
    pue: Factor,
}

/// Widest of two factors, by their high side.
fn wider(a: Factor, b: Factor) -> Factor {
    if b.high > a.high { b } else { a }
}

/// Per-group sums of a window. At most seven keys (two proxy groups and
/// the five measured tags), so one lookup per span stays cheap.
#[derive(Default)]
struct GroupAccumulator(BTreeMap<EnergyGroup, GroupSums>);

impl GroupAccumulator {
    /// Add one region-resolved span to its group.
    fn record(
        &mut self,
        measured_model: Option<&'static str>,
        calibrated: bool,
        op_co2: f64,
        intensity: &SpanIntensity<'_>,
        pue: f64,
    ) {
        let group = match measured_model {
            Some(tag) => EnergyGroup::Measured(tag),
            None if calibrated => EnergyGroup::ProxyCalibrated,
            None => EnergyGroup::Proxy,
        };
        let sums = self.0.entry(group).or_insert(GroupSums {
            gco2: 0.0,
            intensity: Factor::ONE,
            pue: Factor::ONE,
        });
        sums.gco2 += op_co2;
        sums.intensity = wider(sums.intensity, intensity_factor(intensity.source));
        sums.pue = wider(sums.pue, pue_factor(pue));
    }

    /// Bounds of the operational term: each group bounded by its combined
    /// energy, PUE and intensity factor, the groups summed. `mid` is the
    /// window's `operational_gco2`, which sums the same spans per region.
    fn operational_bounds(&self, operational_gco2: f64) -> Bounds {
        let sum = self
            .0
            .iter()
            .map(|(group, sums)| {
                let (measured, calibrated) = match *group {
                    EnergyGroup::Proxy => (None, false),
                    EnergyGroup::ProxyCalibrated => (None, true),
                    EnergyGroup::Measured(tag) => (Some(tag), false),
                };
                let k = combine(&[
                    energy_factor(measured, calibrated),
                    sums.pue,
                    sums.intensity,
                ]);
                Bounds::of(sums.gco2, k)
            })
            .fold(Bounds::default(), Bounds::plus);
        Bounds {
            mid: operational_gco2,
            ..sum
        }
    }

    /// Energy model tags of the groups, sorted and without duplicates. A
    /// proxy group takes `proxy_tag(calibrated)`.
    fn energy_models(&self, proxy_tag: impl Fn(bool) -> &'static str) -> Vec<String> {
        let mut tags: Vec<String> = self
            .0
            .keys()
            .map(|group| match *group {
                EnergyGroup::Proxy => proxy_tag(false),
                EnergyGroup::ProxyCalibrated => proxy_tag(true),
                EnergyGroup::Measured(tag) => tag,
            })
            .map(str::to_string)
            .collect();
        tags.sort_unstable();
        tags.dedup();
        tags
    }
}

/// Per-service energy and carbon accumulated during scoring. Feeds
/// `GreenSummary.per_service_*`. See design doc 09.
#[derive(Default)]
pub(super) struct ServiceCarbonAccumulator {
    pub energy_kwh: f64,
    pub operational_gco2: f64,
    /// First region observed for the service. Later spans keep this
    /// region even if `cloud_region` differs.
    pub region: String,
    /// Best measured energy source observed across this service's spans
    /// (Scaphandre RAPL or cloud `SPECpower`). `None` when only proxy
    /// spans were seen, in which case the consumer falls back to the
    /// window-level model tag (which already carries the `+cal` suffix
    /// when calibration is active).
    pub measured_model: Option<&'static str>,
    /// Spans whose energy was resolved by a measured backend, not the
    /// proxy fallback.
    pub measured_ops: u64,
    /// Total spans processed for this service (measured + proxy).
    pub total_ops: u64,
}

/// Precedence between two measured energy sources observed on different
/// spans of the same service. Alumet RAPL outranks Scaphandre RAPL,
/// which outranks Kepler, which outranks Redfish BMC, which
/// outranks cloud `SPECpower`.
/// `None` is the absorbing identity (any `Some` wins).
///
/// Real-time Electricity Maps intensity is absent from this ranking
/// because it lives on the orthogonal intensity axis (`I` in `E × I`).
/// It is selected at the aggregate report level by
/// [`region_breakdown::select_co2_model_tag`], not per-span.
#[inline]
fn higher_fidelity_measured(
    current: Option<&'static str>,
    incoming: Option<&'static str>,
) -> Option<&'static str> {
    #[inline]
    fn rank(tag: &str) -> u8 {
        match tag {
            super::carbon::CO2_MODEL_ALUMET => 5,
            super::carbon::CO2_MODEL_SCAPHANDRE => 4,
            super::carbon::CO2_MODEL_KEPLER => 3,
            super::carbon::CO2_MODEL_REDFISH => 2,
            super::carbon::CO2_MODEL_CLOUD_SPECPOWER => 1,
            _ => 0,
        }
    }
    match (current, incoming) {
        (None, x) | (x, None) => x,
        (Some(a), Some(b)) => Some(if rank(a) >= rank(b) { a } else { b }),
    }
}

/// Per-span intensity lookup result: pre-cached profile references + the
/// flat annual intensity + PUE fallback, all derived once to feed the
/// hot-path intensity selection without repeat `HashMap` probes.
///
/// `custom_profile` is a borrow into the user-supplied profile map
/// (lifetime tied to `ctx.custom_hourly_profiles`). `embedded_profile`
/// is a `HourlyProfileRef<'static>` built from the `'static` table
/// constants in [`carbon_profiles`]. The two types expose the same
/// `intensity_at` / `is_monthly` API but are not interchangeable, so
/// each gets its own field.
struct SpanRegionContext<'a> {
    region_key: Option<String>,
    region_ref: &'a str,
    custom_profile: Option<&'a carbon_profiles::HourlyProfile>,
    embedded_profile: Option<carbon_profiles::HourlyProfileRef<'static>>,
    annual_intensity: f64,
    pue: f64,
}

/// Outputs of [`compute_carbon_report`].
pub(super) struct CarbonComputeOutputs {
    pub report: Option<CarbonReport>,
    pub regions: Vec<RegionBreakdown>,
    pub multi_region_active: bool,
    pub per_service: BTreeMap<String, ServiceCarbonAccumulator>,
    pub window_model: &'static str,
    /// Whether calibration factors rescaled the proxy energy of any
    /// span, whatever the window tag says.
    pub calibrated: bool,
    /// I/O ops whose region was resolved (`total_io_ops` minus the
    /// unknown-region bucket). Denominator of the avoidable-CO₂ ratio,
    /// surfaced so the disclosure path can rescale avoidable at a
    /// canonical threshold without a second carbon pass.
    pub accounted_io_ops: usize,
    /// The avoidable ops whose spans resolved a region, total and per
    /// subsystem: the numerators `accounted_io_ops`, `accounted_sql_io_ops`
    /// and `accounted_messaging_io_ops` pair with, so a service with no
    /// region cannot charge its waste to the energy of the services that
    /// have one.
    pub accounted_avoidable: super::AvoidableIoOps,
    /// Region-resolved SQL spans, the population `sql_energy_kwh` covers.
    pub accounted_sql_io_ops: usize,
    /// Region-resolved messaging spans, the population
    /// `messaging_energy_kwh` covers.
    pub accounted_messaging_io_ops: usize,
    /// The unknown-bucket counts left out of both, for the canonical
    /// disclosure tier. Empty when every span resolved a region, or none did.
    pub unaccounted: UnaccountedSpans,
    /// Energy of the window's region-resolved SQL spans.
    pub sql_energy_kwh: f64,
    /// Operational gCO₂ of the region-resolved SQL spans.
    pub sql_gco2: f64,
    /// Energy of the window's region-resolved messaging spans.
    pub messaging_energy_kwh: f64,
    /// Operational gCO₂ of the region-resolved messaging spans.
    pub messaging_gco2: f64,
}

/// Compute carbon report, per-region breakdown, and multi-region flag.
/// Single-pass over spans with interleaved hourly/measured/proxy paths.
/// See `docs/design/05-GREENOPS-AND-CARBON.md` for the full algorithm.
pub(super) fn compute_carbon_report(
    traces: &[Trace],
    ctx: &CarbonContext,
    total_io_ops: usize,
    findings: &[Finding],
    avoidable: super::AvoidableIoOps,
) -> CarbonComputeOutputs {
    // Multi-region flag seeded from config, then updated from span
    // attributes during the main loop below.
    let mut state = CarbonRunState {
        multi_region_active: !ctx.service_regions.is_empty(),
        ..Default::default()
    };

    // Empty-traces early return: no events means nothing meaningful to report.
    // Still propagate the config-based multi_region_active so that an empty
    // batch with a configured service_regions map is consistent with a
    // non-empty batch from the same config.
    if traces.is_empty() {
        return CarbonComputeOutputs {
            report: None,
            regions: Vec::new(),
            multi_region_active: state.multi_region_active,
            per_service: BTreeMap::new(),
            window_model: "",
            calibrated: false,
            accounted_io_ops: 0,
            accounted_avoidable: super::AvoidableIoOps::default(),
            accounted_sql_io_ops: 0,
            accounted_messaging_io_ops: 0,
            unaccounted: UnaccountedSpans::new(),
            sql_energy_kwh: 0.0,
            sql_gco2: 0.0,
            messaging_energy_kwh: 0.0,
            messaging_gco2: 0.0,
        };
    }

    for trace in traces {
        for span in &trace.spans {
            process_span_for_carbon(&mut state, span, ctx);
        }
    }

    let accounted_io_ops = total_io_ops.saturating_sub(state.unknown_ops);
    let accounted_avoidable = if state.unaccounted.is_empty() {
        avoidable
    } else if accounted_io_ops == 0 {
        // Nothing resolved a region, so every share is 0: skip the recount
        // and keep the map off the live cell and the archive.
        state.unaccounted.clear();
        super::AvoidableIoOps::default()
    } else {
        super::accounted_avoidable_io_ops(findings, &state.unaccounted)
    };
    let (mut regions, flags, operational_gco2) =
        build_region_breakdowns(state.per_region, state.unknown_ops);
    let model = select_co2_model_tag(flags);
    let uncertainty = UncertaintyInputs {
        operational: state.uncertainty.operational_bounds(operational_gco2),
        energy_models: state
            .uncertainty
            .energy_models(|calibrated| flags.proxy_tag(calibrated)),
    };
    let report = finalize_carbon_report(
        traces.len(),
        operational_gco2,
        state.total_transport_gco2,
        total_io_ops,
        accounted_avoidable.total,
        state.unknown_ops,
        ctx.embodied_per_request_gco2,
        model,
        uncertainty,
    );
    sort_regions_by_co2_desc(&mut regions);
    CarbonComputeOutputs {
        report: Some(report),
        regions,
        multi_region_active: state.multi_region_active,
        per_service: state.per_service,
        window_model: model,
        calibrated: flags.any_calibrated(),
        accounted_io_ops,
        accounted_avoidable,
        accounted_sql_io_ops: state.sql_ops,
        accounted_messaging_io_ops: state.messaging_ops,
        unaccounted: state.unaccounted,
        sql_energy_kwh: state.sql_energy_kwh,
        sql_gco2: state.sql_gco2,
        messaging_energy_kwh: state.messaging_energy_kwh,
        messaging_gco2: state.messaging_gco2,
    }
}

/// Single-span update for the main scoring loop. Resolves the region,
/// intensity, and energy, then accumulates the per-op CO₂ into the
/// right bucket of `state.per_region`. Unknown-region and capped-region
/// cases bump `state.unknown_ops`. The multi-region flag is updated in
/// the same pass.
fn process_span_for_carbon(
    state: &mut CarbonRunState,
    span: &crate::normalize::NormalizedEvent,
    ctx: &CarbonContext,
) {
    // Detect multi-region by span attribute in the same pass.
    if span.event.cloud_region.is_some() {
        state.multi_region_active = true;
    }
    let (energy_kwh, measured_model, calibrated) = resolve_span_energy(span, ctx);
    let Some(region_ctx) = resolve_span_region(span, ctx, state) else {
        return;
    };
    let intensity = resolve_span_intensity(span, &region_ctx, ctx);
    let op_co2 = per_op_gco2(energy_kwh, intensity.value, region_ctx.pue);
    state.uncertainty.record(
        measured_model,
        calibrated,
        op_co2,
        &intensity,
        region_ctx.pue,
    );
    // SQL share for the estimated database_waste, accumulated after the
    // region gate so it covers the same population as `energy_kwh` and
    // `co2` and stays a true subset of the report totals.
    match span.event.event_type {
        crate::event::EventType::Sql => {
            state.sql_energy_kwh += energy_kwh;
            state.sql_gco2 += op_co2;
            state.sql_ops += 1;
        }
        crate::event::EventType::Messaging => {
            state.messaging_energy_kwh += energy_kwh;
            state.messaging_gco2 += op_co2;
            state.messaging_ops += 1;
        }
        crate::event::EventType::HttpOut => {}
    }

    let region_ref = region_ctx.region_ref;
    let pue = region_ctx.pue;
    let intensity_value = intensity.value;
    let service_key = span.event.service.as_ref();
    // Lowercase the per-service region to align with `per_region` keys.
    // `region_ctx.region_key` is Some when the raw `region_ref` carried
    // uppercase bytes, None when it was already lowercase ASCII.
    let service_region = region_ctx
        .region_key
        .as_deref()
        .unwrap_or(region_ref)
        .to_string();

    accumulate_span_into_region(
        &mut state.per_region,
        region_ctx,
        op_co2,
        &intensity,
        measured_model,
        calibrated,
    );

    let svc = state
        .per_service
        .entry(service_key.to_string())
        .or_insert_with(|| ServiceCarbonAccumulator {
            energy_kwh: 0.0,
            operational_gco2: 0.0,
            region: service_region,
            measured_model: None,
            measured_ops: 0,
            total_ops: 0,
        });
    svc.energy_kwh += energy_kwh;
    svc.operational_gco2 += op_co2;
    svc.measured_model = higher_fidelity_measured(svc.measured_model, measured_model);
    svc.total_ops += 1;
    if measured_model.is_some() {
        svc.measured_ops += 1;
    }

    state.total_transport_gco2 +=
        network_transport_contribution(span, region_ref, intensity_value, pue, ctx);
}

/// Count a span in the unknown bucket, under its `(trace, service)` and kind.
fn record_unaccounted(state: &mut CarbonRunState, span: &crate::normalize::NormalizedEvent) {
    state.unknown_ops += 1;
    let services = match state.unaccounted.get_mut(span.event.trace_id.as_str()) {
        Some(services) => services,
        None => state
            .unaccounted
            .entry(span.event.trace_id.clone())
            .or_default(),
    };
    let counts = match services.get_mut(span.event.service.as_ref()) {
        Some(counts) => counts,
        None => services.entry(span.event.service.to_string()).or_default(),
    };
    counts[io_kind_slot(&span.event.event_type)] += 1;
}

/// Resolve the region for a span, apply the cardinality cap, and
/// pre-cache the profile references + annual intensity + PUE. Returns
/// `None` when the region is unresolvable or the cap rejected it, the span
/// then counted in `unknown_ops` by [`record_unaccounted`].
fn resolve_span_region<'a>(
    span: &'a crate::normalize::NormalizedEvent,
    ctx: &'a CarbonContext,
    state: &mut CarbonRunState,
) -> Option<SpanRegionContext<'a>> {
    let Some(region_ref) = resolve_region(&span.event, ctx) else {
        record_unaccounted(state, span);
        return None;
    };

    // Defense-in-depth invariant. All regions reaching this loop should
    // have been validated at the ingestion boundary (is_valid_region_id
    // in ingest/otlp.rs and ingest/json.rs) or rejected at config load.
    // Assert the invariant in debug builds so any future ingestion gap
    // fails loudly in test/dev instead of silently reopening log-forging.
    debug_assert!(
        is_valid_region_id(region_ref),
        "unvalidated region '{region_ref}' reached compute_carbon_report; \
         ingestion boundary should have sanitized it"
    );

    // Probe-before-allocate. We still need to allocate the lowercase key
    // for the accumulator lookup because the accumulator is a
    // BTreeMap<String, _>, but we can skip the allocation for the cap
    // check by comparing against `needs_lowercase`.
    let needs_lowercase = region_ref.bytes().any(|b| b.is_ascii_uppercase());
    let region_key: Option<String> = if needs_lowercase {
        Some(region_ref.to_ascii_lowercase())
    } else {
        None
    };
    let region_key_borrow: &str = region_key.as_deref().unwrap_or(region_ref);

    // Region cardinality cap check.
    if state.per_region.len() >= MAX_REGIONS && !state.per_region.contains_key(region_key_borrow) {
        record_unaccounted(state, span);
        if !state.overflow_warned {
            tracing::debug!(
                "Region cardinality cap ({MAX_REGIONS}) exceeded; \
                 additional distinct regions folded into 'unknown'."
            );
            state.overflow_warned = true;
        }
        return None;
    }

    // Single-probe: look up the profile reference once and reuse it for
    // the "has profile?" check, the PUE fallback, and the intensity
    // read, avoiding redundant `HashMap` probes on the hot path.
    let custom_profile = ctx
        .custom_hourly_profiles
        .as_ref()
        .and_then(|m| m.get(region_key_borrow));

    // Look up annual intensity + PUE. Regions not in the table get
    // (0.0, generic_pue) so their CO₂ from annual intensity is zero but
    // they still produce a breakdown row. When a custom hourly profile
    // or real-time intensity exists for an out-of-table region, a
    // generic PUE is used so the intensity is not zeroed by pue=0.
    let has_realtime = ctx
        .real_time_intensity
        .as_ref()
        .is_some_and(|rt| rt.contains_key(region_key_borrow));
    let (annual_intensity, pue) = lookup_region_lower(region_key_borrow).unwrap_or_else(|| {
        let fallback_pue = if custom_profile.is_some() || has_realtime {
            GENERIC_PUE
        } else {
            0.0
        };
        (0.0, fallback_pue)
    });

    let embedded_profile = if custom_profile.is_none() {
        hourly_profile_for_region_lower(region_key_borrow)
    } else {
        None
    };

    Some(SpanRegionContext {
        region_key,
        region_ref,
        custom_profile,
        embedded_profile,
        annual_intensity,
        pue,
    })
}

/// Output of [`resolve_span_intensity`]: the chosen value, its source
/// tag, and (when source is `RealTime`) the optional `Electricity Maps`
/// estimation metadata that should be propagated into the per-region
/// breakdown.
struct SpanIntensity<'a> {
    value: f64,
    source: IntensitySource,
    realtime_estimated: Option<bool>,
    realtime_estimation_method: Option<&'a str>,
    realtime_provider: Option<RealTimeProvider>,
}

/// Pick the best-available intensity (g/kWh) + its source tag for a
/// single span. Precedence: real-time (Electricity Maps over RTE `éCO2mix`,
/// merged per region before scoring) > custom
/// hourly > embedded hourly > flat annual.
///
/// Mirrors `resolve_hourly_intensity` in carbon.rs but uses the
/// pre-cached profile refs from [`SpanRegionContext`] to avoid
/// redundant `HashMap` probes on the hot path.
fn resolve_span_intensity<'a>(
    span: &crate::normalize::NormalizedEvent,
    region_ctx: &SpanRegionContext<'_>,
    ctx: &'a CarbonContext,
) -> SpanIntensity<'a> {
    // Real-time intensity from Electricity Maps takes highest precedence.
    let region_key_borrow: &str = region_ctx
        .region_key
        .as_deref()
        .unwrap_or(region_ctx.region_ref);
    let real_time_val = ctx
        .real_time_intensity
        .as_ref()
        .and_then(|rt| rt.get(region_key_borrow));
    if let Some(entry) = real_time_val {
        return SpanIntensity {
            value: entry.gco2_per_kwh,
            source: IntensitySource::RealTime,
            realtime_estimated: entry.is_estimated,
            realtime_estimation_method: entry.estimation_method.as_deref(),
            realtime_provider: Some(entry.provider),
        };
    }

    let region_has_hourly = ctx.use_hourly_profiles
        && (region_ctx.custom_profile.is_some() || region_ctx.embedded_profile.is_some());
    if !region_has_hourly {
        return SpanIntensity {
            value: region_ctx.annual_intensity,
            source: IntensitySource::Annual,
            realtime_estimated: None,
            realtime_estimation_method: None,
            realtime_provider: None,
        };
    }

    // Hourly intensity lookup. parse_utc_hour returns None for non-UTC
    // offsets and non-ISO-8601 shapes, in which case we fall back to the
    // flat annual intensity rather than silently using a default hour.
    let Some(hour) = crate::time::parse_utc_hour(&span.event.timestamp) else {
        return SpanIntensity {
            value: region_ctx.annual_intensity,
            source: IntensitySource::Annual,
            realtime_estimated: None,
            realtime_estimation_method: None,
            realtime_provider: None,
        };
    };
    let month_opt = crate::time::parse_utc_month(&span.event.timestamp);

    if let Some(cp) = region_ctx.custom_profile {
        let val = cp.intensity_at(hour, month_opt);
        let src = if cp.is_monthly() {
            IntensitySource::MonthlyHourly
        } else {
            IntensitySource::Hourly
        };
        return SpanIntensity {
            value: val,
            source: src,
            realtime_estimated: None,
            realtime_estimation_method: None,
            realtime_provider: None,
        };
    }
    if let Some(ep) = region_ctx.embedded_profile {
        let val = ep.intensity_at(hour, month_opt);
        let src = if ep.is_monthly() {
            IntensitySource::MonthlyHourly
        } else {
            IntensitySource::Hourly
        };
        return SpanIntensity {
            value: val,
            source: src,
            realtime_estimated: None,
            realtime_estimation_method: None,
            realtime_provider: None,
        };
    }

    // Invariant: region_has_hourly implies custom or embedded is Some.
    // This branch is unreachable.
    debug_assert!(false, "region_has_hourly was true but no profile found");
    SpanIntensity {
        value: region_ctx.annual_intensity,
        source: IntensitySource::Annual,
        realtime_estimated: None,
        realtime_estimation_method: None,
        realtime_provider: None,
    }
}

/// Pick the best-available energy (kWh) for a single span and report
/// whether it came from a measured snapshot and whether a calibration
/// factor was applied. A measured entry replaces the proxy model
/// (calibrated or not) on the same perimeter, the emitting service's host.
/// If no snapshot entry exists, the proxy model is used with optional
/// per-operation weighting, or a calibrated per-service figure that
/// replaces it (see `CalibrationData::proxy_energy_kwh`).
fn resolve_span_energy(
    span: &crate::normalize::NormalizedEvent,
    ctx: &CarbonContext,
) -> (f64, Option<&'static str>, bool) {
    let weight = if ctx.per_operation_coefficients {
        energy_coefficient(&span.event)
    } else {
        1.0
    };
    let calibrated_energy_kwh = ctx.calibration.as_ref().and_then(|cal| {
        cal.proxy_energy_kwh(&span.event.service, weight, ctx.per_operation_coefficients)
    });
    let calibrated = calibrated_energy_kwh.is_some();
    let proxy_energy_kwh = calibrated_energy_kwh.unwrap_or(ENERGY_PER_IO_OP_KWH * weight);
    let (energy_kwh, measured_model) = match &ctx.energy_snapshot {
        Some(snapshot) => match snapshot.get(span.event.service.as_ref()) {
            Some(entry) => (entry.energy_per_op_kwh, Some(entry.model_tag)),
            None => (proxy_energy_kwh, None),
        },
        None => (proxy_energy_kwh, None),
    };
    (energy_kwh, measured_model, calibrated)
}

/// Add the per-span CO₂ contribution to the right accumulator bucket.
/// Three allocation paths on the hot loop to minimize per-span work
/// when the region key is already lowercased and present.
fn accumulate_span_into_region(
    per_region: &mut BTreeMap<String, RegionAccumulator>,
    region_ctx: SpanRegionContext<'_>,
    op_co2: f64,
    intensity: &SpanIntensity<'_>,
    measured_model: Option<&'static str>,
    calibrated: bool,
) {
    let SpanRegionContext {
        region_key,
        region_ref,
        ..
    } = region_ctx;
    // Obtain or insert the accumulator. Three paths to minimize
    // allocations on the hot per-span loop:
    //   1. region_key is Some: the lowercase key is already allocated,
    //      so entry() moves the owned String into the map.
    //   2. region_key is None AND key exists: single get_mut() with a
    //      borrowed &str, zero allocation.
    //   3. region_key is None AND key absent: allocate once via
    //      entry(region_ref.to_string()).
    let acc = if let Some(lowered) = region_key {
        per_region.entry(lowered).or_default()
    } else if let Some(existing) = per_region.get_mut(region_ref) {
        existing
    } else {
        per_region.entry(region_ref.to_string()).or_default()
    };
    acc.co2_gco2 += op_co2;
    acc.total_ops += 1;
    acc.intensity_sum_per_op += intensity.value;
    if intensity.source > acc.max_intensity_source {
        acc.max_intensity_source = intensity.source;
    }
    // Capture Electricity Maps estimation metadata when the source is
    // RealTime. All spans of one batch share the same per-tick snapshot
    // of `ctx.real_time_intensity`, so every span for the same region
    // carries the identical metadata. Last-write-wins is therefore a
    // degenerate equality: the loop converges immediately. We compare
    // before re-allocating the `Option<String>` so the cost stays at
    // O(1 alloc) per region per batch instead of O(spans).
    if intensity.source == IntensitySource::RealTime {
        acc.realtime_estimated = intensity.realtime_estimated;
        acc.realtime_provider = intensity.realtime_provider;
        if acc.realtime_estimation_method.as_deref() != intensity.realtime_estimation_method {
            acc.realtime_estimation_method =
                intensity.realtime_estimation_method.map(str::to_string);
        }
    }
    match measured_model {
        Some(super::carbon::CO2_MODEL_ALUMET) => acc.any_alumet = true,
        Some(super::carbon::CO2_MODEL_SCAPHANDRE) => acc.any_scaphandre = true,
        Some(super::carbon::CO2_MODEL_KEPLER) => acc.any_kepler_ebpf = true,
        Some(super::carbon::CO2_MODEL_REDFISH) => acc.any_redfish_bmc = true,
        Some(super::carbon::CO2_MODEL_CLOUD_SPECPOWER) => acc.any_cloud_specpower = true,
        _ => {
            if calibrated {
                acc.any_calibrated = true;
            }
        }
    }
}

/// Compute the network transport CO₂ contribution for a single span.
/// Always accounted, so this returns 0 only when the span is not an
/// HTTP-out call with a `response_size_bytes`, the callee's region is
/// unmapped in `ctx.service_regions`, or caller and callee share a
/// region (cross-region traffic only).
fn network_transport_contribution(
    span: &crate::normalize::NormalizedEvent,
    caller_region: &str,
    intensity_used: f64,
    pue: f64,
    ctx: &CarbonContext,
) -> f64 {
    // No setting gates the term, so two reports of the same traffic
    // always carry the same transport figure.
    if span.event.event_type != crate::event::EventType::HttpOut {
        return 0.0;
    }
    let Some(bytes) = span.event.response_size_bytes else {
        return 0.0;
    };
    // Probe-before-allocate: only lowercase the hostname when it contains
    // uppercase bytes (same pattern as region keys).
    let callee_region = extract_hostname(&span.event.target)
        .and_then(|host| {
            if host.bytes().any(|b| b.is_ascii_uppercase()) {
                ctx.service_regions.get(&host.to_ascii_lowercase())
            } else {
                ctx.service_regions.get(host)
            }
        })
        .map(String::as_str);
    let Some(callee) = callee_region else {
        return 0.0;
    };
    if caller_region.eq_ignore_ascii_case(callee) {
        return 0.0;
    }
    // `bytes` is the response body only (request body is not available
    // in standard OTel HTTP semantic conventions). We use the caller's
    // grid intensity and PUE as a proxy for the network infrastructure's
    // actual grid mix, which is distributed and unknown. Documented in
    // LIMITATIONS.md.
    // Use the constant, not the context field, so no code path can make
    // two disclosures scale the same traffic differently.
    let transport_energy = bytes as f64 * crate::score::carbon::DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH;
    transport_energy * intensity_used * pue
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::uncertainty::{K_E_IO_PROXY, K_I_ANNUAL_TABLE, K_PUE_GENERIC};

    fn intensity(source: IntensitySource) -> SpanIntensity<'static> {
        SpanIntensity {
            value: 100.0,
            source,
            realtime_estimated: None,
            realtime_estimation_method: None,
            realtime_provider: None,
        }
    }

    /// One proxy group whose spans split the wide factors between them: a
    /// real-time intensity with the generic PUE, then an annual intensity
    /// with a provider PUE. The group takes the widest intensity and the
    /// widest PUE each on its own, whatever the span order, and bounds its
    /// summed gCO₂ once.
    #[test]
    fn a_group_takes_the_widest_intensity_and_pue_of_its_spans() {
        let widest = combine(&[
            Factor::symmetric(K_E_IO_PROXY),
            Factor::symmetric(K_PUE_GENERIC),
            Factor::symmetric(K_I_ANNUAL_TABLE),
        ]);
        let provider_pue = 1.1;
        for annual_first in [false, true] {
            let mut spans = vec![
                (IntensitySource::RealTime, GENERIC_PUE),
                (IntensitySource::Annual, provider_pue),
            ];
            if annual_first {
                spans.reverse();
            }
            let mut groups = GroupAccumulator::default();
            for (source, pue) in spans {
                groups.record(None, false, 2.0, &intensity(source), pue);
            }
            let bounds = groups.operational_bounds(4.0);
            assert!((bounds.mid - 4.0).abs() < 1e-12);
            assert!(
                (bounds.low - 4.0 / widest.low).abs() < 1e-12,
                "{annual_first}: {bounds:?}"
            );
            assert!(
                (bounds.high - 4.0 * widest.high).abs() < 1e-12,
                "{annual_first}: {bounds:?}"
            );
        }
    }
}
