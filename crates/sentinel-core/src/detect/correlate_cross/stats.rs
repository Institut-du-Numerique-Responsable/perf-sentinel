//! Statistics behind the cross-trace correlator: a stratified
//! event-coincidence test and the Benjamini-Hochberg / Benjamini-Yekutieli
//! false-discovery-rate adjustment.
//!
//! The test follows the event coincidence analysis of Donges et al. (2016):
//! under the null hypothesis the targets fall independently and uniformly
//! inside the observation window, and a source coincides when at least one
//! target lands within `lag` after it. Strata cut the window into
//! [`STRATUM_MS`] slices so that a burst inside one slice cannot inflate the
//! expectation of the whole window.
//!
//! Everything here is a pure function over numbers, no I/O and no state.

use std::f64::consts::{EULER_GAMMA, FRAC_1_SQRT_2, FRAC_2_SQRT_PI};

/// Width of one stratum in milliseconds. A judgement: narrow enough that a
/// burst stays inside one stratum, wide enough that a stratum holds several
/// sources.
pub const STRATUM_MS: u64 = 30_000;

/// Largest source count solved by the exact dynamic programme. Above it the
/// tail comes from a normal approximation with continuity correction.
pub const EXACT_MAX_SOURCES: u32 = 200;

/// One stratum of the observation window, with the targets of the next one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stratum {
    /// Source occurrences inside this stratum.
    pub sources: u32,
    /// Target occurrences inside this stratum.
    pub targets: u32,
    /// Elapsed width of this stratum in milliseconds. The most recent
    /// stratum is usually partial, so this can be below [`STRATUM_MS`].
    pub width_ms: u64,
    /// Target occurrences of the following stratum, which a source near the
    /// end of this one still reaches. `0` for the most recent stratum.
    pub next_targets: u32,
    /// Elapsed width of the following stratum. `0` for the most recent one.
    pub next_width_ms: u64,
}

/// Outcome of [`eca_test`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EcaOutcome {
    /// Expected number of coinciding sources under the null hypothesis.
    pub expected: f64,
    /// Probability of at least the observed number of coincidences under the
    /// null hypothesis.
    pub p_value: f64,
    /// `true` when the p-value rests on an approximation (normal tail, or a
    /// stratum with more sources than fit `lag_ms` apart) or on a null that
    /// cannot produce the observation.
    pub approximate: bool,
}

/// How the false discovery rate is controlled across the tested pairs. Both
/// methods need p-values that do not err low, which bursts of sources counted
/// out of order break.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FdrMethod {
    /// Benjamini-Hochberg, valid for independent or positively dependent tests.
    #[default]
    #[serde(alias = "BH")]
    Bh,
    /// Benjamini-Yekutieli, valid under any dependence and more conservative
    /// by the harmonic factor of the family size.
    #[serde(alias = "BY")]
    By,
}

impl FdrMethod {
    /// The lowercase name used in the config file and on `/api/config`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bh => "bh",
            Self::By => "by",
        }
    }
}

/// Probability that one source of the stratum has at least one target within
/// `lag_ms` after it.
///
/// The second factor covers the targets of the next stratum, which a source
/// near the end of this one still reaches. Without it such a coincidence would
/// have probability zero under the null and the p-value would collapse to 0.
#[must_use]
pub fn coincidence_probability(stratum: &Stratum, lag_ms: u64) -> f64 {
    let lag = lag_ms as f64;
    let width = stratum.width_ms as f64;
    let next_width = stratum.next_width_ms as f64;
    // A zero-width stratum is a point: every target coincides.
    let inside = if width > 0.0 {
        (lag / width).min(1.0)
    } else {
        1.0
    };
    let across = if width > 0.0 && next_width > 0.0 {
        (lag * lag / (2.0 * width * next_width)).min(1.0)
    } else {
        0.0
    };
    1.0 - (1.0 - inside).powf(f64::from(stratum.targets))
        * (1.0 - across).powf(f64::from(stratum.next_targets))
}

/// Event-coincidence test over the strata of a window.
///
/// `observed` is the number of sources with at least one target within
/// `lag_ms`. It is capped at the number of sources.
#[must_use]
pub fn eca_test(strata: &[Stratum], lag_ms: u64, observed: u32) -> EcaOutcome {
    let probs: Vec<f64> = strata
        .iter()
        .map(|s| coincidence_probability(s, lag_ms))
        .collect();
    let total: u64 = strata.iter().map(|s| u64::from(s.sources)).sum();
    let expected: f64 = strata
        .iter()
        .zip(&probs)
        .map(|(s, p)| f64::from(s.sources) * p)
        .sum();
    // More sources than fit `lag_ms` apart, so two windows overlap. Only a flag:
    // p does not change, and fewer sources can overlap unseen. Not Donges Eq. 17
    // (sources spaced much more widely): sources `lag_ms` apart have disjoint
    // windows, and the tail then errs high without it. Exceptions in design 04.
    let overlap = strata
        .iter()
        .any(|s| s.sources >= 2 && u64::from(s.sources - 1).saturating_mul(lag_ms) >= s.width_ms);
    let observed = observed.min(u32::try_from(total).unwrap_or(u32::MAX));

    if observed == 0 {
        return EcaOutcome {
            expected,
            p_value: 1.0,
            approximate: overlap,
        };
    }
    // A coincidence the null cannot produce is no evidence of anything.
    if expected <= 0.0 {
        return EcaOutcome {
            expected,
            p_value: 1.0,
            approximate: true,
        };
    }
    if total <= u64::from(EXACT_MAX_SOURCES) {
        let per_source: Vec<f64> = strata
            .iter()
            .zip(&probs)
            .flat_map(|(s, &p)| std::iter::repeat_n(p, s.sources as usize))
            .collect();
        return EcaOutcome {
            expected,
            p_value: upper_tail_exact(&per_source, observed),
            approximate: overlap,
        };
    }
    let variance: f64 = strata
        .iter()
        .zip(&probs)
        .map(|(s, p)| f64::from(s.sources) * p * (1.0 - p))
        .sum();
    EcaOutcome {
        expected,
        p_value: upper_tail_normal(observed, expected, variance),
        approximate: true,
    }
}

/// `P(X >= k)` for a sum of independent Bernoulli variables, by a dynamic
/// programme truncated at `k`: O(`probs.len()` * `k`).
fn upper_tail_exact(probs: &[f64], k: u32) -> f64 {
    let k = k as usize;
    let mut dist = vec![0.0_f64; k + 1];
    dist[0] = 1.0;
    for &q in probs {
        // State `k` is absorbing ("at least k"). Descending order reads the
        // old `dist[j]` before it is overwritten.
        for j in (0..k).rev() {
            dist[j + 1] += dist[j] * q;
            dist[j] *= 1.0 - q;
        }
    }
    dist[k].min(1.0)
}

/// Normal approximation of `P(X >= k)` with continuity correction.
fn upper_tail_normal(k: u32, mean: f64, variance: f64) -> f64 {
    let k = f64::from(k);
    if variance > 0.0 {
        normal_upper_tail((k - 0.5 - mean) / variance.sqrt())
    } else if k <= mean {
        1.0
    } else {
        0.0
    }
}

/// Benjamini-Hochberg or Benjamini-Yekutieli q-values, in the order of the
/// input.
///
/// `family_size` is the number of hypotheses of the whole family, `m`. The
/// `m - n` hypotheses that were not tested have p = 1: they push no q-value
/// below 1, so they are never materialised. `m` is at least `p_values.len()`.
#[must_use]
pub fn q_values(p_values: &[f64], family_size: u64, method: FdrMethod) -> Vec<f64> {
    let m = family_size.max(p_values.len() as u64);
    let mut order: Vec<usize> = (0..p_values.len()).collect();
    order.sort_by(|&a, &b| p_values[a].total_cmp(&p_values[b]));
    let scale = match method {
        FdrMethod::Bh => m as f64,
        FdrMethod::By => harmonic(m) * m as f64,
    };
    let mut q = vec![1.0; p_values.len()];
    let mut running = 1.0_f64;
    // From the largest p-value down, each q-value is the minimum of its own
    // adjusted value and every larger rank's.
    for (rank, &index) in order.iter().enumerate().rev() {
        running = running.min(scale * p_values[index] / (rank + 1) as f64);
        q[index] = running;
    }
    q
}

/// The `m`-th harmonic number.
fn harmonic(m: u64) -> f64 {
    if m <= 1_000 {
        // Smallest terms first, so rounding error stays negligible.
        (1..=m).rev().map(|i| 1.0 / i as f64).sum()
    } else {
        let m = m as f64;
        m.ln() + EULER_GAMMA + 0.5 / m - 1.0 / (12.0 * m * m)
    }
}

/// Share of `p_values` at or under `alpha`, for the calibration tests.
#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
pub(super) fn rejection_rate(p_values: &[f64], alpha: f64) -> f64 {
    p_values.iter().filter(|&&p| p <= alpha).count() as f64 / p_values.len() as f64
}

/// `P(Z >= z)` for a standard normal variable, as `erfc(z / sqrt 2) / 2`.
pub(crate) fn normal_upper_tail(z: f64) -> f64 {
    if z < 0.0 {
        return 1.0 - normal_upper_tail(-z);
    }
    // The tail is below the smallest normal f64 past this point.
    if z > 38.0 {
        return 0.0;
    }
    let x = z * FRAC_1_SQRT_2;
    let erfc = if x < 2.0 {
        1.0 - erf_series(x)
    } else {
        erfc_fraction(x)
    };
    0.5 * erfc
}

/// `erf(x)` for `0 <= x < 2`. The series `2/sqrt(pi) * exp(-x^2) * sum of
/// 2^n x^(2n+1) / (2n+1)!!` has only positive terms, so nothing cancels.
fn erf_series(x: f64) -> f64 {
    let x2 = x * x;
    let mut term = x;
    let mut sum = x;
    let mut n = 0.0_f64;
    while term > sum * f64::EPSILON {
        n += 1.0;
        term *= 2.0 * x2 / (2.0 * n + 1.0);
        sum += term;
    }
    FRAC_2_SQRT_PI * (-x2).exp() * sum
}

/// `erfc(x)` for `x >= 2`, by the continued fraction
/// `exp(-x^2) / sqrt(pi) / (x + (1/2) / (x + 1 / (x + (3/2) / (x + ...))))`
/// evaluated with the modified Lentz algorithm.
fn erfc_fraction(x: f64) -> f64 {
    let mut value = x;
    let mut c = x;
    let mut d = 0.0_f64;
    for k in 1..=500_u32 {
        let a = f64::from(k) / 2.0;
        // `x >= 2` and `a > 0` keep `c` and `d` away from zero, so the
        // usual tiny-value guards of Lentz are not needed.
        d = 1.0 / (x + a * d);
        c = x + a / c;
        let delta = c * d;
        value *= delta;
        if (delta - 1.0).abs() < f64::EPSILON {
            break;
        }
    }
    0.5 * FRAC_2_SQRT_PI * (-x * x).exp() / value
}

#[cfg(test)]
// Reference vectors are kept at the digits of their source, so a transcription is easy to check.
#[allow(clippy::unreadable_literal, clippy::excessive_precision)]
mod tests {
    use super::*;

    fn s(
        sources: u32,
        targets: u32,
        width_ms: u64,
        next_targets: u32,
        next_width_ms: u64,
    ) -> Stratum {
        Stratum {
            sources,
            targets,
            width_ms,
            next_targets,
            next_width_ms,
        }
    }

    fn assert_close(got: &[f64], want: &[f64]) {
        assert_eq!(got.len(), want.len(), "{got:?} vs {want:?}");
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1e-12, "{got:?} vs {want:?}");
        }
    }

    #[test]
    fn donges_eq21_global_vector() {
        // Donges et al. 2016 Eq. 21, one stratum spanning T = 600 s, dT = 5 s.
        let o = eca_test(&[s(20, 30, 600_000, 0, 0)], 5_000, 6);
        assert!((o.expected - 4.44029151872002).abs() < 1e-9);
        assert!((o.p_value - 0.27321772999454).abs() < 1e-9);
        assert!(!o.approximate);
        let o3 = eca_test(&[s(20, 30, 600_000, 0, 0)], 5_000, 3);
        assert!((o3.p_value - 0.853648083034348).abs() < 1e-9);
    }

    #[test]
    fn small_binomial_tail_matches_closed_form() {
        let o = eca_test(&[s(3, 1, 30_000, 0, 0)], 5_000, 2);
        assert!((o.p_value - 2.0 / 27.0).abs() < 1e-12);
        assert!((o.expected - 0.5).abs() < 1e-12);
    }

    #[test]
    fn boundary_term_counts_targets_of_the_next_stratum() {
        let o = eca_test(&[s(1, 0, 30_000, 1, 30_000)], 5_000, 1);
        assert!((o.p_value - 1.0 / 72.0).abs() < 1e-12);
        assert!((o.expected - 1.0 / 72.0).abs() < 1e-12);
    }

    #[test]
    fn a_coincidence_the_null_cannot_produce_is_not_evidence() {
        let o = eca_test(&[s(1, 0, 30_000, 0, 0)], 5_000, 1);
        assert_eq!(o.p_value, 1.0);
        assert!(o.approximate);
    }

    #[test]
    fn partial_head_stratum_uses_its_elapsed_width() {
        assert!((coincidence_probability(&s(1, 1, 10_000, 0, 0), 5_000) - 0.5).abs() < 1e-12);
        // A lag longer than the stratum clamps to certainty, never above 1.
        assert_eq!(coincidence_probability(&s(1, 1, 2_000, 0, 0), 5_000), 1.0);
    }

    #[test]
    fn overlapping_source_windows_mark_approximate() {
        assert!(eca_test(&[s(7, 1, 30_000, 0, 0)], 5_000, 1).approximate); // 6 gaps of 5 s need 30 s
        assert!(!eca_test(&[s(6, 1, 30_000, 0, 0)], 5_000, 1).approximate); // 0, 5, ..., 25 s
        assert!(!eca_test(&[s(5, 1, 30_000, 0, 0)], 7_000, 1).approximate); // 0, 7, ..., 28 s
        assert!(!eca_test(&[s(2, 1, 5_001, 0, 0)], 5_000, 1).approximate); // 0 and 5 s in a head
        assert!(eca_test(&[s(2, 1, 5_000, 0, 0)], 5_000, 1).approximate); // 0 to 4.999 s only
        assert!(!eca_test(&[s(1, 1, 2_001, 0, 0)], 5_000, 1).approximate); // one source cannot overlap itself
    }

    #[test]
    fn normal_approximation_beyond_200_sources() {
        let o = eca_test(&[s(201, 10, 600_000, 0, 0)], 5_000, 25);
        assert!(o.approximate);
        assert!((o.p_value - 0.0149558099328).abs() < 1e-6); // normal with continuity correction
        assert!((o.p_value - 0.0195492822263).abs() < 0.01); // exact binomial tail
    }

    #[test]
    fn zero_observed_has_p_one() {
        assert_eq!(eca_test(&[s(5, 5, 30_000, 0, 0)], 5_000, 0).p_value, 1.0);
    }

    #[test]
    fn normal_upper_tail_matches_reference() {
        for (z, want) in [
            (0.0, 0.5),
            (-1.0, 0.8413447460685429),
            (1.0, 0.15865525393145705),
            (1.959963984540054, 0.025),
            (3.0, 0.0013498980316300957),
            (5.0, 2.866515718791945e-07),
            (10.0, 7.619853024160593e-24),
            (37.0, 5.725571222525138e-300),
        ] {
            assert!(
                ((normal_upper_tail(z) - want) / want).abs() < 1e-9,
                "z = {z}"
            );
        }
    }

    #[test]
    fn bh_and_by_q_values_vector() {
        let p = [0.01, 0.04, 0.03, 0.005];
        assert_close(&q_values(&p, 4, FdrMethod::Bh), &[0.02, 0.04, 0.04, 0.02]);
        assert_close(&q_values(&p, 10, FdrMethod::Bh), &[0.05, 0.1, 0.1, 0.05]);
        assert_close(
            &q_values(&p, 4, FdrMethod::By),
            &[
                0.041666666666666667,
                0.083333333333333333,
                0.083333333333333333,
                0.041666666666666667,
            ],
        );
    }

    #[test]
    fn q_values_cap_at_one_and_keep_input_order() {
        assert_close(&q_values(&[0.9, 1.0], 2, FdrMethod::Bh), &[1.0, 1.0]);
        assert_close(&q_values(&[], 5, FdrMethod::Bh), &[]);
    }

    #[test]
    fn q_values_handle_a_family_of_a_hundred_million() {
        assert_close(&q_values(&[1e-12], 100_000_000, FdrMethod::Bh), &[1e-4]);
        assert_close(
            &q_values(&[1e-12], 100_000_000, FdrMethod::By),
            &[0.00189978964138539],
        );
    }

    #[test]
    fn harmonic_number_is_accurate() {
        assert_eq!(harmonic(1), 1.0);
        assert!((harmonic(4) - 25.0 / 12.0).abs() < 1e-12);
        assert!((harmonic(1_001) - 7.486469861549346).abs() < 1e-12);
        assert!((harmonic(10_000) - 9.787606036044382).abs() < 1e-12);
    }

    /// Seeded Monte Carlo runs of the test on synthetic streams. They pin the
    /// behaviour that the pinned vectors above cannot: calibration under the
    /// null, and what a shared load spike does to the global and stratified
    /// nulls. A failure here means a wrong stratum or boundary term, not a
    /// threshold to relax.
    // Every simulated time is non-negative, so the f64 to unsigned casts keep their value.
    #[allow(clippy::cast_sign_loss)]
    mod simulation {
        use super::super::{STRATUM_MS, Stratum, eca_test, rejection_rate as rate};
        use crate::detect::correlate_cross::splitmix64;

        const SEED: u64 = 20_261_206;
        const WINDOW_MS: f64 = 600_000.0;
        const LAG_MS: u64 = 5_000;

        struct Rng(u64);

        impl Rng {
            /// Uniform on `[0, 1)` from the top 53 bits.
            fn unit(&mut self) -> f64 {
                (splitmix64(&mut self.0) >> 11) as f64 / (1_u64 << 53) as f64
            }

            fn between(&mut self, lo: f64, hi: f64) -> f64 {
                lo + (hi - lo) * self.unit()
            }
        }

        fn sorted(mut times: Vec<f64>) -> Vec<f64> {
            times.sort_by(f64::total_cmp);
            times
        }

        fn uniform(rng: &mut Rng, n: usize) -> Vec<f64> {
            sorted((0..n).map(|_| rng.between(0.0, WINDOW_MS)).collect())
        }

        /// Each event falls with probability 0.6 in one shared 60 s spike.
        fn spiky(rng: &mut Rng, n: usize) -> Vec<f64> {
            sorted(
                (0..n)
                    .map(|_| {
                        if rng.unit() < 0.6 {
                            rng.between(200_000.0, 260_000.0)
                        } else {
                            rng.between(0.0, WINDOW_MS)
                        }
                    })
                    .collect(),
            )
        }

        /// Uniform sources; each emits a target 0.1 to 3 s later with
        /// probability `frac`, and uniform targets complete the count.
        fn coupled(rng: &mut Rng, n_src: usize, n_tgt: usize, frac: f64) -> (Vec<f64>, Vec<f64>) {
            let src = uniform(rng, n_src);
            let mut tgt = Vec::with_capacity(n_tgt);
            for &t in &src {
                if rng.unit() < frac {
                    tgt.push((t + rng.between(100.0, 3_000.0)) % WINDOW_MS);
                }
            }
            while tgt.len() < n_tgt {
                tgt.push(rng.between(0.0, WINDOW_MS));
            }
            (src, sorted(tgt))
        }

        /// Sources followed by at least one target in `(t, t + LAG_MS]`.
        fn k_trigger(src: &[f64], tgt: &[f64]) -> u32 {
            let hits = src.iter().filter(|&&t| {
                let next = tgt.partition_point(|&x| x <= t);
                tgt.get(next).is_some_and(|&x| x <= t + LAG_MS as f64)
            });
            hits.count() as u32
        }

        fn global_strata(src: &[f64], tgt: &[f64]) -> Vec<Stratum> {
            vec![Stratum {
                sources: src.len() as u32,
                targets: tgt.len() as u32,
                width_ms: WINDOW_MS as u64,
                next_targets: 0,
                next_width_ms: 0,
            }]
        }

        /// 20 strata of `STRATUM_MS`, each with the targets of the next one.
        /// Strata without a source are left out, as the correlator does.
        fn stratified_strata(src: &[f64], tgt: &[f64]) -> Vec<Stratum> {
            let count = (WINDOW_MS as u64 / STRATUM_MS) as usize;
            let bucket = |times: &[f64]| {
                let mut counts = vec![0_u32; count];
                for &t in times {
                    counts[((t / STRATUM_MS as f64) as usize).min(count - 1)] += 1;
                }
                counts
            };
            let (sources, targets) = (bucket(src), bucket(tgt));
            (0..count)
                .filter(|&b| sources[b] > 0)
                .map(|b| Stratum {
                    sources: sources[b],
                    targets: targets[b],
                    width_ms: STRATUM_MS,
                    next_targets: targets.get(b + 1).copied().unwrap_or(0),
                    next_width_ms: if b + 1 < count { STRATUM_MS } else { 0 },
                })
                .collect()
        }

        /// Stratified and global p-values of `reps` draws.
        fn p_values(
            rng: &mut Rng,
            reps: usize,
            mut draw: impl FnMut(&mut Rng) -> (Vec<f64>, Vec<f64>),
        ) -> (Vec<f64>, Vec<f64>) {
            let (mut stratified, mut global) = (Vec::new(), Vec::new());
            for _ in 0..reps {
                let (src, tgt) = draw(rng);
                let k = k_trigger(&src, &tgt);
                let p = |strata: Vec<Stratum>| eca_test(&strata, LAG_MS, k).p_value;
                stratified.push(p(stratified_strata(&src, &tgt)));
                global.push(p(global_strata(&src, &tgt)));
            }
            (stratified, global)
        }

        #[test]
        fn h0_p_values_are_calibrated() {
            let mut rng = Rng(SEED);
            let (stratified, global) =
                p_values(&mut rng, 2000, |r| (uniform(r, 20), uniform(r, 30)));
            // Each bound is alpha + 3 standard errors of 2000 draws.
            for (alpha, bound) in [(0.01, 0.0167), (0.05, 0.065), (0.10, 0.12)] {
                for (name, p) in [("stratified", &stratified), ("global", &global)] {
                    let fpr = rate(p, alpha);
                    assert!(fpr <= bound, "{name} FPR {fpr} at {alpha} above {bound}");
                }
            }
        }

        #[test]
        fn shared_spike_stratified_fpr_stays_low() {
            let mut rng = Rng(SEED);
            let (stratified, global) = p_values(&mut rng, 400, |r| (spiky(r, 20), spiky(r, 30)));
            let (stratified_fpr, global_fpr) = (rate(&stratified, 0.05), rate(&global, 0.05));
            assert!(stratified_fpr <= 0.15, "stratified FPR {stratified_fpr}");
            // The global null mistakes the shared spike for coupling.
            assert!(global_fpr >= 0.5, "global FPR {global_fpr}");
        }

        #[test]
        fn coupled_streams_are_detected() {
            let mut rng = Rng(SEED);
            let (stratified, _) = p_values(&mut rng, 400, |r| coupled(r, 20, 30, 0.5));
            let power = rate(&stratified, 0.05);
            assert!(power >= 0.8, "stratified power {power}");
        }
    }
}
