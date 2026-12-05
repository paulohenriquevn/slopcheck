//! Supported languages and the syntax facts the analysis needs from each one.
//!
//! The node-kind tables for Python, JavaScript, TypeScript and Rust follow the
//! counting model of scb-check 0.2.0, the tool behind the SlopCodeBench scores,
//! so that the numbers stay comparable. Go and TSX are not covered by that tool;
//! their tables apply the same model to those grammars.

use std::borrow::Cow;
use std::path::Path;

use ast_grep_core::Language;
use ast_grep_core::matcher::{Pattern, PatternBuilder, PatternError};
use ast_grep_core::tree_sitter::{LanguageExt, StrDoc, TSLanguage};
use serde::{Deserialize, Serialize};

/// A language slopcheck can parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Go,
    JavaScript,
    Python,
    Rust,
    Tsx,
    TypeScript,
}

/// File extensions mapped to the language that parses them.
const EXTENSIONS: &[(&str, Lang)] = &[
    ("cjs", Lang::JavaScript),
    ("cts", Lang::TypeScript),
    ("go", Lang::Go),
    ("js", Lang::JavaScript),
    ("jsx", Lang::JavaScript),
    ("mjs", Lang::JavaScript),
    ("mts", Lang::TypeScript),
    ("py", Lang::Python),
    ("pyw", Lang::Python),
    ("rs", Lang::Rust),
    ("ts", Lang::TypeScript),
    ("tsx", Lang::Tsx),
];

/// Node kinds that drive counting for one language.
pub struct Spec {
    /// Nodes that define a function or method.
    pub functions: &'static [&'static str],
    /// Function nodes that only count when assigned to a name.
    pub anonymous_functions: &'static [&'static str],
    /// Nodes that define a named type and own the functions inside them.
    pub classes: &'static [&'static str],
    /// Nodes that own functions without being a symbol themselves (Rust `impl`).
    pub owner_contexts: &'static [&'static str],
    /// Function body nodes, skipped while looking for the parameter list.
    pub bodies: &'static [&'static str],
    /// Nodes that add one path to cyclomatic complexity.
    pub cyclomatic: &'static [&'static str],
    /// Nodes that add a nesting-weighted break to cognitive complexity.
    pub cognitive_breaks: &'static [&'static str],
    /// Nodes that add a flat one to cognitive complexity.
    pub jumps: &'static [&'static str],
    /// Nodes that may be a boolean operation.
    pub boolean_expressions: &'static [&'static str],
    /// Operator tokens that make a `boolean_expressions` node count. Empty
    /// means every such node counts.
    pub boolean_operators: &'static [&'static str],
    pub comments: &'static [&'static str],
    /// Nodes considered as clone candidates.
    pub clone_nodes: &'static [&'static str],
    pub identifiers: &'static [&'static str],
    pub literals: &'static [&'static str],
}

const GENERIC_IDENTIFIERS: &[&str] = &[
    "identifier",
    "field_identifier",
    "property_identifier",
    "type_identifier",
    "variable",
];

const PYTHON: Spec = Spec {
    functions: &["function_definition"],
    anonymous_functions: &[],
    classes: &["class_definition"],
    owner_contexts: &[],
    bodies: &["block"],
    cyclomatic: &[
        "if_statement",
        "elif_clause",
        "for_statement",
        "while_statement",
        "except_clause",
        "assert_statement",
        "list_comprehension",
        "set_comprehension",
        "dictionary_comprehension",
        "generator_expression",
        "conditional_expression",
        "if_clause",
    ],
    cognitive_breaks: &[
        "if_statement",
        "elif_clause",
        "else_clause",
        "for_statement",
        "while_statement",
        "except_clause",
        "conditional_expression",
    ],
    jumps: &["break_statement", "continue_statement"],
    boolean_expressions: &["boolean_operator"],
    boolean_operators: &[],
    comments: &["comment"],
    clone_nodes: &[
        "function_definition",
        "if_statement",
        "for_statement",
        "while_statement",
        "with_statement",
        "try_statement",
        "match_statement",
    ],
    identifiers: &["identifier"],
    literals: &[
        "string",
        "string_content",
        "f_string",
        "string_fragment",
        "bytes",
        "integer",
        "float",
        "imaginary",
        "true",
        "false",
        "none",
    ],
};

const ECMASCRIPT_FUNCTIONS: &[&str] = &[
    "arrow_function",
    "function",
    "function_declaration",
    "generator_function",
    "generator_function_declaration",
    "method_definition",
];
const ECMASCRIPT_BRANCHES_AND_LOOPS: &[&str] = &[
    "catch_clause",
    "if_statement",
    "switch_statement",
    "ternary_expression",
    "do_statement",
    "for_in_statement",
    "for_statement",
    "while_statement",
];

const ECMASCRIPT: Spec = Spec {
    functions: ECMASCRIPT_FUNCTIONS,
    anonymous_functions: &["arrow_function", "function", "generator_function"],
    classes: &["class_declaration"],
    owner_contexts: &[],
    bodies: &["statement_block"],
    cyclomatic: ECMASCRIPT_BRANCHES_AND_LOOPS,
    cognitive_breaks: ECMASCRIPT_BRANCHES_AND_LOOPS,
    jumps: &["break_statement", "continue_statement"],
    boolean_expressions: &["binary_expression"],
    boolean_operators: &["&&", "||"],
    comments: &["comment"],
    clone_nodes: &[
        "arrow_function",
        "function",
        "function_declaration",
        "generator_function",
        "generator_function_declaration",
        "method_definition",
        "catch_clause",
        "if_statement",
        "switch_statement",
        "ternary_expression",
        "do_statement",
        "for_in_statement",
        "for_statement",
        "while_statement",
    ],
    identifiers: GENERIC_IDENTIFIERS,
    literals: &[
        "false",
        "null",
        "number",
        "regex",
        "string",
        "string_fragment",
        "template_string",
        "true",
        "undefined",
    ],
};

const RUST_BRANCHES_AND_LOOPS: &[&str] = &[
    "if_expression",
    "match_expression",
    "for_expression",
    "loop_expression",
    "while_expression",
];

const RUST: Spec = Spec {
    functions: &["function_item"],
    anonymous_functions: &[],
    classes: &["enum_item", "struct_item", "trait_item"],
    owner_contexts: &["impl_item"],
    bodies: &["block"],
    cyclomatic: RUST_BRANCHES_AND_LOOPS,
    cognitive_breaks: RUST_BRANCHES_AND_LOOPS,
    jumps: &["break_expression", "continue_expression"],
    boolean_expressions: &["binary_expression"],
    boolean_operators: &["&&", "||"],
    comments: &["block_comment", "line_comment"],
    clone_nodes: &[
        "for_expression",
        "function_item",
        "if_expression",
        "loop_expression",
        "match_expression",
        "while_expression",
    ],
    identifiers: GENERIC_IDENTIFIERS,
    literals: &[
        "boolean_literal",
        "char_literal",
        "float_literal",
        "integer_literal",
        "raw_string_literal",
        "string_literal",
    ],
};

const GO_BRANCHES_AND_LOOPS: &[&str] = &[
    "if_statement",
    "expression_switch_statement",
    "type_switch_statement",
    "select_statement",
    "for_statement",
];

/// Go follows the same model as the other brace languages: one path per
/// branching statement (a `switch` counts once, like in JavaScript), and
/// function literals count toward the function that contains them, like Rust
/// closures.
const GO: Spec = Spec {
    functions: &["function_declaration", "method_declaration"],
    anonymous_functions: &[],
    classes: &[],
    owner_contexts: &[],
    bodies: &["block"],
    cyclomatic: GO_BRANCHES_AND_LOOPS,
    cognitive_breaks: GO_BRANCHES_AND_LOOPS,
    jumps: &["break_statement", "continue_statement"],
    boolean_expressions: &["binary_expression"],
    boolean_operators: &["&&", "||"],
    comments: &["comment"],
    clone_nodes: &[
        "function_declaration",
        "method_declaration",
        "func_literal",
        "if_statement",
        "expression_switch_statement",
        "type_switch_statement",
        "select_statement",
        "for_statement",
    ],
    identifiers: &[
        "identifier",
        "field_identifier",
        "package_identifier",
        "type_identifier",
    ],
    literals: &[
        "false",
        "float_literal",
        "imaginary_literal",
        "int_literal",
        "interpreted_string_literal",
        "nil",
        "raw_string_literal",
        "rune_literal",
        "true",
    ],
};

impl Lang {
    pub const ALL: [Lang; 6] = [
        Lang::Go,
        Lang::JavaScript,
        Lang::Python,
        Lang::Rust,
        Lang::Tsx,
        Lang::TypeScript,
    ];

    /// Language for a file path, decided by its extension.
    pub fn for_path(path: &Path) -> Option<Lang> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        EXTENSIONS
            .iter()
            .find(|(known, _)| *known == extension)
            .map(|(_, lang)| *lang)
    }

    /// Every supported extension, for error messages.
    pub fn supported_extensions() -> String {
        EXTENSIONS
            .iter()
            .map(|(extension, _)| format!(".{extension}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Lowercase name used in reports and rule files.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Go => "go",
            Lang::JavaScript => "javascript",
            Lang::Python => "python",
            Lang::Rust => "rust",
            Lang::Tsx => "tsx",
            Lang::TypeScript => "typescript",
        }
    }

    pub fn spec(self) -> &'static Spec {
        match self {
            Lang::Go => &GO,
            Lang::JavaScript | Lang::Tsx | Lang::TypeScript => &ECMASCRIPT,
            Lang::Python => &PYTHON,
            Lang::Rust => &RUST,
        }
    }

    fn grammar(self) -> TSLanguage {
        match self {
            Lang::Go => tree_sitter_go::LANGUAGE.into(),
            Lang::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Lang::Python => tree_sitter_python::LANGUAGE.into(),
            Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
            Lang::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Lang::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        }
    }

    /// Whether `$` cannot start an identifier, so rule patterns need another
    /// character for metavariables while they are parsed.
    fn rejects_dollar_identifiers(self) -> bool {
        matches!(self, Lang::Go | Lang::Python | Lang::Rust)
    }
}

/// Stand-in for `$` in metavariables of languages that reject it.
const EXPANDO: char = 'µ';

impl Language for Lang {
    fn kind_to_id(&self, kind: &str) -> u16 {
        self.grammar().id_for_node_kind(kind, true)
    }

    fn field_to_id(&self, field: &str) -> Option<u16> {
        self.grammar().field_id_for_name(field).map(|id| id.get())
    }

    fn build_pattern(&self, builder: &PatternBuilder) -> Result<Pattern, PatternError> {
        builder.build(|source| StrDoc::try_new(source, *self))
    }

    fn expando_char(&self) -> char {
        if self.rejects_dollar_identifiers() {
            EXPANDO
        } else {
            '$'
        }
    }

    fn pre_process_pattern<'q>(&self, query: &'q str) -> Cow<'q, str> {
        if !self.rejects_dollar_identifiers() || !query.contains('$') {
            return Cow::Borrowed(query);
        }
        Cow::Owned(replace_metavariable_sigils(query))
    }

    fn from_path<P: AsRef<Path>>(path: P) -> Option<Self> {
        Lang::for_path(path.as_ref())
    }
}

impl LanguageExt for Lang {
    fn get_ts_language(&self) -> TSLanguage {
        self.grammar()
    }
}

/// Rewrites the `$` of metavariables (`$A`, `$$A`, `$$$A`, `$$$`) to
/// [`EXPANDO`], leaving any other `$` alone.
fn replace_metavariable_sigils(query: &str) -> String {
    let mut out = String::with_capacity(query.len());
    let mut pending = 0usize;
    let flush = |out: &mut String, count: usize, is_metavariable: bool| {
        let sigil = if is_metavariable { EXPANDO } else { '$' };
        out.extend(std::iter::repeat_n(sigil, count));
    };
    for character in query.chars() {
        if character == '$' {
            pending += 1;
            continue;
        }
        let names_metavariable = character.is_ascii_uppercase() || character == '_';
        flush(&mut out, pending, names_metavariable || pending == 3);
        pending = 0;
        out.push(character);
    }
    flush(&mut out, pending, pending == 3);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_decides_the_language() {
        assert_eq!(Lang::for_path(Path::new("a/b.py")), Some(Lang::Python));
        assert_eq!(Lang::for_path(Path::new("a/b.TSX")), Some(Lang::Tsx));
        assert_eq!(Lang::for_path(Path::new("a/b.mjs")), Some(Lang::JavaScript));
        assert_eq!(Lang::for_path(Path::new("main.go")), Some(Lang::Go));
    }

    #[test]
    fn unknown_extension_has_no_language() {
        assert_eq!(Lang::for_path(Path::new("README.md")), None);
        assert_eq!(Lang::for_path(Path::new("Makefile")), None);
    }

    #[test]
    fn metavariable_sigils_are_rewritten() {
        assert_eq!(replace_metavariable_sigils("$A == $_B"), "µA == µ_B");
        assert_eq!(replace_metavariable_sigils("f($$$ARGS)"), "f(µµµARGS)");
        assert_eq!(replace_metavariable_sigils("f($$$)"), "f(µµµ)");
    }

    #[test]
    fn dollar_that_is_not_a_metavariable_is_kept() {
        assert_eq!(replace_metavariable_sigils("cost = $5"), "cost = $5");
        assert_eq!(replace_metavariable_sigils("a$"), "a$");
    }
}
