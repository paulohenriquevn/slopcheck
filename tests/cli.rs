//! The command-line contract: output formats and exit codes.

mod common;

use std::process::{Command, Output};

use common::project;
use serde_json::Value;

fn slopcheck(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_slopcheck"))
        .args(args)
        .output()
        .expect("the slopcheck binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// One function with cyclomatic complexity 11 (five ifs and an elif, two
/// loops, `and`, `or` and a conditional expression) next to a trivial one.
const ERODED: &str = "def tangled(a, b):\n    if a and b:\n        return 1\n    if a or b:\n        return 2\n    for x in a:\n        if x:\n            return 3\n        elif b:\n            return 4\n    while a:\n        if b:\n            return 5\n        a = a - 1\n    return 6 if a else 7\n\n\ndef simple():\n    return 1\n";

#[test]
fn check_exits_zero_when_no_limit_is_set() {
    let root = project("cli_no_limit", &[("module.py", ERODED)]);

    let output = slopcheck(&["check", root.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("erosion"));
}

#[test]
fn check_exits_one_when_erosion_is_above_the_limit() {
    let root = project("cli_erosion_limit", &[("module.py", ERODED)]);

    let output = slopcheck(&["check", "--max-erosion", "0.5", root.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("erosion"));
    assert!(stderr(&output).contains("above the limit of 0.500"));
}

#[test]
fn check_exits_zero_when_scores_are_within_the_limits() {
    let root = project(
        "cli_within_limits",
        &[("module.py", "def simple():\n    return 1\n")],
    );

    let output = slopcheck(&[
        "check",
        "--max-erosion",
        "0.5",
        "--max-verbosity",
        "0.5",
        root.to_str().unwrap(),
    ]);

    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn check_exits_one_when_verbosity_is_above_the_limit() {
    let source =
        "def a(items):\n    for index in range(len(items)):\n        print(items[index])\n";
    let root = project("cli_verbosity_limit", &[("module.py", source)]);

    let output = slopcheck(&["check", "--max-verbosity", "0.1", root.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("verbosity"));
}

#[test]
fn check_exits_two_for_a_missing_path() {
    let output = slopcheck(&["check", "/nonexistent/slopcheck/path"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("path does not exist: /nonexistent/slopcheck/path"));
}

#[test]
fn check_rejects_a_limit_outside_zero_to_one() {
    let output = slopcheck(&["check", "--max-erosion", "1.5", "."]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("is not between 0 and 1"));
}

#[test]
fn json_output_carries_scores_summary_and_findings() {
    let root = project("cli_json", &[("module.py", ERODED)]);

    let output = slopcheck(&["check", "--format", "json", root.to_str().unwrap()]);
    let report: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");

    assert_eq!(report["summary"]["total_functions"], 2);
    assert_eq!(report["summary"]["high_cc_functions"], 1);
    assert_eq!(
        report["findings"]["complex_functions"][0]["name"],
        "tangled"
    );
    assert_eq!(report["findings"]["complex_functions"][0]["cyclomatic"], 11);
    assert!(report["scores"]["erosion"].as_f64().unwrap() > 0.9);
    assert_eq!(report["languages"]["python"]["files"], 1);
}

#[test]
fn sarif_output_lists_findings_as_results() {
    let source =
        "def a(items):\n    for index in range(len(items)):\n        print(items[index])\n";
    let root = project("cli_sarif", &[("module.py", source)]);

    let output = slopcheck(&["check", "--format", "sarif", root.to_str().unwrap()]);
    let log: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");
    let run = &log["runs"][0];
    let result = &run["results"][0];

    assert_eq!(log["version"], "2.1.0");
    assert_eq!(run["tool"]["driver"]["name"], "slopcheck");
    assert_eq!(result["ruleId"], "range-len-loop");
    assert_eq!(result["level"], "warning");
    assert_eq!(
        result["locations"][0]["physicalLocation"]["region"]["startLine"],
        2
    );
    let declared: Vec<&str> = run["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["id"].as_str().unwrap())
        .collect();
    assert!(declared.contains(&"range-len-loop"));
}

#[test]
fn skipped_file_is_warned_about_on_stderr() {
    let root = project(
        "cli_skipped",
        &[("good.py", "x = 1\n"), ("broken.py", "def broken(:\n")],
    );

    let output = slopcheck(&["check", root.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(0));
    assert!(stderr(&output).contains("warning: skipped"));
    assert!(stderr(&output).contains("broken.py: python syntax errors"));
}

#[test]
fn no_rules_reports_no_rule_findings() {
    let source =
        "def a(items):\n    for index in range(len(items)):\n        print(items[index])\n";
    let root = project("cli_no_rules", &[("module.py", source)]);

    let output = slopcheck(&[
        "check",
        "--no-rules",
        "--format",
        "json",
        root.to_str().unwrap(),
    ]);
    let report: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");

    assert_eq!(report["findings"]["rules"].as_array().unwrap().len(), 0);
}

#[test]
fn rules_lists_the_catalog_for_one_language() {
    let output = slopcheck(&["rules", "--language", "go", "--json"]);
    let catalog: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");
    let ids: Vec<&str> = catalog
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["id"].as_str().unwrap())
        .collect();

    assert_eq!(output.status.code(), Some(0));
    assert!(ids.contains(&"redundant-nil-len-check"));
    assert!(!ids.contains(&"swallowed-exception"));
}

#[test]
fn rules_rejects_an_unknown_language() {
    let output = slopcheck(&["rules", "--language", "cobol"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("unknown language `cobol`"));
}
