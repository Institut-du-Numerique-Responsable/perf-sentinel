//! `disclose` subcommand flag contracts.

use crate::helpers::ORG_CONFIG_EXAMPLE;
use std::fs;
use std::process::Command;

#[test]
fn cli_disclose_tui_relaxes_period_flags_and_requires_terminal() {
    // `--tui` makes --intent/--confidentiality/--period-type/--from/--to/--output
    // optional. With stdout piped (no TTY) the preview exits via the terminal
    // guard (code 1), not a clap missing-argument error (code 2). Reaching the
    // guard proves clap accepted the omitted flags. --input and --org-config
    // stay required.
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = dir.path().join("archive.ndjson");
    fs::write(
        &archive,
        "{\"ts\":\"2026-03-15T00:00:00Z\",\"report\":{}}\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_perf-sentinel"))
        .arg("disclose")
        .arg("--tui")
        .arg("--input")
        .arg(&archive)
        .arg("--org-config")
        .arg(ORG_CONFIG_EXAMPLE)
        .output()
        .expect("failed to execute perf-sentinel");

    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("requires a terminal"),
        "unexpected stderr: {stderr}"
    );
}

#[test]
fn cli_disclose_without_tui_requires_period_flags() {
    // Canonical (non-TUI) disclose still demands the period/intent flags.
    // Omitting them is a clap usage error (exit code 2).
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = dir.path().join("archive.ndjson");
    fs::write(
        &archive,
        "{\"ts\":\"2026-03-15T00:00:00Z\",\"report\":{}}\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_perf-sentinel"))
        .arg("disclose")
        .arg("--input")
        .arg(&archive)
        .arg("--org-config")
        .arg(ORG_CONFIG_EXAMPLE)
        .output()
        .expect("failed to execute perf-sentinel");

    assert_eq!(
        output.status.code(),
        Some(2),
        "expected a clap usage error, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--intent") || stderr.contains("required"),
        "unexpected stderr: {stderr}"
    );
}

/// A real `analyze` report, the body of a daemon archive line.
fn analyzed_report() -> serde_json::Value {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/n_plus_one_sql.json");
    let analyzed = Command::new(env!("CARGO_BIN_EXE_perf-sentinel"))
        .args(["analyze", "--format", "json", "--input"])
        .arg(&fixture)
        .output()
        .expect("run analyze");
    serde_json::from_slice(&analyzed.stdout).expect("report")
}

/// One archive line per timestamp, each a real `analyze` report, the shape
/// the daemon archives.
fn write_archive(dir: &std::path::Path, stamps: &[&str]) -> std::path::PathBuf {
    write_archive_of(dir, stamps, &analyzed_report())
}

fn write_archive_of(
    dir: &std::path::Path,
    stamps: &[&str],
    report: &serde_json::Value,
) -> std::path::PathBuf {
    let archive = dir.join("archive.ndjson");
    let lines: String = stamps
        .iter()
        .map(|ts| format!("{}\n", serde_json::json!({ "ts": ts, "report": report })))
        .collect();
    fs::write(&archive, lines).unwrap();
    archive
}

fn disclose_q1(
    archive: &std::path::Path,
    intent: &str,
    out: &std::path::Path,
) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_perf-sentinel"))
        .args([
            "disclose",
            "--intent",
            intent,
            "--confidentiality",
            "public",
        ])
        .args([
            "--period-type",
            "calendar-quarter",
            "--from",
            "2026-01-01",
            "--to",
            "2026-03-31",
        ])
        .arg("--input")
        .arg(archive)
        .arg("--output")
        .arg(out)
        .arg("--org-config")
        .arg(ORG_CONFIG_EXAMPLE)
        .output()
        .expect("run disclose")
}

#[test]
fn cli_disclose_official_refuses_an_archive_that_starts_after_the_period() {
    // What rotation leaves of a busy quarter: its last weeks only.
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = write_archive(
        dir.path(),
        &["2026-03-10T09:00:00Z", "2026-03-30T09:00:00Z"],
    );
    let out = dir.path().join("report.json");

    let official = disclose_q1(&archive, "official", &out);
    let stderr = String::from_utf8_lossy(&official.stderr);
    assert_eq!(official.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.contains(
            "Error: the archive starts on 2026-03-10, after the period's first day 2026-01-01"
        ),
        "stderr: {stderr}"
    );
    assert!(!out.exists(), "an official report must not be written");

    let internal = disclose_q1(&archive, "internal", &out);
    let stderr = String::from_utf8_lossy(&internal.stderr);
    assert_eq!(internal.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        stderr.contains("Warning: the archive starts on 2026-03-10"),
        "stderr: {stderr}"
    );
}

#[test]
fn cli_disclose_does_not_flag_an_archive_that_precedes_the_period() {
    // A quiet start: nothing inside the period before March, but December
    // lines prove the archive was not pruned.
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = write_archive(
        dir.path(),
        &["2025-12-20T09:00:00Z", "2026-03-10T09:00:00Z"],
    );
    let out = dir.path().join("report.json");
    let internal = disclose_q1(&archive, "internal", &out);
    let stderr = String::from_utf8_lossy(&internal.stderr);
    assert_eq!(internal.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        !stderr.contains("the archive starts on"),
        "stderr: {stderr}"
    );
}

/// The daemon's window: the `analyze` report plus the avoidable tiers it
/// archives next to it, bounded the way the daemon bounds them.
fn daemon_window() -> serde_json::Value {
    let mut report = analyzed_report();
    let tier = serde_json::json!({
        "n_plus_one_threshold": 2, "avoidable_io_ops": 0, "avoidable_kwh": 0.0,
        "avoidable_gco2": 0.0, "avoidable_gco2_low": 0.0, "avoidable_gco2_high": 0.0,
    });
    report["disclosure_waste"] = serde_json::json!({ "canonical": tier, "operational": tier });
    report
}

fn read_disclosure(out: &std::path::Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(out).expect("report written")).expect("report json")
}

#[test]
fn cli_disclose_writes_schema_v1_9_with_the_carbon_bounds() {
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = write_archive_of(
        dir.path(),
        &["2026-03-10T09:00:00Z", "2026-03-11T09:00:00Z"],
        &daemon_window(),
    );
    let out = dir.path().join("report.json");
    let internal = disclose_q1(&archive, "internal", &out);
    let stderr = String::from_utf8_lossy(&internal.stderr);
    assert_eq!(internal.status.code(), Some(0), "stderr: {stderr}");

    let report = read_disclosure(&out);
    assert_eq!(report["schema_version"], "perf-sentinel-report/v1.9");
    let aggregate = &report["aggregate"];
    let total = aggregate["total_carbon_kgco2eq"].as_f64().unwrap();
    let (low, high) = (
        aggregate["total_carbon_kgco2eq_low"].as_f64().unwrap(),
        aggregate["total_carbon_kgco2eq_high"].as_f64().unwrap(),
    );
    assert!(
        0.0 < low && low <= total && total <= high,
        "{low} {total} {high}"
    );
    assert_eq!(
        aggregate["estimated_optimization_potential_kgco2eq_low"],
        0.0
    );
    assert_eq!(
        report["methodology"]["uncertainty_model"],
        "ghg_lognormal_bounds_v1"
    );
    let factors = report["methodology"]["uncertainty_factors"]
        .as_array()
        .unwrap();
    assert_eq!(factors.len(), 15);
    let proxy = factors
        .iter()
        .find(|f| f["term"] == "energy_io_proxy")
        .unwrap();
    assert_eq!(proxy["basis"], "judgement");
    assert_eq!(
        (proxy["low_factor"].as_f64(), proxy["high_factor"].as_f64()),
        (Some(10.0), Some(10.0))
    );
    let notes = report["notes"]["disclaimers"].as_array().unwrap();
    assert!(
        !notes
            .iter()
            .any(|n| n.as_str().unwrap().contains("omitted"))
    );
}

#[test]
fn cli_disclose_says_why_the_bounds_are_missing_when_a_window_lacks_them() {
    // An `analyze` report carries bounds on its total but archives no
    // avoidable tier, so the period cannot publish the avoidable bounds.
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = write_archive(dir.path(), &["2026-03-10T09:00:00Z"]);
    let out = dir.path().join("report.json");
    let internal = disclose_q1(&archive, "internal", &out);
    assert_eq!(internal.status.code(), Some(0));

    let report = read_disclosure(&out);
    assert_eq!(report["schema_version"], "perf-sentinel-report/v1.9");
    assert!(
        report["aggregate"]
            .get("total_carbon_kgco2eq_low")
            .is_none()
    );
    assert!(report["methodology"].get("uncertainty_model").is_none());
    assert!(report["methodology"].get("uncertainty_factors").is_none());
    let notes = report["notes"]["disclaimers"].as_array().unwrap();
    assert!(
        notes.iter().any(|n| n
            == "Carbon bounds are omitted: some windows carry no usable per-term bounds (archived before the model or under another one, or malformed).")
    );
}
