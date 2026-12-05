//! Functions and classes found in a file, with the size and complexity of
//! each function.
//!
//! Which definitions count, and how they are named, follows scb-check 0.2.0 so
//! that function totals stay comparable with the SlopCodeBench scores. Two
//! consequences are worth knowing: in Python only definitions placed directly
//! in a module, class or function body are counted (not those nested under an
//! `if` or `try`), and in JavaScript and TypeScript an anonymous function only
//! counts when an enclosing declaration gives it a name.

use std::path::Path;

use tree_sitter::Node;

use crate::lang::{Lang, Spec};
use crate::sloc::{LineSet, count_in_span};

/// Functions above this complexity are the "high-complexity" ones.
pub const HIGH_COMPLEXITY_THRESHOLD: u32 = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    Class,
    Function,
}

/// A named definition found while walking a file.
#[derive(Clone, Debug)]
pub struct Symbol {
    pub kind: SymbolKind,
    pub name: String,
    /// Dotted path: module, enclosing definitions, then the name.
    pub qualified_name: String,
    pub start_line: usize,
    pub end_line: usize,
    /// Source lines inside the definition.
    pub sloc: usize,
    pub cyclomatic: u32,
    pub cognitive: u32,
    /// Parameter names joined by commas; empty for Python and for classes.
    pub signature: String,
}

impl Symbol {
    /// Complexity weighted by size: `complexity * sqrt(sloc)`.
    pub fn cyclomatic_mass(&self) -> f64 {
        f64::from(self.cyclomatic) * (self.sloc as f64).sqrt()
    }

    pub fn cognitive_mass(&self) -> f64 {
        f64::from(self.cognitive) * (self.sloc as f64).sqrt()
    }

    pub fn has_high_cyclomatic(&self) -> bool {
        self.cyclomatic > HIGH_COMPLEXITY_THRESHOLD
    }

    pub fn has_high_cognitive(&self) -> bool {
        self.cognitive > HIGH_COMPLEXITY_THRESHOLD
    }
}

/// Collects the symbols of one parsed file, in definition order.
pub fn collect(
    lang: Lang,
    path: &Path,
    source: &str,
    root: Node<'_>,
    sloc: &LineSet,
) -> Vec<Symbol> {
    let mut walker = Walker {
        spec: lang.spec(),
        source: source.as_bytes(),
        sloc,
        symbols: Vec::new(),
    };
    if lang == Lang::Python {
        let module = python_module_name(path);
        walker.visit_python_children(root, &Owner::module(module));
    } else {
        let module = brace_language_module_name(path);
        walker.visit_node(root, &Owner::module(module), &mut Vec::new());
    }
    walker.symbols
}

/// Where a definition lives: the module and the definitions around it.
struct Owner {
    module: String,
    qualified_name: Option<String>,
}

impl Owner {
    fn module(module: String) -> Self {
        Owner {
            module,
            qualified_name: None,
        }
    }

    fn qualify(&self, name: &str) -> String {
        match &self.qualified_name {
            Some(owner) => format!("{owner}.{name}"),
            None => format!("{}.{name}", self.module),
        }
    }

    fn inside(&self, qualified_name: String) -> Owner {
        Owner {
            module: self.module.clone(),
            qualified_name: Some(qualified_name),
        }
    }
}

struct Walker<'a> {
    spec: &'static Spec,
    source: &'a [u8],
    sloc: &'a LineSet,
    symbols: Vec<Symbol>,
}

impl<'tree> Walker<'_> {
    fn text(&self, node: Node<'tree>) -> String {
        node.utf8_text(self.source).unwrap_or_default().to_string()
    }

    fn push_class(&mut self, node: Node<'tree>, name: String, qualified_name: String) {
        self.symbols.push(Symbol {
            kind: SymbolKind::Class,
            name,
            qualified_name,
            start_line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            sloc: count_in_span(node, self.sloc),
            cyclomatic: 1,
            cognitive: 0,
            signature: String::new(),
        });
    }

    fn push_function(
        &mut self,
        node: Node<'tree>,
        name: String,
        qualified_name: String,
        signature: String,
    ) {
        let mut cursor = node.walk();
        let cognitive = node
            .children(&mut cursor)
            .map(|child| cognitive_complexity(child, self.spec, 0))
            .sum();
        self.symbols.push(Symbol {
            kind: SymbolKind::Function,
            name,
            qualified_name,
            start_line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            sloc: count_in_span(node, self.sloc),
            cyclomatic: 1 + cyclomatic_increment(node, self.spec),
            cognitive,
            signature,
        });
    }

    // Python -----------------------------------------------------------------

    fn visit_python_children(&mut self, node: Node<'tree>, owner: &Owner) {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            match child.kind() {
                "decorated_definition" => {
                    let mut inner = child.walk();
                    let definition = child
                        .children(&mut inner)
                        .find(|c| matches!(c.kind(), "function_definition" | "class_definition"));
                    if let Some(definition) = definition {
                        self.visit_python_definition(definition, owner);
                    }
                }
                "class_definition" | "function_definition" => {
                    self.visit_python_definition(child, owner);
                }
                "block" => self.visit_python_children(child, owner),
                _ => {}
            }
        }
    }

    fn visit_python_definition(&mut self, node: Node<'tree>, owner: &Owner) {
        let mut cursor = node.walk();
        let Some(name_node) = node
            .children(&mut cursor)
            .find(|c| c.kind() == "identifier")
        else {
            return;
        };
        let name = self.text(name_node);
        let qualified_name = owner.qualify(&name);
        if node.kind() == "class_definition" {
            self.push_class(node, name, qualified_name.clone());
        } else {
            self.push_function(node, name, qualified_name.clone(), String::new());
        }
        self.visit_python_children(node, &owner.inside(qualified_name));
    }

    // Brace languages --------------------------------------------------------

    fn visit_children(
        &mut self,
        node: Node<'tree>,
        owner: &Owner,
        ancestors: &mut Vec<Node<'tree>>,
    ) {
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        for child in children {
            self.visit_node(child, owner, ancestors);
        }
    }

    /// `ancestors` holds the path from the root to the parent of `node`.
    fn visit_node(&mut self, node: Node<'tree>, owner: &Owner, ancestors: &mut Vec<Node<'tree>>) {
        let kind = node.kind();
        let spec = self.spec;
        let name = if spec.classes.contains(&kind) {
            self.first_identifier(node)
        } else if spec.owner_contexts.contains(&kind) {
            self.owner_context_name(node)
        } else if spec.functions.contains(&kind) {
            if spec.anonymous_functions.contains(&kind) {
                self.assigned_name(ancestors)
            } else {
                self.declaration_name(node)
            }
        } else {
            None
        };

        let inner_owner = name.map(|name| {
            let qualified_name = owner.qualify(&name);
            if spec.classes.contains(&kind) {
                self.push_class(node, name, qualified_name.clone());
            } else if spec.functions.contains(&kind) {
                let signature = self.parameter_names(node).join(",");
                self.push_function(node, name, qualified_name.clone(), signature);
            }
            owner.inside(qualified_name)
        });

        ancestors.push(node);
        self.visit_children(node, inner_owner.as_ref().unwrap_or(owner), ancestors);
        ancestors.pop();
    }

    fn is_identifier(&self, node: Node<'tree>) -> bool {
        self.spec.identifiers.contains(&node.kind())
    }

    fn direct_identifier(&self, node: Node<'tree>) -> Option<String> {
        let mut cursor = node.walk();
        let found = node
            .children(&mut cursor)
            .find(|child| self.is_identifier(*child));
        found.map(|child| self.text(child))
    }

    /// First identifier among the children, else the first one in the subtree.
    fn first_identifier(&self, node: Node<'tree>) -> Option<String> {
        self.direct_identifier(node).or_else(|| {
            preorder(node)
                .into_iter()
                .skip(1)
                .find(|candidate| self.is_identifier(*candidate))
                .map(|candidate| self.text(candidate))
        })
    }

    fn owner_context_name(&self, node: Node<'tree>) -> Option<String> {
        node.child_by_field_name("type")
            .and_then(|type_node| self.declaration_name(type_node))
            .or_else(|| self.first_identifier(node))
    }

    fn declaration_name(&self, node: Node<'tree>) -> Option<String> {
        for field in ["name", "declarator"] {
            if let Some(name) = node
                .child_by_field_name(field)
                .and_then(|child| self.declaration_name(child))
            {
                return Some(name);
            }
        }
        if self.is_identifier(node) {
            return Some(self.text(node));
        }
        if let Some(name) = self.direct_identifier(node) {
            return Some(name);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        children
            .into_iter()
            .find_map(|child| self.declaration_name(child))
    }

    /// Name of the closest enclosing declaration or assignment that has one.
    fn assigned_name(&self, ancestors: &[Node<'tree>]) -> Option<String> {
        const ASSIGNMENT_PARENTS: &[&str] = &[
            "assignment_expression",
            "init_declarator",
            "lexical_declaration",
            "variable_declaration",
            "variable_declarator",
        ];
        ancestors
            .iter()
            .rev()
            .filter(|parent| ASSIGNMENT_PARENTS.contains(&parent.kind()))
            .find_map(|parent| self.direct_identifier(*parent))
    }

    fn parameter_names(&self, function: Node<'tree>) -> Vec<String> {
        const PARAMETER_IDENTIFIERS: &[&str] = &["identifier", "variable", "self"];
        let Some(container) = self.parameter_container(function) else {
            return Vec::new();
        };
        let mut names: Vec<String> = Vec::new();
        let mut cursor = container.walk();
        for parameter in container.named_children(&mut cursor) {
            let candidates = if PARAMETER_IDENTIFIERS.contains(&parameter.kind()) {
                vec![parameter]
            } else {
                preorder(parameter)
                    .into_iter()
                    .filter(|node| PARAMETER_IDENTIFIERS.contains(&node.kind()))
                    .collect()
            };
            for candidate in candidates {
                let name = self.text(candidate);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }

    /// First parameter list found in pre-order without entering a body.
    fn parameter_container(&self, function: Node<'tree>) -> Option<Node<'tree>> {
        const PARAMETER_CONTAINERS: &[&str] = &[
            "formal_parameters",
            "parameter_list",
            "parameters",
            "patterns",
        ];
        let mut stack = named_children_reversed(function);
        while let Some(node) = stack.pop() {
            if PARAMETER_CONTAINERS.contains(&node.kind()) {
                return Some(node);
            }
            if self.spec.bodies.contains(&node.kind()) {
                continue;
            }
            stack.extend(named_children_reversed(node));
        }
        None
    }
}

fn named_children_reversed(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    let mut children: Vec<_> = node.named_children(&mut cursor).collect();
    children.reverse();
    children
}

/// Every node of the subtree, parents before children, in source order.
pub fn preorder(node: Node<'_>) -> Vec<Node<'_>> {
    let mut nodes = Vec::new();
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        nodes.push(current);
        let mut cursor = current.walk();
        let mut children: Vec<_> = current.children(&mut cursor).collect();
        children.reverse();
        stack.extend(children);
    }
    nodes
}

fn is_boolean_operation(node: Node<'_>, spec: &Spec) -> bool {
    if !spec.boolean_expressions.contains(&node.kind()) {
        return false;
    }
    if spec.boolean_operators.is_empty() {
        return true;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if spec.boolean_operators.contains(&child.kind()) {
            return true;
        }
    }
    false
}

/// Decision points in the whole subtree, nested functions included.
fn cyclomatic_increment(function: Node<'_>, spec: &Spec) -> u32 {
    preorder(function)
        .into_iter()
        .filter(|node| spec.cyclomatic.contains(&node.kind()) || is_boolean_operation(*node, spec))
        .count() as u32
}

/// Breaks in linear flow, each weighted by how deeply it is nested.
fn cognitive_complexity(node: Node<'_>, spec: &Spec, nesting: u32) -> u32 {
    let kind = node.kind();
    if spec.jumps.contains(&kind) && !is_boolean_operation(node, spec) {
        return 1;
    }
    let is_break = spec.cognitive_breaks.contains(&kind) && !is_boolean_operation(node, spec);
    let child_nesting = if is_break { nesting + 1 } else { nesting };
    let mut cursor = node.walk();
    let children: u32 = node
        .children(&mut cursor)
        .map(|child| cognitive_complexity(child, spec, child_nesting))
        .sum();
    if is_boolean_operation(node, spec) {
        1 + children
    } else if is_break {
        1 + nesting + children
    } else {
        children
    }
}

/// Dotted module name: the package chain marked by `__init__.py` files, then
/// the file stem.
fn python_module_name(path: &Path) -> String {
    let directory = path.parent().unwrap_or_else(|| Path::new(""));
    let mut packages: Vec<String> = Vec::new();
    let mut current = directory;
    while !current.as_os_str().is_empty() && current.join("__init__.py").exists() {
        let Some(name) = current.file_name() else {
            break;
        };
        packages.push(name.to_string_lossy().into_owned());
        current = current.parent().unwrap_or_else(|| Path::new(""));
    }
    packages.reverse();
    let is_package_init = path.file_name().is_some_and(|name| name == "__init__.py");
    if is_package_init {
        if packages.is_empty() {
            return directory
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
        return packages.join(".");
    }
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    packages.push(stem);
    packages.join(".")
}

/// File name up to its first extension: `api.test.ts` is module `api`.
fn brace_language_module_name(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    // A leading dot belongs to the name of a hidden file, not to an extension.
    let hidden_prefix = name.len() - name.trim_start_matches('.').len();
    match name[hidden_prefix..].find('.') {
        Some(dot) => name[..hidden_prefix + dot].to_string(),
        None => name,
    }
}
