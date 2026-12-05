//! The result of an analysis, in the shape that is serialized to JSON.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::rules::Severity;

/// Everything slopcheck found in one run.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub slopcheck_version: &'static str,
    pub scores: Scores,
    pub summary: Summary,
    /// Per-language totals, keyed by language name.
    pub languages: BTreeMap<String, LanguageSummary>,
    pub findings: Findings,
    /// Files that were found but could not be analyzed.
    pub skipped_files: Vec<SkippedFile>,
}

/// The composite scores. All are fractions in `[0, 1]`; lower is better.
#[derive(Clone, Debug, Serialize)]
pub struct Scores {
    /// Share of source lines flagged by a clone or by a rule.
    pub verbosity: f64,
    /// Share of cyclomatic mass held by functions with complexity above 10.
    pub erosion: f64,
    /// Same as `erosion`, with cognitive complexity.
    pub cog_erosion: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Summary {
    pub files_scanned: usize,
    pub files_skipped: usize,
    /// Source lines of code across scanned files.
    pub total_loc: usize,
    pub verbosity_flagged_loc: usize,
    pub clone_loc: usize,
    pub rule_flagged_loc: usize,
    pub total_functions: usize,
    pub high_cc_functions: usize,
    pub high_cog_functions: usize,
    pub total_mass: f64,
    pub high_cc_mass: f64,
    pub total_cog_mass: f64,
    pub high_cog_mass: f64,
    /// Syntax tree nodes across scanned files.
    pub syntax_node_count: usize,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct LanguageSummary {
    pub files: usize,
    pub loc: usize,
    pub syntax_node_count: usize,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Findings {
    pub rules: Vec<RuleFinding>,
    pub clones: Vec<CloneGroup>,
    pub complex_functions: Vec<ComplexFunction>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RuleFinding {
    pub rule_id: String,
    pub severity: Severity,
    pub message: String,
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub column: usize,
}

/// Blocks that share one shape.
#[derive(Clone, Debug, Serialize)]
pub struct CloneGroup {
    /// Identifier of the shape, stable within one slopcheck build.
    pub shape: String,
    pub instances: Vec<CloneInstance>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CloneInstance {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    /// First line of the block.
    pub preview: String,
}

/// A function whose cyclomatic or cognitive complexity is above 10.
#[derive(Clone, Debug, Serialize)]
pub struct ComplexFunction {
    pub path: String,
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub sloc: usize,
    pub cyclomatic: u32,
    pub cognitive: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct SkippedFile {
    pub path: String,
    pub reason: String,
}
