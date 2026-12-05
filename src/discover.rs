//! Finds the source files to analyze under the paths given by the user.

use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;

use crate::error::{Error, Result};
use crate::lang::Lang;

/// Directories that hold dependencies, caches or build output.
const EXCLUDED_DIRECTORIES: &[&str] = &[
    ".git",
    ".venv",
    "venv",
    "env",
    ".env",
    "__pycache__",
    "build",
    "dist",
    "node_modules",
    "site-packages",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    "target",
    "vendor",
];

/// Returns the supported source files under `paths`, sorted and without
/// duplicates. A path given explicitly must exist, and a file given
/// explicitly must be of a supported type.
pub fn source_files(
    paths: &[PathBuf],
    respect_gitignore: bool,
    exclude: &[String],
) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in paths {
        if !path.exists() {
            return Err(Error::PathNotFound(path.clone()));
        }
        if path.is_file() {
            if Lang::for_path(path).is_none() {
                return Err(Error::UnsupportedFile {
                    path: path.clone(),
                    supported: Lang::supported_extensions(),
                });
            }
            files.push(path.clone());
        } else {
            walk_directory(path, respect_gitignore, exclude, &mut files)?;
        }
    }
    files.sort();
    files.dedup();
    if files.is_empty() {
        let shown = paths.first().cloned().unwrap_or_default();
        return Err(Error::NoSourceFiles(shown));
    }
    Ok(files)
}

fn walk_directory(
    root: &Path,
    respect_gitignore: bool,
    exclude: &[String],
    files: &mut Vec<PathBuf>,
) -> Result<()> {
    let mut overrides = OverrideBuilder::new(root);
    for pattern in exclude {
        overrides
            .add(&format!("!{pattern}"))
            .map_err(|error| Error::ExcludePattern {
                pattern: pattern.clone(),
                message: error.to_string(),
            })?;
    }
    let overrides = overrides.build().map_err(|error| Error::Walk {
        path: root.to_path_buf(),
        message: error.to_string(),
    })?;

    let walker = WalkBuilder::new(root)
        .hidden(false)
        .ignore(false)
        .git_global(false)
        .git_ignore(respect_gitignore)
        .git_exclude(respect_gitignore)
        .parents(respect_gitignore)
        .require_git(false)
        .overrides(overrides)
        .filter_entry(|entry| {
            let is_directory = entry.file_type().is_some_and(|kind| kind.is_dir());
            let name = entry.file_name().to_string_lossy();
            !(is_directory && entry.depth() > 0 && EXCLUDED_DIRECTORIES.contains(&name.as_ref()))
        })
        .build();

    for entry in walker {
        let entry = entry.map_err(|error| Error::Walk {
            path: root.to_path_buf(),
            message: error.to_string(),
        })?;
        let is_file = entry.file_type().is_some_and(|kind| kind.is_file());
        if is_file && Lang::for_path(entry.path()).is_some() {
            files.push(entry.into_path());
        }
    }
    Ok(())
}
