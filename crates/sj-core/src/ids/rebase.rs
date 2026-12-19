//! `sj ids rebase --base <ref>`: renumber the IDs an open change took that the base branch also
//! took, by the gate's clash rules (IDS-029..034).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result};
use regex::Regex;

use crate::gate::base_spec_root;
use crate::git::Git;
use crate::spec;

/// One ID `sj ids rebase` renumbered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renumbered {
    pub from: String,
    pub to: String,
    pub name: String,
    pub file: PathBuf,
    pub line: usize,
    /// The files the rewrite changed: the delta spec, then the change's `tasks.md` if any of
    /// its task lines named the ID (IDS-030).
    pub changed: Vec<PathBuf>,
}

/// Renumber, in the open changes' delta specs under `root`/`spec_root_rel`, each scenario whose
/// ID clashes with `base` (taken on the base tip, or duplicated at head) and whose text the base
/// tip doesn't have under that ID. Each takes the next free number.
pub fn rebase(root: &Path, spec_root_rel: &Path, base: &str) -> Result<Vec<Renumbered>> {
    let git = Git::new(root);
    let base_sha = git.resolve(base)?;
    let head_sha = git.resolve("HEAD")?;
    let mb = git.merge_base(&base_sha, &head_sha)?;
    let spec_root = spec_root_rel.to_string_lossy().replace('\\', "/");

    // The IDs on the merge-base, as the gate reads them.
    let mb_paths = git.ls_tree(&mb)?;
    let mb_root = base_spec_root(&git, &mb, &spec_root, &mb_paths);
    let mut mb_ids = BTreeSet::new();
    for path in &mb_paths {
        if spec::is_spec_path(path, &mb_root) {
            let content = git.show(&mb, path)?;
            mb_ids.extend(spec::fingerprints(&content).into_iter().map(|f| f.id));
        }
    }

    let head_spec_root = root.join(spec_root_rel);
    let changes_dir = head_spec_root.join("changes");
    let mut head_ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The open changes' identified scenarios under `## ADDED Requirements`, the only ones
    // renumbered (IDS-039): (ID, file, line, name, text).
    let mut in_changes = Vec::new();
    for file in spec::discover_spec_files(&head_spec_root)? {
        let content = std::fs::read_to_string(&file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        let added = added_lines(&content);
        for (s, text) in spec::scenario_texts(&file, &content) {
            let Some(id) = s.id else { continue };
            if file.starts_with(&changes_dir) && added(s.line) {
                in_changes.push((id.clone(), file.clone(), s.line, s.name, text.clone()));
            }
            if !mb_ids.contains(&id) {
                head_ids.entry(id).or_default().insert(text);
            }
        }
    }

    let mut clashes = super::clash::find(&git, &base_sha, &spec_root, &head_spec_root, &head_ids)?;
    let taken: BTreeSet<&String> = clashes.taken.iter().collect();
    // Of a duplicate, only the copy the gate names second is renumbered (IDS-038).
    let seconds: BTreeSet<(&String, &Path, usize)> = clashes
        .duplicates
        .iter()
        .map(|d| (&d.id, d.second.0.as_path(), d.second.1))
        .collect();

    in_changes.sort_by(|a, b| (&a.0, &a.1, a.2).cmp(&(&b.0, &b.1, b.2)));
    let mut out = Vec::new();
    for (id, file, line, name, text) in in_changes {
        let clashes_here = taken.contains(&id) || seconds.contains(&(&id, file.as_path(), line));
        if !clashes_here || clashes.tip_has(&id, &text) {
            continue;
        }
        let Some(to) = super::clash::take_next(&id, &mut clashes.highest) else {
            continue;
        };
        out.push(Renumbered {
            from: id,
            to,
            name,
            file,
            line,
            changed: Vec::new(),
        });
    }
    for r in &mut out {
        rewrite_heading(r)?;
        r.changed.push(r.file.clone());
        let change = r
            .file
            .strip_prefix(&changes_dir)
            .ok()
            .and_then(|p| p.components().next());
        if let Some(change) = change {
            let tasks = changes_dir.join(change).join("tasks.md");
            if rewrite_tasks(&tasks, &r.from, &r.to)? {
                r.changed.push(tasks);
            }
        }
    }
    Ok(out)
}

/// Whether a 1-based line of `content` lies under `## ADDED Requirements`.
fn added_lines(content: &str) -> impl Fn(usize) -> bool {
    use crate::authoring::blocks;
    let lines: Vec<&str> = content.lines().collect();
    let mask = blocks::fence_mask(&lines);
    let ranges: Vec<_> = blocks::sections(&lines, &mask)
        .into_iter()
        .filter(|s| s.title.eq_ignore_ascii_case("ADDED Requirements"))
        .map(|s| s.body)
        .collect();
    move |line| line > 0 && ranges.iter().any(|r| r.contains(&(line - 1)))
}

/// Replace `r.from` with `r.to` on the heading line `r.line` of `r.file`, changing no other byte.
fn rewrite_heading(r: &Renumbered) -> Result<()> {
    let content = std::fs::read_to_string(&r.file)
        .with_context(|| format!("cannot read {}", r.file.display()))?;
    let mut out = String::with_capacity(content.len());
    for (i, line) in content.split_inclusive('\n').enumerate() {
        if i + 1 == r.line {
            out.push_str(&line.replacen(&r.from, &r.to, 1));
        } else {
            out.push_str(line);
        }
    }
    std::fs::write(&r.file, out).with_context(|| format!("cannot write {}", r.file.display()))
}

/// Replace `from` with `to` inside the parentheses of `tasks`' task lines, outside fenced code.
/// A range holding `from` becomes `to` followed by what is left of the range. No other byte
/// changes. Returns whether the file changed; a missing file is left alone.
fn rewrite_tasks(tasks: &Path, from: &str, to: &str) -> Result<bool> {
    static TASK: OnceLock<Regex> = OnceLock::new();
    static PARENS: OnceLock<Regex> = OnceLock::new();
    let task_re = TASK.get_or_init(|| Regex::new(r"^\s*[-*] \[( |x|X)\]\s").unwrap());
    let parens_re = PARENS.get_or_init(|| Regex::new(r"\(([^()]*)\)").unwrap());
    if !tasks.is_file() {
        return Ok(false);
    }
    let content = std::fs::read_to_string(tasks)
        .with_context(|| format!("cannot read {}", tasks.display()))?;
    let raw: Vec<&str> = content.split_inclusive('\n').collect();
    let lines: Vec<&str> = raw
        .iter()
        .map(|l| l.trim_end_matches(['\n', '\r']))
        .collect();
    let mask = crate::authoring::blocks::fence_mask(&lines);
    let mut out = String::with_capacity(content.len());
    for (i, line) in raw.iter().enumerate() {
        if mask[i] || !task_re.is_match(lines[i]) {
            out.push_str(line);
            continue;
        }
        let rewritten = parens_re.replace_all(line, |c: &regex::Captures| {
            let list: Vec<String> = c[1]
                .split(',')
                .map(|piece| {
                    let item = piece.trim();
                    match rewrite_item(item, from, to) {
                        Some(new) => piece.replacen(item, &new, 1),
                        None => piece.to_string(),
                    }
                })
                .collect();
            format!("({})", list.join(","))
        });
        out.push_str(&rewritten);
    }
    if out == content {
        return Ok(false);
    }
    std::fs::write(tasks, out).with_context(|| format!("cannot write {}", tasks.display()))?;
    Ok(true)
}

/// `item` with `from` replaced by `to`, if `item` is `from` or a range holding it: the range
/// becomes `to` followed by the parts of it left over.
fn rewrite_item(item: &str, from: &str, to: &str) -> Option<String> {
    static RANGE: OnceLock<Regex> = OnceLock::new();
    let re = RANGE.get_or_init(|| {
        Regex::new(r"^([A-Z][A-Z0-9]*)-([0-9]+)\.\.((?:[A-Z][A-Z0-9]*-)?)([0-9]+)$").unwrap()
    });
    if item == from {
        return Some(to.to_string());
    }
    let c = re.captures(item)?;
    let (prefix, start, end_prefix) = (&c[1], &c[2], &c[3]);
    if !end_prefix.is_empty() && end_prefix != format!("{prefix}-") {
        return None;
    }
    let (from_prefix, from_num) = from.rsplit_once('-')?;
    let n: u64 = from_num.parse().ok()?;
    let a: u64 = start.parse().ok()?;
    let b: u64 = c[4].parse().ok()?;
    if from_prefix != prefix || n < a || n > b {
        return None;
    }
    let width = start.len();
    let part = |x: u64, y: u64| {
        if x == y {
            format!("{prefix}-{x:0width$}")
        } else {
            format!("{prefix}-{x:0width$}..{end_prefix}{y:0width$}")
        }
    };
    let mut parts = vec![to.to_string()];
    if n > a {
        parts.push(part(a, n - 1));
    }
    if n < b {
        parts.push(part(n + 1, b));
    }
    Some(parts.join(", "))
}
