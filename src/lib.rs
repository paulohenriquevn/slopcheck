//! slopcheck measures AI slop in source code without running it.
//!
//! It reports the two composite scores defined by SlopCodeBench, verbosity
//! and erosion, and the findings behind them: duplicated blocks, matches of
//! the slop rule catalog and functions that concentrate complexity.

mod analysis;
mod clones;
mod discover;
mod error;
mod lang;
pub mod output;
pub mod report;
mod rules;
mod sloc;
mod symbols;

pub use analysis::{Options, analyze};
pub use error::{Error, Result};
pub use lang::Lang;
pub use report::Report;
pub use rules::{RuleDescription, RuleSet, Severity};
