//! Duplicated code: syntax blocks that are identical once names and literal
//! values are abstracted away.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use tree_sitter::Node;

use crate::lang::{Lang, Spec};
use crate::sloc::{LineSet, plain_string_statement, split_lines};

/// Blocks with fewer source lines than this are not clone candidates.
pub const MIN_CLONE_LINES: usize = 3;

/// A block that may turn out to be duplicated elsewhere.
#[derive(Clone, Debug)]
pub struct CloneCandidate {
    pub start_line: usize,
    pub end_line: usize,
    /// Equal for blocks with the same normalized shape.
    pub shape: u64,
    /// First line of the block, for display.
    pub preview: String,
}

/// Finds every block of a file that is big enough to be compared.
pub fn candidates(lang: Lang, source: &str, root: Node<'_>, sloc: &LineSet) -> Vec<CloneCandidate> {
    let spec = lang.spec();
    let bytes = source.as_bytes();
    let text_lines = split_lines(source);
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
        if !spec.clone_nodes.contains(&node.kind()) {
            continue;
        }
        if lang == Lang::Python && is_type_checking_block(node, bytes) {
            continue;
        }
        let start_line = node.start_position().row + 1;
        let end_line = node.end_position().row + 1;
        if sloc.range(start_line..=end_line).count() < MIN_CLONE_LINES {
            continue;
        }
        found.push(CloneCandidate {
            start_line,
            end_line,
            shape: shape_hash(node, lang, spec, bytes),
            preview: text_lines
                .get(start_line - 1)
                .map(|line| line.trim().to_string())
                .unwrap_or_default(),
        });
    }
    found.sort_by_key(|candidate| (candidate.start_line, candidate.end_line));
    found
}

/// `if TYPE_CHECKING:` blocks hold imports that legitimately repeat.
fn is_type_checking_block(node: Node<'_>, source: &[u8]) -> bool {
    node.child_by_field_name("condition")
        .and_then(|condition| condition.utf8_text(source).ok())
        .is_some_and(|text| text == "TYPE_CHECKING" || text == "typing.TYPE_CHECKING")
}

fn shape_hash(node: Node<'_>, lang: Lang, spec: &'static Spec, source: &[u8]) -> u64 {
    let mut normalizer = Normalizer {
        lang,
        spec,
        source,
        names: HashMap::new(),
        // DefaultHasher::new() uses fixed keys, so the hash is stable per build.
        hasher: std::collections::hash_map::DefaultHasher::new(),
    };
    normalizer.visit(node);
    normalizer.hasher.finish()
}

/// Streams a canonical form of a subtree into a hasher. Identifiers become
/// placeholders numbered by first appearance, literals become their category,
/// and comments and docstrings are dropped.
struct Normalizer<'a> {
    lang: Lang,
    spec: &'static Spec,
    source: &'a [u8],
    names: HashMap<&'a [u8], usize>,
    hasher: std::collections::hash_map::DefaultHasher,
}

impl<'a> Normalizer<'a> {
    fn visit(&mut self, node: Node<'_>) {
        let kind = node.kind();
        if self.spec.identifiers.contains(&kind) {
            let name = &self.source[node.byte_range()];
            let next = self.names.len() + 1;
            let index = *self.names.entry(name).or_insert(next);
            ("identifier", index).hash(&mut self.hasher);
            return;
        }
        if self.spec.literals.contains(&kind) {
            ("literal", literal_category(self.lang, kind)).hash(&mut self.hasher);
            return;
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node
            .children(&mut cursor)
            .filter(|child| !self.is_dropped(*child))
            .collect();
        ("node", kind, children.len()).hash(&mut self.hasher);
        for child in children {
            self.visit(child);
        }
    }

    fn is_dropped(&self, node: Node<'_>) -> bool {
        self.spec.comments.contains(&node.kind())
            || (self.lang == Lang::Python && plain_string_statement(node, self.source).is_some())
    }
}

/// Literals of the same category are interchangeable between clones.
fn literal_category(lang: Lang, kind: &str) -> &'static str {
    if lang == Lang::Python {
        return match kind {
            "integer" => "int",
            "float" | "imaginary" => "float",
            "true" | "false" => "bool",
            "none" => "none",
            _ => "string",
        };
    }
    if kind.contains("string") || kind.contains("char") {
        "string"
    } else if kind.contains("float") {
        "float"
    } else if kind.contains("bool") || kind == "false" || kind == "true" {
        "bool"
    } else if kind.contains("null") || kind == "none" || kind == "undefined" {
        "none"
    } else {
        "other"
    }
}
