//! Every rule of the catalog must fire where its fixture says it does, and
//! nowhere in code that does not have the pattern.
//!
//! Each language has a `flagged` fixture, where a trailing comment
//! `expect: rule-id` marks the first line of every expected match, and a
//! `clean` fixture with look-alike code that no rule may match.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use slopcheck::{Lang, Options, RuleSet, analyze};

const FIXTURES: &[(Lang, &str)] = &[
    (Lang::Python, "python/flagged.py"),
    (Lang::JavaScript, "javascript/flagged.js"),
    (Lang::TypeScript, "typescript/flagged.ts"),
    (Lang::Tsx, "tsx/flagged.tsx"),
    (Lang::Go, "go/flagged.go"),
    (Lang::Rust, "rust/flagged.rs"),
];

fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/rules")
        .join(relative)
}

/// `(line, rule id)` pairs reported for a fixture, `info` rules included.
fn reported(relative: &str) -> BTreeSet<(usize, String)> {
    let options = Options {
        include_info: true,
        ..Options::default()
    };
    let report = analyze(&[fixture(relative)], &options).expect("fixture is analyzable");
    assert!(report.skipped_files.is_empty(), "{relative} must parse");
    report
        .findings
        .rules
        .into_iter()
        .map(|finding| (finding.start_line, finding.rule_id))
        .collect()
}

/// `(line, rule id)` pairs announced by markers in a fixture. `expect: id`
/// announces a match that starts on the marker's own line, and
/// `expect-next: id` one that starts on the following line, for matches a
/// comment on the same line would change.
fn expected(relative: &str) -> BTreeSet<(usize, String)> {
    let text = std::fs::read_to_string(fixture(relative)).expect("fixture is readable");
    let mut pairs = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        for (marker, offset) in [("expect: ", 1), ("expect-next: ", 2)] {
            let Some((_, ids)) = line.split_once(marker) else {
                continue;
            };
            for id in ids.split(',') {
                let id: String = id
                    .trim()
                    .chars()
                    .take_while(|character| character.is_ascii_alphanumeric() || *character == '-')
                    .collect();
                pairs.insert((index + offset, id));
            }
        }
    }
    pairs
}

fn assert_flagged_fixture_matches(relative: &str) {
    assert_eq!(
        reported(relative),
        expected(relative),
        "findings in {relative}"
    );
}

fn assert_clean_fixture_has_no_findings(relative: &str) {
    assert_eq!(
        reported(relative),
        BTreeSet::new(),
        "findings in {relative}"
    );
}

#[test]
fn python_rules_flag_their_patterns() {
    assert_flagged_fixture_matches("python/flagged.py");
}

#[test]
fn python_rules_leave_lookalikes_alone() {
    assert_clean_fixture_has_no_findings("python/clean.py");
}

#[test]
fn javascript_rules_flag_their_patterns() {
    assert_flagged_fixture_matches("javascript/flagged.js");
}

#[test]
fn javascript_rules_leave_lookalikes_alone() {
    assert_clean_fixture_has_no_findings("javascript/clean.js");
}

#[test]
fn typescript_rules_flag_their_patterns() {
    assert_flagged_fixture_matches("typescript/flagged.ts");
}

#[test]
fn typescript_rules_leave_lookalikes_alone() {
    assert_clean_fixture_has_no_findings("typescript/clean.ts");
}

#[test]
fn tsx_rules_flag_their_patterns() {
    assert_flagged_fixture_matches("tsx/flagged.tsx");
}

#[test]
fn tsx_rules_leave_lookalikes_alone() {
    assert_clean_fixture_has_no_findings("tsx/clean.tsx");
}

#[test]
fn go_rules_flag_their_patterns() {
    assert_flagged_fixture_matches("go/flagged.go");
}

#[test]
fn go_rules_leave_lookalikes_alone() {
    assert_clean_fixture_has_no_findings("go/clean.go");
}

#[test]
fn rust_rules_flag_their_patterns() {
    assert_flagged_fixture_matches("rust/flagged.rs");
}

#[test]
fn rust_rules_leave_lookalikes_alone() {
    assert_clean_fixture_has_no_findings("rust/clean.rs");
}

/// A rule without a positive case in the fixtures is a rule nobody has seen
/// fire. TSX shares the TypeScript rules and is exercised by its own fixture
/// only as a check that the shared rules compile for that grammar.
#[test]
fn every_rule_has_a_flagged_case_in_each_language() {
    let catalog = RuleSet::builtin()
        .expect("the built-in catalog compiles")
        .describe();
    let mut missing = Vec::new();
    for (language, relative) in FIXTURES {
        if *language == Lang::Tsx {
            continue;
        }
        let covered: BTreeSet<String> = expected(relative).into_iter().map(|(_, id)| id).collect();
        // JavaScript-only rules are covered by the JavaScript fixture.
        let also_covered: BTreeSet<String> = if *language == Lang::TypeScript {
            expected("javascript/flagged.js")
                .into_iter()
                .map(|(_, id)| id)
                .collect()
        } else {
            BTreeSet::new()
        };
        for rule in catalog
            .iter()
            .filter(|rule| rule.languages.contains(language))
        {
            if !covered.contains(&rule.id) && !also_covered.contains(&rule.id) {
                missing.push(format!("{} ({})", rule.id, language.name()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "rules without a flagged case: {missing:?}"
    );
}
