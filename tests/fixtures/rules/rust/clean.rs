// A normal comment.
// --- short rule

use std::fs;
use std::io;

pub fn load(path: &str) -> io::Result<String> {
    if let Err(error) = fs::remove_file(path) {
        eprintln!("cannot remove {path}: {error}");
    }
    let _guard = fs::metadata(path)?;
    fs::read_to_string(path)
}

pub fn check(ready: bool, level: Option<bool>) -> u8 {
    if ready {
        return 1;
    }
    match level {
        Some(true) => 2,
        Some(false) => 3,
        None => 4,
    }
}

pub fn is_admin(role: &str, fallback: bool) -> bool {
    if role == "admin" { true } else { fallback }
}
