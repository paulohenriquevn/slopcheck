//! What counts as a function, as a clone and as analyzable input.

mod common;

use common::project;
use slopcheck::{Error, Options, analyze};

fn counts_only() -> Options {
    Options {
        rules: false,
        ..Options::default()
    }
}

#[test]
fn python_definition_nested_under_a_condition_is_not_counted() {
    let root = project(
        "python_conditional_definition",
        &[(
            "module.py",
            "def top():\n    return 1\n\nif True:\n    def conditional():\n        return 2\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.total_functions, 1);
}

#[test]
fn python_redefined_function_counts_once() {
    let root = project(
        "python_redefinition",
        &[(
            "module.py",
            "def run():\n    return 1\n\ndef run():\n    return 2\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.total_functions, 1);
}

#[test]
fn python_same_function_name_in_packages_counts_separately() {
    let root = project(
        "python_packages",
        &[
            ("a/__init__.py", ""),
            ("a/util.py", "def load():\n    return 1\n"),
            ("b/__init__.py", ""),
            ("b/util.py", "def load():\n    return 2\n"),
        ],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.total_functions, 2);
}

#[test]
fn javascript_anonymous_function_counts_only_when_a_declaration_names_it() {
    let root = project(
        "javascript_anonymous",
        &[(
            "module.js",
            "const named = () => 1;\nitems.forEach((item) => item);\nconst mapped = items.map((item) => item);\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    // `named`, and the callback inside the declaration of `mapped`.
    assert_eq!(report.summary.total_functions, 2);
}

#[test]
fn rust_closure_complexity_belongs_to_the_enclosing_function() {
    let root = project(
        "rust_closure",
        &[(
            "lib.rs",
            "fn outer(x: i32) -> i32 {\n    let f = |v: i32| if v > 0 { v } else { 0 };\n    f(x)\n}\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.total_functions, 1);
    assert!((report.summary.total_mass - 2.0 * 3f64.sqrt()).abs() < 1e-9);
}

#[test]
fn block_shorter_than_three_source_lines_is_not_a_clone() {
    let root = project(
        "short_clone",
        &[(
            "module.py",
            "def a(x):\n    return x + 1\n\ndef b(y):\n    return y + 1\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.clone_loc, 0);
}

#[test]
fn copies_that_differ_in_names_and_literal_values_are_clones() {
    let root = project(
        "renamed_clone",
        &[(
            "module.py",
            "def a(items):\n    total = 0\n    for item in items:\n        total += item * 2\n    return total\n\n\
             def b(rows):\n    acc = 0\n    for row in rows:\n        acc += row * 30\n    return acc\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.clone_loc, 10);
    assert_eq!(report.findings.clones[0].instances.len(), 2);
}

#[test]
fn copies_that_differ_in_structure_are_not_clones() {
    let root = project(
        "different_structure",
        &[(
            "module.py",
            "def a(items):\n    total = 0\n    for item in items:\n        total += item\n    return total\n\n\
             def b(items):\n    total = 0\n    for item in items:\n        total -= item\n    return total\n",
        )],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.clone_loc, 0);
}

#[test]
fn clones_are_found_across_files() {
    let body = "export function sum(items) {\n  let total = 0;\n  for (const item of items) {\n    total += item;\n  }\n  return total;\n}\n";
    let root = project("clone_across_files", &[("a.js", body), ("b.js", body)]);

    let report = analyze(&[root], &counts_only()).unwrap();

    // Five source lines per file: the two closing braces do not count.
    assert_eq!(report.summary.clone_loc, 10);
}

#[test]
fn file_with_syntax_errors_is_skipped_and_reported() {
    let root = project(
        "syntax_error",
        &[
            ("good.py", "x = 1\n"),
            ("broken.py", "def broken(:\n    return\n"),
        ],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.files_scanned, 1);
    assert_eq!(report.summary.total_loc, 1);
    assert_eq!(report.skipped_files.len(), 1);
    assert!(report.skipped_files[0].path.ends_with("broken.py"));
    assert_eq!(report.skipped_files[0].reason, "python syntax errors");
}

#[test]
fn gitignored_file_is_left_out_unless_asked_for() {
    let root = project(
        "gitignored",
        &[
            (".gitignore", "generated.py\n"),
            ("kept.py", "x = 1\n"),
            ("generated.py", "y = 2\n"),
        ],
    );

    let respecting = analyze(std::slice::from_ref(&root), &counts_only()).unwrap();
    let everything = analyze(
        &[root],
        &Options {
            respect_gitignore: false,
            ..counts_only()
        },
    )
    .unwrap();

    assert_eq!(respecting.summary.files_scanned, 1);
    assert_eq!(everything.summary.files_scanned, 2);
}

#[test]
fn dependency_directories_are_left_out() {
    let root = project(
        "dependencies",
        &[
            ("src/app.js", "const x = 1;\n"),
            ("node_modules/pkg/index.js", "const y = 2;\n"),
            ("target/debug/build.rs", "fn main() {}\n"),
        ],
    );

    let report = analyze(&[root], &counts_only()).unwrap();

    assert_eq!(report.summary.files_scanned, 1);
}

#[test]
fn excluded_glob_is_left_out() {
    let root = project(
        "excluded",
        &[
            ("src/app.py", "x = 1\n"),
            ("src/generated/schema.py", "y = 2\n"),
        ],
    );

    let report = analyze(
        &[root],
        &Options {
            exclude: vec!["src/generated/**".to_string()],
            ..counts_only()
        },
    )
    .unwrap();

    assert_eq!(report.summary.files_scanned, 1);
}

#[test]
fn missing_path_is_an_error() {
    let root = project("missing_path", &[("a.py", "x = 1\n")]);

    let error = analyze(&[root.join("nope")], &counts_only()).unwrap_err();

    assert!(matches!(error, Error::PathNotFound(_)));
}

#[test]
fn directory_without_source_files_is_an_error() {
    let root = project("no_sources", &[("README.md", "# nothing here\n")]);

    let error = analyze(&[root], &counts_only()).unwrap_err();

    assert!(matches!(error, Error::NoSourceFiles(_)));
}

#[test]
fn explicit_file_of_unsupported_type_is_an_error() {
    let root = project("unsupported", &[("notes.md", "# notes\n")]);

    let error = analyze(&[root.join("notes.md")], &counts_only()).unwrap_err();

    assert!(matches!(error, Error::UnsupportedFile { .. }));
}

#[test]
fn info_rules_count_toward_verbosity_only_when_included() {
    let source =
        "// ======================================\nconst x = 1;\nconst done = x === true;\n";
    let root = project("info_rules", &[("module.js", source)]);

    let default = analyze(std::slice::from_ref(&root), &Options::default()).unwrap();
    let with_info = analyze(
        &[root],
        &Options {
            include_info: true,
            ..Options::default()
        },
    )
    .unwrap();

    assert_eq!(default.findings.rules.len(), 0);
    assert_eq!(default.summary.rule_flagged_loc, 0);
    // The banner is a comment, so only the comparison line is source.
    assert_eq!(with_info.findings.rules.len(), 2);
    assert_eq!(with_info.summary.rule_flagged_loc, 1);
}

#[test]
fn line_flagged_by_a_clone_and_a_rule_counts_once() {
    let function = |name: &str| {
        format!(
            "def {name}(items):\n    for index in range(len(items)):\n        print(items[index])\n    return items\n"
        )
    };
    let source = format!("{}\n{}", function("a"), function("b"));
    let root = project("clone_and_rule", &[("module.py", source.as_str())]);

    let report = analyze(&[root], &Options::default()).unwrap();

    assert_eq!(report.summary.total_loc, 8);
    assert_eq!(report.summary.clone_loc, 8);
    assert_eq!(report.summary.rule_flagged_loc, 4);
    assert_eq!(report.summary.verbosity_flagged_loc, 8);
    assert!((report.scores.verbosity - 1.0).abs() < 1e-9);
}
