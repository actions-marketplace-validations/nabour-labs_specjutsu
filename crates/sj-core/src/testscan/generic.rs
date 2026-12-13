//! Test discovery for languages without a dedicated reader (Go, Ruby, Kotlin, Lua, …) in a
//! `junit` suite: tests are lines a pattern matches, linked by `spec:` comments or their names.

use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use super::{ids_in_name, TestFn};

/// The built-in test pattern: a `func`/`fun`/`def`/`fn`/`function` header, capturing the name.
pub const DEFAULT_TEST_PATTERN: &str =
    r"^\s*(?:func|fun|def|fn|function)\s+(?:\([^)]*\)\s*)?([A-Za-z_][A-Za-z0-9_]*)";

/// Find tests in one file with the built-in [`DEFAULT_TEST_PATTERN`].
pub fn scan_generic_default(file: &Path, content: &str) -> Vec<TestFn> {
    static DEFAULT: OnceLock<Regex> = OnceLock::new();
    scan_generic(
        file,
        content,
        DEFAULT.get_or_init(|| Regex::new(DEFAULT_TEST_PATTERN).unwrap()),
    )
}

/// Find tests in one file: each line `pattern` matches is a test named by its capture group.
///
/// A `spec:` comment written with any line-comment marker (`//`, `#`, `--`, `;`) links the next
/// test across blank, comment and annotation (`@…`, `[…]`) lines only. Name IDs come from
/// [`name_ids`]. A match carrying no ID is not a test.
pub fn scan_generic(file: &Path, content: &str, pattern: &Regex) -> Vec<TestFn> {
    static SPEC: OnceLock<Regex> = OnceLock::new();
    let spec_re = SPEC.get_or_init(|| {
        Regex::new(
            r"^\s*[/#;-]+\s*spec:\s*([A-Z][A-Z0-9]*-[0-9]+(?:\s*,\s*[A-Z][A-Z0-9]*-[0-9]+)*)",
        )
        .unwrap()
    });
    let mut out = Vec::new();
    let mut pending_ids: Vec<String> = Vec::new();
    for (i, line) in content.lines().enumerate() {
        if let Some(c) = spec_re.captures(line) {
            pending_ids.extend(c[1].split(',').map(|s| s.trim().to_string()));
            continue;
        }
        let t = line.trim();
        let comment = ["//", "#", "--", ";"].iter().any(|m| t.starts_with(m));
        if t.is_empty() || comment || t.starts_with('@') || t.starts_with('[') {
            continue;
        }
        if let Some(name) = pattern.captures(line).and_then(|c| c.get(1)) {
            let name = name.as_str();
            let comment_ids = std::mem::take(&mut pending_ids);
            let name_ids = name_ids(name);
            if !comment_ids.is_empty() || !name_ids.is_empty() {
                out.push(TestFn {
                    name: name.to_string(),
                    file: file.to_path_buf(),
                    line: i + 1,
                    end_line: i + 1,
                    comment_ids,
                    name_ids,
                    ..TestFn::default()
                });
            }
        }
        pending_ids.clear();
    }
    out
}

/// IDs in a test name: [`ids_in_name`] segments, the same with a CamelCase prefix dropped
/// (`TestPAY_005_x` → `PAY-005`), and literal `PAY-004` tokens.
fn name_ids(name: &str) -> Vec<String> {
    static LITERAL: OnceLock<Regex> = OnceLock::new();
    let literal = LITERAL.get_or_init(|| Regex::new(r"\b[A-Z][A-Z0-9]*-[0-9]+\b").unwrap());
    let mut ids = ids_in_name(name);
    let segs: Vec<&str> = name.split('_').collect();
    for w in segs.windows(2) {
        let upper = w[0].len()
            - w[0]
                .trim_end_matches(|c: char| c.is_ascii_uppercase())
                .len();
        if upper > 0
            && upper < w[0].len()
            && w[0].chars().all(|c| c.is_ascii_alphabetic())
            && !w[1].is_empty()
            && w[1].chars().all(|c| c.is_ascii_digit())
        {
            ids.push(format!("{}-{}", &w[0][w[0].len() - upper..], w[1]));
        }
    }
    ids.extend(literal.find_iter(name).map(|m| m.as_str().to_string()));
    ids.dedup();
    ids
}
