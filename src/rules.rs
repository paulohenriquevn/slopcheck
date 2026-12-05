//! The slop rule catalog: structural patterns that mark code as more verbose
//! or more defensive than it needs to be.
//!
//! Rules are ast-grep YAML documents compiled into the binary. A rule file
//! written for one grammar is compiled once per language that shares it, so a
//! JavaScript rule also runs on TypeScript and TSX.

use ast_grep_config::{GlobalRules, RuleConfig, SerializableRuleConfig, from_multiple};
use ast_grep_core::AstGrep;
use ast_grep_core::tree_sitter::StrDoc;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::lang::Lang;

/// How much a finding weighs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Shown on request; does not count toward verbosity by default.
    Info,
    /// Counts toward verbosity.
    Warning,
}

/// A rule file and the languages its rules are compiled for.
struct RuleFile {
    origin: &'static str,
    yaml: &'static str,
    languages: &'static [Lang],
}

const RULE_FILES: &[RuleFile] = &[
    RuleFile {
        origin: "rules/python.yaml",
        yaml: include_str!("../rules/python.yaml"),
        languages: &[Lang::Python],
    },
    RuleFile {
        origin: "rules/ecmascript.yaml",
        yaml: include_str!("../rules/ecmascript.yaml"),
        languages: &[Lang::JavaScript, Lang::TypeScript, Lang::Tsx],
    },
    RuleFile {
        origin: "rules/typescript.yaml",
        yaml: include_str!("../rules/typescript.yaml"),
        languages: &[Lang::TypeScript, Lang::Tsx],
    },
    RuleFile {
        origin: "rules/go.yaml",
        yaml: include_str!("../rules/go.yaml"),
        languages: &[Lang::Go],
    },
    RuleFile {
        origin: "rules/rust.yaml",
        yaml: include_str!("../rules/rust.yaml"),
        languages: &[Lang::Rust],
    },
];

/// One place where a rule matched.
#[derive(Clone, Debug)]
pub struct RuleHit {
    pub rule_id: String,
    pub severity: Severity,
    pub message: String,
    pub start_line: usize,
    pub end_line: usize,
    /// One-indexed column of the first character.
    pub column: usize,
}

/// What a rule is, for listing the catalog.
#[derive(Clone, Debug, Serialize)]
pub struct RuleDescription {
    pub id: String,
    pub severity: Severity,
    pub languages: Vec<Lang>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

struct CompiledRule {
    language: Lang,
    severity: Severity,
    config: RuleConfig<Lang>,
}

/// The compiled catalog.
pub struct RuleSet {
    rules: Vec<CompiledRule>,
}

impl RuleSet {
    /// Compiles the rules shipped with slopcheck.
    pub fn builtin() -> Result<Self> {
        let globals = GlobalRules::default();
        let mut rules = Vec::new();
        for file in RULE_FILES {
            let invalid = |message: String| Error::Rule {
                origin: file.origin.to_string(),
                message,
            };
            let documents: Vec<SerializableRuleConfig<Lang>> =
                from_multiple(file.yaml).map_err(|error| invalid(error.to_string()))?;
            for document in documents {
                let Some(severity) = severity_of(&document.severity) else {
                    continue;
                };
                for &language in file.languages {
                    let mut for_language = document.clone();
                    for_language.language = language;
                    let id = for_language.id.clone();
                    let config = RuleConfig::try_from(for_language, &globals).map_err(|error| {
                        invalid(format!("rule `{id}` for {}: {error}", language.name()))
                    })?;
                    rules.push(CompiledRule {
                        language,
                        severity,
                        config,
                    });
                }
            }
        }
        Ok(RuleSet { rules })
    }

    /// A catalog with no rules, for runs that only want the counts.
    pub fn empty() -> Self {
        RuleSet { rules: Vec::new() }
    }

    /// Runs every rule of `language` over a parsed file.
    pub fn scan(&self, language: Lang, tree: &AstGrep<StrDoc<Lang>>) -> Vec<RuleHit> {
        let mut hits = Vec::new();
        for rule in self.rules.iter().filter(|rule| rule.language == language) {
            for found in tree.root().find_all(&rule.config.matcher) {
                let start = found.start_pos();
                hits.push(RuleHit {
                    rule_id: rule.config.id.clone(),
                    severity: rule.severity,
                    message: rule.config.get_message(&found),
                    start_line: start.line() + 1,
                    end_line: found.end_pos().line() + 1,
                    column: start.column(&found) + 1,
                });
            }
        }
        hits.sort_by(|a, b| {
            (a.start_line, a.column, &a.rule_id).cmp(&(b.start_line, b.column, &b.rule_id))
        });
        hits
    }

    /// Lists the catalog. A rule id shared by several languages is one entry
    /// per distinct severity and message.
    pub fn describe(&self) -> Vec<RuleDescription> {
        let mut described: Vec<RuleDescription> = Vec::new();
        for rule in &self.rules {
            let same_rule = described.iter_mut().find(|entry| {
                entry.id == rule.config.id
                    && entry.severity == rule.severity
                    && entry.message == rule.config.message
            });
            match same_rule {
                Some(entry) => entry.languages.push(rule.language),
                None => described.push(RuleDescription {
                    id: rule.config.id.clone(),
                    severity: rule.severity,
                    languages: vec![rule.language],
                    message: rule.config.message.clone(),
                    note: rule.config.note.clone(),
                }),
            }
        }
        described.sort_by(|a, b| (&a.id, &a.languages).cmp(&(&b.id, &b.languages)));
        described
    }
}

/// Maps the ast-grep severity of a rule file to ours. `off` disables a rule.
fn severity_of(severity: &ast_grep_config::Severity) -> Option<Severity> {
    use ast_grep_config::Severity as Declared;
    match severity {
        Declared::Off => None,
        Declared::Hint | Declared::Info => Some(Severity::Info),
        Declared::Warning | Declared::Error => Some(Severity::Warning),
    }
}
