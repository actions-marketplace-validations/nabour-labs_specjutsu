//! `sj ids rebase --base <ref>`: renumber the IDs an open change took that the base branch also
//! took, by the gate's clash rules (IDS-029..034).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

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
        });
    }
    for r in &out {
        rewrite_heading(r)?;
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
