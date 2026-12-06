// ================================================================ expect: section-banner-comment
// Loading
// ---------------------------------------------------------------- expect: section-banner-comment

use std::fs;

pub fn load(path: &str) -> String {
    if let Err(error) = fs::remove_file(path) {} // expect: empty-error-branch
    let _ = fs::remove_file(path); // expect: discarded-result
    String::new()
}

pub fn check(ready: bool, done: bool) -> u8 {
    if ready == true { // expect: bool-literal-comparison
        return 1;
    }
    if done != false { // expect: bool-literal-comparison
        return 2;
    }
    // expect-next: match-on-bool
    match ready {
        true => 3,
        false => 4,
    }
}

pub fn is_admin(role: &str) -> bool {
    if role == "admin" { true } else { false } // expect: if-else-returns-bool
}

pub fn is_guest(role: &str) -> bool {
    // expect-next: if-else-returns-bool
    if role == "guest" {
        return false;
    } else {
        return true;
    }
}
