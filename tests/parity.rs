//! slopcheck must count the same things as scb-check, the tool behind the
//! SlopCodeBench scores, on every language both tools support.
//!
//! The expected numbers are produced by `scripts/refresh-parity-oracle.sh`.

use std::path::{Path, PathBuf};

use serde_json::Value;
use slopcheck::{Options, Report, analyze};

const MASS_TOLERANCE: f64 = 1e-9;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn expected(corpus: &str) -> Value {
    let path = fixtures()
        .join("parity-expected")
        .join(format!("{corpus}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    serde_json::from_str(&text).expect("oracle output is JSON")
}

fn measured(corpus_dir: &str) -> Report {
    let options = Options {
        rules: false,
        ..Options::default()
    };
    analyze(&[fixtures().join("parity").join(corpus_dir)], &options)
        .expect("the parity corpus is analyzable")
}

fn count(oracle: &Value, field: &str) -> usize {
    oracle[field]
        .as_u64()
        .unwrap_or_else(|| panic!("oracle field {field} is not a count")) as usize
}

fn assert_close(oracle: &Value, field: &str, actual: f64) {
    let wanted = oracle[field]
        .as_f64()
        .unwrap_or_else(|| panic!("oracle field {field} is not a number"));
    assert!(
        (wanted - actual).abs() < MASS_TOLERANCE,
        "{field}: scb-check reports {wanted}, slopcheck reports {actual}"
    );
}

fn assert_matches_oracle(corpus: &str, corpus_dir: &str) {
    let oracle = expected(corpus);
    let report = measured(corpus_dir);
    let summary = &report.summary;

    assert_eq!(
        summary.files_scanned,
        count(&oracle, "files_scanned"),
        "files_scanned"
    );
    assert_eq!(
        summary.syntax_node_count,
        count(&oracle, "syntax_node_count"),
        "syntax_node_count"
    );
    assert_eq!(summary.total_loc, count(&oracle, "total_loc"), "total_loc");
    assert_eq!(summary.clone_loc, count(&oracle, "clone_loc"), "clone_loc");
    assert_eq!(
        summary.total_functions,
        count(&oracle, "total_functions"),
        "total_functions"
    );
    assert_eq!(
        summary.high_cc_functions,
        count(&oracle, "high_cc_functions"),
        "high_cc_functions"
    );
    assert_eq!(
        summary.high_cog_functions,
        count(&oracle, "high_cog_functions"),
        "high_cog_functions"
    );
    assert_close(&oracle, "total_mass", summary.total_mass);
    assert_close(&oracle, "high_cc_mass", summary.high_cc_mass);
    assert_close(&oracle, "total_cog_mass", summary.total_cog_mass);
    assert_close(&oracle, "high_cog_mass", summary.high_cog_mass);
    assert_close(&oracle, "erosion", report.scores.erosion);
    assert_close(&oracle, "cog_erosion", report.scores.cog_erosion);
    // With rules off on both sides, verbosity is clone lines over source lines.
    assert_close(&oracle, "verbosity", report.scores.verbosity);
}

#[test]
fn python_counts_match_scb_check() {
    assert_matches_oracle("python", "python");
}

#[test]
fn javascript_counts_match_scb_check() {
    assert_matches_oracle("javascript", "javascript");
}

#[test]
fn typescript_counts_match_scb_check() {
    assert_matches_oracle("typescript", "typescript");
}

#[test]
fn rust_counts_match_scb_check() {
    assert_matches_oracle("rust", "rust");
}

#[test]
fn mixed_language_tree_matches_scb_check() {
    assert_matches_oracle("all", "");
}
