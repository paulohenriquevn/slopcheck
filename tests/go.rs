//! Go is outside what scb-check supports, so there is no oracle for it. The
//! expected values below were worked out by hand from the counting model,
//! applied to `tests/fixtures/go/shapes.go`.

use std::path::Path;

use slopcheck::{Options, Report, analyze};

fn report() -> Report {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/go");
    analyze(&[fixture], &Options::default()).expect("the Go fixture is analyzable")
}

#[test]
fn go_source_lines_exclude_comments_and_lone_delimiters() {
    // 10 declaration lines, then 7, 27, 7 and 7 lines in the four functions.
    assert_eq!(report().summary.total_loc, 58);
}

#[test]
fn go_methods_and_functions_are_counted_and_literals_are_not() {
    // Insert, Classify, Names, Labels. The function literal assigned to
    // `scale` belongs to Classify.
    assert_eq!(report().summary.total_functions, 4);
}

#[test]
fn go_complexity_counts_branches_loops_and_boolean_operators() {
    let report = report();
    let classify = &report.findings.complex_functions[0];

    assert_eq!(classify.name, "Classify");
    // 1 + five ifs (one inside the literal) + else-if + two loops + switch
    // + `&&` + `||`.
    assert_eq!(classify.cyclomatic, 12);
    // Same breaks, with one extra for each of the three nested ones, plus
    // `break` and `continue`, minus the base path.
    assert_eq!(classify.cognitive, 16);
    assert_eq!(classify.sloc, 27);
}

#[test]
fn go_erosion_is_the_mass_share_of_the_complex_function() {
    let report = report();
    // Masses: Insert 4*sqrt(7), Classify 12*sqrt(27), Names and Labels 3*sqrt(7).
    let total = 10.0 * 7f64.sqrt() + 12.0 * 27f64.sqrt();
    let high = 12.0 * 27f64.sqrt();

    assert!((report.summary.total_mass - total).abs() < 1e-9);
    assert!((report.scores.erosion - high / total).abs() < 1e-9);
}

#[test]
fn go_renamed_copy_of_a_function_is_a_clone() {
    let report = report();
    // Names and Labels differ only in identifiers: 7 source lines each.
    assert_eq!(report.summary.clone_loc, 14);
    assert!((report.scores.verbosity - 14.0 / 58.0).abs() < 1e-9);
}
