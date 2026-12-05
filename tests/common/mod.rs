//! Helpers shared by the integration tests.

use std::path::PathBuf;

/// Creates a fresh directory holding `files` and returns its path. `name`
/// must be unique per test so tests can run in parallel.
pub fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("stale test directory is removable");
    }
    for (relative, contents) in files {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("file has a parent"))
            .expect("directory is creatable");
        std::fs::write(&path, contents).expect("file is writable");
    }
    root
}
