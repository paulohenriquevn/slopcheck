//! Runs the analysis: parse each file, collect its facts, then combine them
//! into project-wide scores.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use ast_grep_core::tree_sitter::LanguageExt;

use crate::clones::{self, CloneCandidate};
use crate::discover;
use crate::error::{Error, Result};
use crate::lang::Lang;
use crate::report::{
    CloneGroup, CloneInstance, ComplexFunction, Findings, LanguageSummary, Report, RuleFinding,
    Scores, SkippedFile, Summary,
};
use crate::rules::{RuleHit, RuleSet, Severity};
use crate::sloc::{self, LineSet};
use crate::symbols::{self, Symbol, SymbolKind};

/// What to analyze and what to count.
#[derive(Clone, Debug)]
pub struct Options {
    /// Run the slop rule catalog. When off, only clones count toward verbosity.
    pub rules: bool,
    /// Report `info` rules too, and count them toward verbosity.
    pub include_info: bool,
    /// Skip files ignored by `.gitignore`.
    pub respect_gitignore: bool,
    /// Glob patterns of paths to leave out, relative to each scanned directory.
    pub exclude: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            rules: true,
            include_info: false,
            respect_gitignore: true,
            exclude: Vec::new(),
        }
    }
}

/// Facts about one analyzed file.
struct FileFacts {
    path: PathBuf,
    lang: Lang,
    sloc: LineSet,
    symbols: Vec<Symbol>,
    clone_candidates: Vec<CloneCandidate>,
    rule_hits: Vec<RuleHit>,
    node_count: usize,
}

/// Analyzes the source files under `paths`.
pub fn analyze(paths: &[PathBuf], options: &Options) -> Result<Report> {
    let files = discover::source_files(paths, options.respect_gitignore, &options.exclude)?;
    let rules = if options.rules {
        RuleSet::builtin()?
    } else {
        RuleSet::empty()
    };

    let mut analyzed = Vec::new();
    let mut skipped = Vec::new();
    for path in files {
        match analyze_file(&path, &rules, options)? {
            Ok(facts) => analyzed.push(facts),
            Err(reason) => skipped.push(SkippedFile {
                path: path.display().to_string(),
                reason,
            }),
        }
    }
    Ok(build_report(analyzed, skipped))
}

/// Returns the facts of a file, or the reason it cannot be analyzed. A file
/// with syntax errors is skipped whole: counts taken from a broken tree would
/// be wrong in ways the report could not show.
fn analyze_file(
    path: &Path,
    rules: &RuleSet,
    options: &Options,
) -> Result<std::result::Result<FileFacts, String>> {
    let Some(lang) = Lang::for_path(path) else {
        return Ok(Err("unsupported file type".to_string()));
    };
    let bytes = std::fs::read(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let source = String::from_utf8_lossy(&bytes).into_owned();
    let tree = lang.ast_grep(&source);
    let root = tree.root().get_inner_node();
    if root.has_error() {
        return Ok(Err(format!("{} syntax errors", lang.name())));
    }

    let sloc = sloc::source_lines(lang, &source, root);
    let rule_hits = rules
        .scan(lang, &tree)
        .into_iter()
        .filter(|hit| options.include_info || hit.severity == Severity::Warning)
        .collect();
    Ok(Ok(FileFacts {
        path: path.to_path_buf(),
        lang,
        symbols: symbols::collect(lang, path, &source, root, &sloc),
        clone_candidates: clones::candidates(lang, &source, root, &sloc),
        rule_hits,
        node_count: symbols::preorder(root).len(),
        sloc,
    }))
}

fn build_report(files: Vec<FileFacts>, skipped_files: Vec<SkippedFile>) -> Report {
    let functions = resolve_functions(&files);
    let clone_groups = group_clones(&files);

    let mut summary = Summary {
        files_scanned: files.len(),
        files_skipped: skipped_files.len(),
        ..Summary::default()
    };
    let mut languages: BTreeMap<String, LanguageSummary> = BTreeMap::new();
    let mut findings = Findings::default();

    let clone_spans = clone_spans_by_file(&clone_groups);
    for (index, file) in files.iter().enumerate() {
        let path = file.path.display().to_string();
        let clone_lines = lines_in_spans(
            &file.sloc,
            clone_spans.get(&index).map_or(&[][..], Vec::as_slice),
        );
        let rule_spans: Vec<_> = file
            .rule_hits
            .iter()
            .map(|hit| (hit.start_line, hit.end_line))
            .collect();
        let rule_lines = lines_in_spans(&file.sloc, &rule_spans);

        summary.total_loc += file.sloc.len();
        summary.clone_loc += clone_lines.len();
        summary.rule_flagged_loc += rule_lines.len();
        summary.verbosity_flagged_loc += clone_lines.union(&rule_lines).count();
        summary.syntax_node_count += file.node_count;

        let language = languages.entry(file.lang.name().to_string()).or_default();
        language.files += 1;
        language.loc += file.sloc.len();
        language.syntax_node_count += file.node_count;

        findings
            .rules
            .extend(file.rule_hits.iter().map(|hit| RuleFinding {
                rule_id: hit.rule_id.clone(),
                severity: hit.severity,
                message: hit.message.clone(),
                path: path.clone(),
                start_line: hit.start_line,
                end_line: hit.end_line,
                column: hit.column,
            }));
    }

    for (file_index, function) in &functions {
        summary.total_functions += 1;
        summary.total_mass += function.cyclomatic_mass();
        summary.total_cog_mass += function.cognitive_mass();
        if function.has_high_cyclomatic() {
            summary.high_cc_functions += 1;
            summary.high_cc_mass += function.cyclomatic_mass();
        }
        if function.has_high_cognitive() {
            summary.high_cog_functions += 1;
            summary.high_cog_mass += function.cognitive_mass();
        }
        if function.has_high_cyclomatic() || function.has_high_cognitive() {
            findings.complex_functions.push(ComplexFunction {
                path: files[*file_index].path.display().to_string(),
                name: function.name.clone(),
                start_line: function.start_line,
                end_line: function.end_line,
                sloc: function.sloc,
                cyclomatic: function.cyclomatic,
                cognitive: function.cognitive,
            });
        }
    }
    findings
        .complex_functions
        .sort_by(|a, b| (&a.path, a.start_line, &a.name).cmp(&(&b.path, b.start_line, &b.name)));

    findings.clones = clone_groups
        .iter()
        .map(|(shape, members)| CloneGroup {
            shape: format!("{shape:016x}"),
            instances: members
                .iter()
                .map(|(file_index, candidate)| CloneInstance {
                    path: files[*file_index].path.display().to_string(),
                    start_line: candidate.start_line,
                    end_line: candidate.end_line,
                    preview: candidate.preview.clone(),
                })
                .collect(),
        })
        .collect();

    Report {
        slopcheck_version: env!("CARGO_PKG_VERSION"),
        scores: Scores {
            verbosity: ratio(
                summary.verbosity_flagged_loc as f64,
                summary.total_loc as f64,
            ),
            erosion: ratio(summary.high_cc_mass, summary.total_mass),
            cog_erosion: ratio(summary.high_cog_mass, summary.total_cog_mass),
        },
        summary,
        languages,
        findings,
        skipped_files,
    }
}

fn ratio(part: f64, whole: f64) -> f64 {
    if whole > 0.0 { part / whole } else { 0.0 }
}

/// Picks the functions that count, one per qualified name.
///
/// This mirrors scb-check: symbols are indexed by qualified name and a later
/// definition replaces an earlier one. Functions of brace languages that
/// share a name are first told apart by file, line span and parameters, so in
/// practice only Python definitions collapse (a redefined function, or
/// same-named modules outside a package).
fn resolve_functions(files: &[FileFacts]) -> Vec<(usize, &Symbol)> {
    let mut occurrences: HashMap<&str, usize> = HashMap::new();
    for symbol in files.iter().flat_map(|file| &file.symbols) {
        *occurrences
            .entry(symbol.qualified_name.as_str())
            .or_default() += 1;
    }

    let mut order: Vec<String> = Vec::new();
    let mut by_name: HashMap<String, (usize, &Symbol)> = HashMap::new();
    for (index, file) in files.iter().enumerate() {
        for symbol in &file.symbols {
            let is_ambiguous = occurrences[symbol.qualified_name.as_str()] > 1;
            let key =
                if is_ambiguous && symbol.kind == SymbolKind::Function && file.lang != Lang::Python
                {
                    format!(
                        "{}@{}:{}-{}({})",
                        symbol.qualified_name,
                        file.path.display(),
                        symbol.start_line,
                        symbol.end_line,
                        symbol.signature
                    )
                } else {
                    symbol.qualified_name.clone()
                };
            if by_name.insert(key.clone(), (index, symbol)).is_none() {
                order.push(key);
            }
        }
    }
    order
        .iter()
        .map(|key| by_name[key])
        .filter(|(_, symbol)| symbol.kind == SymbolKind::Function)
        .collect()
}

/// Shapes that occur at least twice, each with its blocks in path order.
fn group_clones(files: &[FileFacts]) -> Vec<(u64, Vec<(usize, &CloneCandidate)>)> {
    let mut by_shape: HashMap<u64, Vec<(usize, &CloneCandidate)>> = HashMap::new();
    for (index, file) in files.iter().enumerate() {
        for candidate in &file.clone_candidates {
            by_shape
                .entry(candidate.shape)
                .or_default()
                .push((index, candidate));
        }
    }
    let mut groups: Vec<_> = by_shape
        .into_iter()
        .filter(|(_, members)| members.len() > 1)
        .collect();
    for (_, members) in &mut groups {
        members
            .sort_by_key(|(index, candidate)| (*index, candidate.start_line, candidate.end_line));
    }
    groups.sort_by_key(|(_, members)| {
        let (index, first) = members[0];
        (index, first.start_line, first.end_line)
    });
    groups
}

fn clone_spans_by_file(
    groups: &[(u64, Vec<(usize, &CloneCandidate)>)],
) -> HashMap<usize, Vec<(usize, usize)>> {
    let mut spans: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    for (index, candidate) in groups.iter().flat_map(|(_, members)| members) {
        spans
            .entry(*index)
            .or_default()
            .push((candidate.start_line, candidate.end_line));
    }
    spans
}

/// Source lines that fall inside at least one of the line spans.
fn lines_in_spans(sloc: &LineSet, spans: &[(usize, usize)]) -> LineSet {
    spans
        .iter()
        .flat_map(|&(start, end)| sloc.range(start..=end).copied())
        .collect()
}
