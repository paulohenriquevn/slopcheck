//! Source lines of code: the lines that carry code, as opposed to comments,
//! blank lines, docstrings and lone delimiters.

use std::collections::BTreeSet;

use tree_sitter::Node;

use crate::lang::{Lang, Spec};

/// One-indexed numbers of the lines that count as source.
pub type LineSet = BTreeSet<usize>;

/// Characters that do not make a line count on their own in brace languages.
const DELIMITERS: &str = "{}[]();,:";

/// Computes the source lines of a parsed file.
pub fn source_lines(lang: Lang, source: &str, root: Node<'_>) -> LineSet {
    match lang {
        Lang::Python => python_source_lines(source, root),
        _ => brace_language_source_lines(source, root, lang.spec()),
    }
}

/// Splits on `\n`, dropping the carriage return of CRLF files.
pub fn split_lines(source: &str) -> Vec<&str> {
    source
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// A line counts when something other than comments, whitespace and lone
/// delimiters is left on it.
fn brace_language_source_lines(source: &str, root: Node<'_>, spec: &Spec) -> LineSet {
    let comments = comment_spans_by_row(root, spec);
    split_lines(source)
        .iter()
        .enumerate()
        .filter(|(row, line)| {
            let code = without_spans(
                line.as_bytes(),
                comments.get(row).map_or(&[][..], Vec::as_slice),
            );
            let code = String::from_utf8_lossy(&code);
            let code = code.trim();
            !code.is_empty() && !code.chars().all(|character| DELIMITERS.contains(character))
        })
        .map(|(row, _)| row + 1)
        .collect()
}

/// Byte column ranges covered by comments, keyed by zero-indexed row.
fn comment_spans_by_row(
    root: Node<'_>,
    spec: &Spec,
) -> std::collections::HashMap<usize, Vec<(usize, usize)>> {
    let mut spans: std::collections::HashMap<usize, Vec<(usize, usize)>> = Default::default();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if spec.comments.contains(&node.kind()) {
            let (start, end) = (node.start_position(), node.end_position());
            for row in start.row..=end.row {
                let from = if row == start.row { start.column } else { 0 };
                let to = if row == end.row {
                    end.column
                } else {
                    usize::MAX
                };
                spans.entry(row).or_default().push((from, to));
            }
            continue;
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    for row_spans in spans.values_mut() {
        row_spans.sort_unstable();
    }
    spans
}

fn without_spans(line: &[u8], spans: &[(usize, usize)]) -> Vec<u8> {
    let mut kept = Vec::with_capacity(line.len());
    let mut cursor = 0;
    for &(start, end) in spans {
        let start = start.min(line.len());
        let end = end.min(line.len()).max(start);
        if start > cursor {
            kept.extend_from_slice(&line[cursor..start]);
        }
        cursor = cursor.max(end);
    }
    kept.extend_from_slice(&line[cursor..]);
    kept
}

/// A Python line counts when a token starts on it, the way the standard
/// `tokenize` module sees tokens: comments and line continuations are not
/// tokens, and a string that spans lines is one token on its first line.
/// String statements that own their lines (docstrings) are then removed.
fn python_source_lines(source: &str, root: Node<'_>) -> LineSet {
    let mut lines = LineSet::new();
    collect_python_token_rows(root, source.as_bytes(), &mut lines);
    let text_lines = split_lines(source);
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let Some(literal) = plain_string_statement(node, source.as_bytes())
            && owns_its_lines(literal, &text_lines)
        {
            for row in literal.start_position().row..=literal.end_position().row {
                lines.remove(&(row + 1));
            }
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor));
    }
    lines
}

fn collect_python_token_rows(node: Node<'_>, source: &[u8], lines: &mut LineSet) {
    match node.kind() {
        "comment" | "line_continuation" => {}
        "string" => collect_python_string_rows(node, source, lines),
        _ if node.child_count() == 0 => {
            // An empty file is a childless root with no text: not a token.
            if node.end_byte() > node.start_byte() {
                lines.insert(node.start_position().row + 1);
            }
        }
        _ => {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                collect_python_token_rows(child, source, lines);
            }
        }
    }
}

/// A plain string is a single token. An f-string is tokenized piecewise: its
/// opening quote, the tokens of each replacement field, its closing quote, and
/// a new literal piece after every escaped brace (`{{` or `}}`).
fn collect_python_string_rows(node: Node<'_>, source: &[u8], lines: &mut LineSet) {
    lines.insert(node.start_position().row + 1);
    if !python_string_prefix(node, source).contains('f') {
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "interpolation" => collect_python_token_rows(child, source, lines),
            "string_end" => {
                lines.insert(child.start_position().row + 1);
            }
            "string_content" => {
                let mut pieces = child.walk();
                for piece in child.children(&mut pieces) {
                    if piece.kind() == "escape_interpolation" {
                        lines.insert(piece.start_position().row + 1);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Lowercased characters before the opening quote of a string literal.
pub fn python_string_prefix(literal: Node<'_>, source: &[u8]) -> String {
    let text = literal.utf8_text(source).unwrap_or_default();
    text.chars()
        .take_while(|character| *character != '"' && *character != '\'')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Returns the literal of a statement that is nothing but a string, unless
/// the string is bytes or an f-string.
pub fn plain_string_statement<'tree>(node: Node<'tree>, source: &[u8]) -> Option<Node<'tree>> {
    if node.kind() != "expression_statement" || node.named_child_count() != 1 {
        return None;
    }
    let literal = node.named_child(0)?;
    if literal.kind() != "string" {
        return None;
    }
    let prefix = python_string_prefix(literal, source);
    (!prefix.contains('b') && !prefix.contains('f')).then_some(literal)
}

fn owns_its_lines(literal: Node<'_>, text_lines: &[&str]) -> bool {
    let (start, end) = (literal.start_position(), literal.end_position());
    let before = text_lines.get(start.row).map_or(&[][..], |line| {
        &line.as_bytes()[..start.column.min(line.len())]
    });
    let after = text_lines.get(end.row).map_or(&[][..], |line| {
        &line.as_bytes()[end.column.min(line.len())..]
    });
    is_blank(before) && is_blank(after)
}

fn is_blank(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes).trim().is_empty()
}

/// Counts the source lines inside the line span of `node`.
pub fn count_in_span(node: Node<'_>, lines: &LineSet) -> usize {
    let start = node.start_position().row + 1;
    let end = node.end_position().row + 1;
    lines.range(start..=end).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ast_grep_core::tree_sitter::LanguageExt;

    fn lines_of(lang: Lang, source: &str) -> Vec<usize> {
        let tree = lang.ast_grep(source);
        let root = tree.root().get_inner_node();
        assert!(!root.has_error(), "fixture must parse");
        source_lines(lang, source, root).into_iter().collect()
    }

    #[test]
    fn empty_file_has_no_source_lines() {
        assert!(lines_of(Lang::Python, "").is_empty());
        assert!(lines_of(Lang::Rust, "").is_empty());
    }

    #[test]
    fn python_comments_and_blank_lines_do_not_count() {
        let source = "# header\n\nx = 1  # trailing\n\n# footer\n";
        assert_eq!(lines_of(Lang::Python, source), vec![3]);
    }

    #[test]
    fn python_docstring_does_not_count() {
        let source = "def f():\n    \"\"\"Doc.\n\n    More.\n    \"\"\"\n    return 1\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1, 6]);
    }

    #[test]
    fn python_multiline_string_counts_on_its_first_line_only() {
        let source = "x = \"\"\"\nbody\n\"\"\"\ny = 2\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1, 4]);
    }

    #[test]
    fn python_fstring_counts_the_lines_of_its_replacement_fields() {
        let source = "x = f\"\"\"a {\n    y\n} b\n tail\"\"\"\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1, 2, 3, 4]);
    }

    #[test]
    fn python_fstring_counts_the_lines_of_its_escaped_braces() {
        let source = "x = f\"\"\"a\n{{b}}\nc\n{{d}}\n\"\"\"\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1, 2, 4, 5]);
    }

    #[test]
    fn python_bytes_and_fstring_statements_count() {
        let source = "b\"raw\"\nf\"{x}\"\n\"plain\"\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1, 2]);
    }

    #[test]
    fn python_string_statement_sharing_its_line_counts() {
        let source = "\"plain\"; x = 1\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1]);
    }

    #[test]
    fn brace_language_lone_delimiters_do_not_count() {
        let source = "fn f() {\n    g(\n        1,\n    );\n}\n";
        assert_eq!(lines_of(Lang::Rust, source), vec![1, 2, 3]);
    }

    #[test]
    fn brace_language_comments_do_not_count() {
        let source =
            "// line\n/* block\n   more */ let x = 1;\nlet y = 2; // trailing\n/** doc */\n";
        assert_eq!(lines_of(Lang::JavaScript, source), vec![3, 4]);
    }

    #[test]
    fn crlf_line_endings_do_not_change_the_count() {
        let source = "x = 1\r\n\r\n# c\r\ny = 2\r\n";
        assert_eq!(lines_of(Lang::Python, source), vec![1, 4]);
    }
}
