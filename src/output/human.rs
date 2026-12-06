//! Plain-text rendering for a terminal.

use std::fmt::Write;

use crate::report::Report;

/// Findings listed per section before the rest is summarized as a count.
const SECTION_LIMIT: usize = 50;

/// Renders the scores first, then the findings that explain them.
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    let summary = &report.summary;
    let scores = &report.scores;

    // Writing to a String cannot fail.
    let _ = writeln!(
        out,
        "verbosity  {:.3}   {} of {} source lines flagged ({} by clones, {} by rules)",
        scores.verbosity,
        summary.verbosity_flagged_loc,
        summary.total_loc,
        summary.clone_loc,
        summary.rule_flagged_loc
    );
    let _ = writeln!(
        out,
        "erosion    {:.3}   {} of {} functions have cyclomatic complexity above 10",
        scores.erosion, summary.high_cc_functions, summary.total_functions
    );
    let _ = writeln!(
        out,
        "cognitive  {:.3}   {} of {} functions have cognitive complexity above 10",
        scores.cog_erosion, summary.high_cog_functions, summary.total_functions
    );
    let languages: Vec<String> = report
        .languages
        .iter()
        .map(|(name, language)| format!("{name} {} files / {} lines", language.files, language.loc))
        .collect();
    let _ = writeln!(
        out,
        "scanned    {} files: {}",
        summary.files_scanned,
        languages.join(", ")
    );

    if !report.skipped_files.is_empty() {
        let _ = writeln!(out, "\nskipped files ({}):", report.skipped_files.len());
        list(&mut out, &report.skipped_files, |file| {
            format!("{}: {}", file.path, file.reason)
        });
    }
    if !report.findings.complex_functions.is_empty() {
        let _ = writeln!(
            out,
            "\ncomplex functions ({}):",
            report.findings.complex_functions.len()
        );
        list(&mut out, &report.findings.complex_functions, |function| {
            format!(
                "{}:{} {}  cyclomatic {}, cognitive {}, {} lines",
                function.path,
                function.start_line,
                function.name,
                function.cyclomatic,
                function.cognitive,
                function.sloc
            )
        });
    }
    if !report.findings.clones.is_empty() {
        let _ = writeln!(
            out,
            "\nduplicated blocks ({} groups):",
            report.findings.clones.len()
        );
        list(&mut out, &report.findings.clones, |group| {
            let places: Vec<String> = group
                .instances
                .iter()
                .map(|instance| {
                    format!(
                        "{}:{}-{}",
                        instance.path, instance.start_line, instance.end_line
                    )
                })
                .collect();
            let preview = group
                .instances
                .first()
                .map_or("", |instance| instance.preview.as_str());
            format!("{}\n      {}", places.join("  "), preview)
        });
    }
    if !report.findings.rules.is_empty() {
        let _ = writeln!(out, "\nrule findings ({}):", report.findings.rules.len());
        list(&mut out, &report.findings.rules, |finding| {
            format!(
                "{}:{}:{} {}  {}",
                finding.path, finding.start_line, finding.column, finding.rule_id, finding.message
            )
        });
    }
    out
}

fn list<T>(out: &mut String, items: &[T], describe: impl Fn(&T) -> String) {
    for item in items.iter().take(SECTION_LIMIT) {
        let _ = writeln!(out, "  {}", describe(item));
    }
    if items.len() > SECTION_LIMIT {
        let _ = writeln!(
            out,
            "  ... and {} more (use --format json for the full list)",
            items.len() - SECTION_LIMIT
        );
    }
}
