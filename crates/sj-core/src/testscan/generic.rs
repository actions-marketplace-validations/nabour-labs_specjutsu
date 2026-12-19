//! Test discovery for languages without a dedicated reader (Go, Ruby, Kotlin, Lua, …) in a
//! `junit` suite: tests are lines a pattern matches, linked by `spec:` comments or their names.

use std::ops::Range;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use super::{FnDef, TestFn};

/// The built-in test pattern: a `func`/`fun`/`def`/`fn`/`function` header, after any annotations
/// (`@…`, `[…]`) on its line, capturing the name.
pub const DEFAULT_TEST_PATTERN: &str = r"^\s*(?:(?:@[\w.:]+(?:\([^)]*\))?|\[[^\]]*\])\s*)*(?:func|fun|def|fn|function)\s+(?:\([^)]*\)\s*)?([A-Za-z_][A-Za-z0-9_]*)";

/// The compiled [`DEFAULT_TEST_PATTERN`].
pub fn default_pattern() -> &'static Regex {
    static DEFAULT: OnceLock<Regex> = OnceLock::new();
    DEFAULT.get_or_init(|| Regex::new(DEFAULT_TEST_PATTERN).unwrap())
}

/// Find tests in one file: each line `pattern` matches is a test named by its capture group,
/// also when the line starts with an annotation, but never a comment line.
///
/// A `spec:` comment written with any line-comment marker (`//`, `#`, `--`, `;`) links the next
/// test across blank, comment and annotation (`@…`, `[…]`, `#[…]`) lines only. Name IDs come from
/// [`name_ids`]. A match carrying no ID is not a test. A test's body runs to the line before the
/// next declaration (see [`declaration`]), or the end of the file, leaving out trailing blank,
/// comment and annotation lines.
pub fn scan_generic(file: &Path, content: &str, pattern: &Regex) -> Vec<TestFn> {
    static SPEC: OnceLock<Regex> = OnceLock::new();
    let spec_re = SPEC.get_or_init(|| {
        Regex::new(
            r"^\s*[/#;-]+\s*spec:\s*([A-Z][A-Z0-9]*-[0-9]+(?:\s*,\s*[A-Z][A-Z0-9]*-[0-9]+)*)",
        )
        .unwrap()
    });
    let lines: Vec<&str> = content.lines().collect();
    let decls = declarations(&lines, pattern);

    let mut out = Vec::new();
    let mut pending_ids: Vec<String> = Vec::new();
    let mut pending_lines: Vec<(String, usize)> = Vec::new();
    let mut next = decls.iter().peekable();
    for (i, line) in lines.iter().enumerate() {
        if let Some(c) = spec_re.captures(line) {
            let ids: Vec<String> = c[1].split(',').map(|s| s.trim().to_string()).collect();
            pending_lines.extend(super::at_line(&ids, i + 1));
            pending_ids.extend(ids);
            continue;
        }
        let decl = next.next_if(|d| d.line == i);
        if decl.is_none() && skippable(line) {
            continue;
        }
        let comment_ids = std::mem::take(&mut pending_ids);
        let mut id_lines = std::mem::take(&mut pending_lines);
        let Some(decl) = decl.filter(|d| d.test) else {
            continue;
        };
        let name = &line[decl.name.clone()];
        let name_ids = name_ids(name);
        if comment_ids.is_empty() && name_ids.is_empty() {
            continue;
        }
        id_lines.extend(super::at_line(&name_ids, i + 1));
        let end = body_end(&lines, i, next.peek().map(|d| d.line));
        out.push(TestFn {
            name: name.to_string(),
            file: file.to_path_buf(),
            line: i + 1,
            end_line: end + 1,
            comment_ids,
            name_ids,
            id_lines,
            generic_name: Some(decl.name.clone()),
            ..TestFn::default()
        });
    }
    out
}

/// Every declaration (see [`declaration`]), test or not, as a function whose body runs as a
/// generic test's does (see [`scan_generic`]), so audit can follow same-file helpers (AUDIT-041).
pub fn generic_functions(content: &str, pattern: &Regex) -> Vec<FnDef> {
    let lines: Vec<&str> = content.lines().collect();
    let decls = declarations(&lines, pattern);
    decls
        .iter()
        .enumerate()
        .map(|(k, d)| FnDef {
            name: lines[d.line][d.name.clone()].to_string(),
            line: d.line + 1,
            name_end: d.name.end,
            end_line: body_end(&lines, d.line, decls.get(k + 1).map(|d| d.line)) + 1,
            body_end: None,
        })
        .collect()
}

/// A line that declares a function, test or helper.
struct Decl {
    /// 0-based line.
    line: usize,
    /// Byte range of the name in the line.
    name: Range<usize>,
    /// The suite's pattern matched it, so it can be a test.
    test: bool,
}

/// Each non-comment line that is a [`declaration`].
fn declarations(lines: &[&str], pattern: &Regex) -> Vec<Decl> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !is_comment_line(l))
        .filter_map(|(line, l)| {
            let (name, test) = declaration(l, pattern)?;
            Some(Decl { line, name, test })
        })
        .collect()
}

/// The name's byte range in `line` if it declares a function, and whether the suite's `pattern`
/// matched it: a line `pattern` matches, that the default pattern matches (AUDIT-044), or that
/// the default pattern matches once leading modifiers such as `private` or `local` are dropped
/// (AUDIT-043, AUDIT-045).
fn declaration(line: &str, pattern: &Regex) -> Option<(Range<usize>, bool)> {
    static MODIFIERS: OnceLock<Regex> = OnceLock::new();
    if let Some(name) = pattern.captures(line).and_then(|c| c.get(1)) {
        return Some((name.range(), true));
    }
    let modifiers = MODIFIERS.get_or_init(|| {
        Regex::new(r"^\s*(?:(?:public|private|protected|internal|static|final|open|override|suspend|async|inline|export|local)\s+)+")
            .unwrap()
    });
    let skip = modifiers.find(line).map_or(0, |m| m.end());
    let name = default_pattern().captures(&line[skip..])?.get(1)?;
    Some((name.start() + skip..name.end() + skip, false))
}

/// The 0-based last line of the body declared on line `start`: the line before the next
/// declaration `next`, or the last line, leaving out trailing blank, comment and annotation lines.
fn body_end(lines: &[&str], start: usize, next: Option<usize>) -> usize {
    (start + 1..next.unwrap_or(lines.len()))
        .rev()
        .find(|&j| !skippable(lines[j]))
        .unwrap_or(start)
}

/// A line that keeps a link when the pattern does not match it.
fn skippable(line: &str) -> bool {
    is_comment_line(line) || is_annotation_line(line)
}

/// A line comment with any marker. `#[` opens an annotation, not a comment.
pub fn is_comment_line(line: &str) -> bool {
    let line = line.trim_start();
    !line.starts_with("#[") && ["//", "#", "--", ";"].iter().any(|m| line.starts_with(m))
}

/// A line holding nothing but annotations and an optional trailing comment, or nothing at all.
fn is_annotation_line(line: &str) -> bool {
    let mut rest = line.trim();
    while let Some(after) = after_annotation(rest) {
        rest = after.trim_start();
    }
    let block_comment = rest
        .strip_prefix("/*")
        .and_then(|c| c.split_once("*/"))
        .is_some_and(|(_, after)| after.is_empty());
    rest.is_empty() || is_comment_line(rest) || block_comment
}

/// What follows the annotation `text` starts with: `@name` with optional arguments in
/// parentheses, `[…]` or `#[…]`.
fn after_annotation(text: &str) -> Option<&str> {
    if let Some(named) = text.strip_prefix('@') {
        let rest =
            named.trim_start_matches(|c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | ':'));
        if rest.len() == named.len() {
            return None;
        }
        return match rest.trim_start() {
            args if args.starts_with('(') => after_brackets(args),
            _ => Some(rest),
        };
    }
    let list = text.strip_prefix('#').unwrap_or(text);
    list.starts_with('[').then(|| after_brackets(list))?
}

/// What follows the bracket `text` starts with and its closing one, leaving out brackets inside
/// quotes. `None` when it isn't closed.
fn after_brackets(text: &str) -> Option<&str> {
    let mut depth = 0;
    let mut quote = None;
    let mut chars = text.char_indices();
    while let Some((i, c)) = chars.next() {
        match (quote, c) {
            (Some(_), '\\') => {
                chars.next();
            }
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(' | '[') => depth += 1,
            (None, ')' | ']') => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[i + 1..]);
                }
            }
            _ => {}
        }
    }
    None
}

/// IDs in a test name: `AUTH-003` written as is, or a run of capital letters closing an
/// `_`-separated segment followed by a number segment, so `Test_AUTH_003_x` and
/// `TestAUTH_003_x` give `AUTH-003`.
fn name_ids(name: &str) -> Vec<String> {
    static LITERAL: OnceLock<Regex> = OnceLock::new();
    let literal = LITERAL.get_or_init(|| Regex::new(r"\b[A-Z][A-Z0-9]*-[0-9]+\b").unwrap());
    let mut ids: Vec<String> = Vec::new();
    for m in literal.find_iter(name) {
        if !ids.iter().any(|i| i == m.as_str()) {
            ids.push(m.as_str().to_string());
        }
    }
    let segs: Vec<&str> = name.split('_').collect();
    for w in segs.windows(2) {
        let start = w[0]
            .trim_end_matches(|c: char| c.is_ascii_uppercase())
            .len();
        if start < w[0].len() && !w[1].is_empty() && w[1].bytes().all(|b| b.is_ascii_digit()) {
            let id = format!("{}-{}", &w[0][start..], w[1]);
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_custom_pattern_matches_annotated_lines_but_not_comment_lines() {
        let pattern = Regex::new(r"\bcase\s+(\w+)").unwrap();
        let src = "// spec: PAY-001\n// case commented\n@Slow case refunds\nrefund(5)\n";
        let names: Vec<String> = scan_generic(Path::new("a.kt"), src, &pattern)
            .into_iter()
            .map(|t| t.name)
            .collect();
        assert_eq!(names, ["refunds"]);
    }

    #[test]
    fn an_annotation_line_holds_only_annotations_and_a_trailing_comment() {
        for line in [
            "",
            "  @Test",
            "@Tag (\"x\")",
            "@Test /* slow */",
            "@Test @Tag(name(1)) -- slow",
            "@file:Rule('\\')') [Fact, Trait(\"a]\", \"b\")]",
            "#[Group([1, 2])] # slow",
        ] {
            assert!(is_annotation_line(line), "{line}");
        }
        for line in [
            "@Test fun a() {}",
            "@Test /* slow */ fun a() {}",
            "#[Test] public function a() {}",
            "@tag :slow",
            "@Tag(\"x)",
            "[1, 2].each do",
            "@",
        ] {
            assert!(!is_annotation_line(line), "{line}");
        }
    }
}
