//! SARIF 2.1.0 rendering, for code-scanning tools.

use serde_json::{Value, json};

use crate::report::Report;
use crate::rules::{RuleDescription, Severity};

const CLONE_RULE_ID: &str = "duplicated-block";
const COMPLEXITY_RULE_ID: &str = "complex-function";

/// Builds a SARIF log with one run. Rule findings, duplicated blocks and
/// complex functions all become results; the scores go in the run properties.
pub fn render(report: &Report, catalog: &[RuleDescription]) -> Value {
    let mut rules: Vec<Value> = vec![
        rule_descriptor(
            CLONE_RULE_ID,
            "Block duplicated elsewhere, apart from names and literal values.",
        ),
        rule_descriptor(
            COMPLEXITY_RULE_ID,
            "Function with cyclomatic or cognitive complexity above 10.",
        ),
    ];
    rules.extend(
        catalog
            .iter()
            .map(|rule| rule_descriptor(&rule.id, &rule.message)),
    );

    let mut results = Vec::new();
    for finding in &report.findings.rules {
        let level = match finding.severity {
            Severity::Warning => "warning",
            Severity::Info => "note",
        };
        results.push(result(
            &finding.rule_id,
            level,
            &finding.message,
            &finding.path,
            finding.start_line,
            finding.end_line,
        ));
    }
    for group in &report.findings.clones {
        for instance in &group.instances {
            let others: Vec<String> = group
                .instances
                .iter()
                .filter(|other| {
                    (&other.path, other.start_line) != (&instance.path, instance.start_line)
                })
                .map(|other| format!("{}:{}", other.path, other.start_line))
                .collect();
            let message = format!("Block duplicated at {}.", others.join(", "));
            results.push(result(
                CLONE_RULE_ID,
                "warning",
                &message,
                &instance.path,
                instance.start_line,
                instance.end_line,
            ));
        }
    }
    for function in &report.findings.complex_functions {
        let message = format!(
            "`{}` has cyclomatic complexity {} and cognitive complexity {}.",
            function.name, function.cyclomatic, function.cognitive
        );
        results.push(result(
            COMPLEXITY_RULE_ID,
            "warning",
            &message,
            &function.path,
            function.start_line,
            function.end_line,
        ));
    }

    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "slopcheck",
                    "version": report.slopcheck_version,
                    "rules": rules,
                }
            },
            "results": results,
            "properties": {
                "scores": report.scores,
                "summary": report.summary,
            },
        }],
    })
}

fn rule_descriptor(id: &str, description: &str) -> Value {
    json!({
        "id": id,
        "shortDescription": { "text": description },
    })
}

fn result(
    rule_id: &str,
    level: &str,
    message: &str,
    path: &str,
    start_line: usize,
    end_line: usize,
) -> Value {
    json!({
        "ruleId": rule_id,
        "level": level,
        "message": { "text": message },
        "locations": [{
            "physicalLocation": {
                "artifactLocation": { "uri": path.replace('\\', "/") },
                "region": { "startLine": start_line, "endLine": end_line },
            }
        }],
    })
}
