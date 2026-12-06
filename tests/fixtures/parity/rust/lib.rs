//! Parity fixture for Rust.
//! Doc comments are comments.

use std::collections::HashMap;

/// A shape.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Square(f64),
    Empty,
}

pub struct Registry {
    shapes: HashMap<String, Shape>,
    limit: usize,
}

pub trait Describe {
    fn describe(&self) -> String;

    fn shout(&self) -> String {
        self.describe().to_uppercase()
    }
}

impl Describe for Shape {
    fn describe(&self) -> String {
        match self {
            Shape::Circle { radius } if *radius > 10.0 => "big circle".to_string(),
            Shape::Circle { .. } => "circle".to_string(),
            Shape::Square(side) => format!("square {side}"),
            Shape::Empty => String::new(),
        }
    }
}

impl Registry {
    pub fn new(limit: usize) -> Self {
        Self {
            shapes: HashMap::new(),
            limit,
        }
    }

    /* block comment
       across lines */
    pub fn insert(&mut self, name: &str, shape: Shape) -> Result<(), String> {
        if self.shapes.len() >= self.limit {
            return Err("full".to_string());
        }
        if name.is_empty() || name.len() > 32 {
            return Err(format!("bad name: {name}"));
        }
        self.shapes.insert(name.to_string(), shape);
        Ok(())
    }

    pub fn classify(&self, value: f64, kinds: &[&str]) -> &'static str {
        if value < 0.0 {
            return "negative";
        } else if value == 0.0 {
            return "zero";
        }
        let mut result = "other";
        for kind in kinds {
            if *kind == "small" && value < 10.0 {
                result = "small";
                break;
            }
            if *kind == "large" || value > 1000.0 {
                result = "large";
                continue;
            }
        }
        let mut current = value;
        while current > 100.0 && result != "huge" {
            current /= 10.0;
        }
        loop {
            current += 1.0;
            if current > 3.0 {
                break;
            }
        }
        if let Some(shape) = self.shapes.get(result) {
            match shape {
                Shape::Empty => "empty",
                _ => result,
            }
        } else {
            result
        }
    }

    pub fn total(&self) -> f64 {
        fn area(shape: &Shape) -> f64 {
            match shape {
                Shape::Circle { radius } => 3.14 * radius * radius,
                Shape::Square(side) => side * side,
                Shape::Empty => 0.0,
            }
        }
        let scale = |value: f64| if value > 1.0 { value } else { 1.0 };
        self.shapes.values().map(area).map(scale).sum()
    }
}

pub fn names(registry: &Registry) -> Vec<String> {
    let mut out = Vec::new();
    for name in registry.shapes.keys() {
        if name.starts_with('_') {
            continue;
        }
        out.push(name.clone());
    }
    out
}

pub fn labels(source: &Registry) -> Vec<String> {
    let mut acc = Vec::new();
    for label in source.shapes.keys() {
        if label.starts_with('_') {
            continue;
        }
        acc.push(label.clone());
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts() {
        let mut registry = Registry::new(1);
        assert!(registry.insert("a", Shape::Empty).is_ok());
        assert!(registry.insert("b", Shape::Empty).is_err());
    }
}
