//! Errors reported to the caller of the analysis.

use std::path::PathBuf;

/// Failure that stops an analysis before a report can be produced.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("path does not exist: {}", .0.display())]
    PathNotFound(PathBuf),

    #[error("unsupported file type: {} (supported extensions: {supported})", .path.display())]
    UnsupportedFile { path: PathBuf, supported: String },

    #[error("no supported source files found under {}", .0.display())]
    NoSourceFiles(PathBuf),

    #[error("failed to read {}: {source}", .path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("failed to walk {}: {message}", .path.display())]
    Walk { path: PathBuf, message: String },

    #[error("invalid exclude pattern `{pattern}`: {message}")]
    ExcludePattern { pattern: String, message: String },

    #[error("invalid rule in {origin}: {message}")]
    Rule { origin: String, message: String },
}

pub type Result<T> = std::result::Result<T, Error>;
