//! `sj spec approve`: record a hash of every scenario in a change's deltas (SPEC-110..112).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::NaiveDate;

use super::{blocks, read, spec_files, Change};
use crate::config::Mode;
use crate::gate::{self, Change as Diff};
use crate::spec::{self, Fingerprint};

/// The approval file's name inside the change folder.
pub const FILE: &str = "approval";

/// The approval file's first line.
pub const HEADER: &str = "# specjutsu approval: written by sj spec approve, do not edit";

/// Every identified scenario in one spec file with the 16-hex-digit FNV-1a 64 hash of its gate
/// fingerprint text, so whitespace and line endings don't change it (SPEC-112).
pub fn scenario_hashes(spec_text: &str) -> Vec<(String, String)> {
    spec::fingerprints(spec_text)
        .into_iter()
        .map(|f| (f.id, format!("{:016x}", fnv1a64(f.text.as_bytes()))))
        .collect()
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// What a change's approval covers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Approval {
    /// Scenario ID to hash, in ID order.
    pub scenarios: BTreeMap<String, String>,
    /// `<capability>: <requirement>` for each REMOVED requirement, sorted.
    pub removed: Vec<String>,
}

/// The approval of change `c` as its deltas stand now.
pub fn compute(c: &Change) -> Result<Approval> {
    let delta_dir = c.dir.join("specs");
    let mut a = Approval::default();
    for file in spec_files(&delta_dir)? {
        let text = read(&file)?;
        a.scenarios.extend(scenario_hashes(&text));
        let cap = file
            .parent()
            .and_then(|p| p.strip_prefix(&delta_dir).ok())
            .context("delta spec outside the change's specs folder")?
            .to_string_lossy()
            .replace('\\', "/");
        for r in blocks::parse_delta(&text).removed {
            a.removed.push(format!("{cap}: {}", r.name));
        }
    }
    a.removed.sort();
    Ok(a)
}

/// The approval file's text: header, date, one line per scenario, one per removed requirement.
pub fn render(a: &Approval, date: NaiveDate) -> String {
    let mut s = format!("{HEADER}\napproved {}\n", date.format("%Y-%m-%d"));
    for (id, hash) in &a.scenarios {
        s.push_str(&format!("{id} {hash}\n"));
    }
    for r in &a.removed {
        s.push_str(&format!("removed {r}\n"));
    }
    s
}

/// Why change `c` can't be approved yet: an open question (SPEC-113) or a validate error
/// (SPEC-115).
pub fn refusal(spec_root: &Path, c: &Change) -> Result<Option<String>> {
    let open = super::check::check(spec_root, &c.name)?.clarify.len();
    if open > 0 {
        return Ok(Some(match open {
            1 => "1 open question (resolve it with sj-clarify)".to_string(),
            n => format!("{n} open questions (resolve them with sj-clarify)"),
        }));
    }
    let errors = super::validate::validate(spec_root, Some(&c.name))?.errors;
    Ok(errors
        .first()
        .map(|e| format!("{} (see sj spec validate {})", e.message, c.name)))
}

/// An approval file line that isn't the header, the `approved <YYYY-MM-DD>` line, an
/// `<ID> <16 hex digits>` line or a `removed <capability>: <name>` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    /// 1-based line number in the approval file.
    pub line: usize,
}

/// Parse an approval file's text, the inverse of [`render`].
pub fn parse(text: &str) -> std::result::Result<Approval, Unreadable> {
    let mut a = Approval::default();
    for (i, line) in text.lines().enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line == HEADER {
            continue;
        }
        if let Some(d) = line.strip_prefix("approved ") {
            if NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok() && d.len() == 10 {
                continue;
            }
        } else if let Some(r) = line.strip_prefix("removed ") {
            if matches!(r.split_once(": "), Some((cap, name)) if !cap.is_empty() && !name.is_empty())
            {
                a.removed.push(r.to_string());
                continue;
            }
        } else if let Some((id, hash)) = line.split_once(' ') {
            if !id.is_empty() && hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                a.scenarios.insert(id.to_string(), hash.to_string());
                continue;
            }
        }
        return Err(Unreadable { line: i + 1 });
    }
    a.removed.sort();
    Ok(a)
}

/// Each scenario of approval `old` or `new` classified by [`gate::classify`].
fn classify(old: &Approval, new: &Approval) -> BTreeMap<String, Diff> {
    fn fps(a: &Approval) -> Vec<Fingerprint> {
        a.scenarios
            .iter()
            .map(|(id, hash)| Fingerprint {
                id: id.clone(),
                text: hash.clone(),
                keep: false,
            })
            .collect()
    }
    gate::classify(&fps(old), &fps(new))
}

/// What changed from approval `old` to `new` via [`gate::classify`]: the `modified <ID>`, then
/// `added <ID>`, then `removed <ID>` lines, each kind in ID order (LOOP-206), then `removed <r>`
/// for each newly removed requirement, then `restored <r>` for each approved removal withdrawn
/// (LOOP-213).
pub fn differences(old: &Approval, new: &Approval) -> Vec<String> {
    lines(old, new, &classify(old, new))
}

/// The [`differences`] lines from `old` and `new` and their scenarios' `classified` changes.
fn lines(old: &Approval, new: &Approval, classified: &BTreeMap<String, Diff>) -> Vec<String> {
    let mut out: Vec<String> = [
        (Diff::Modified, "modified"),
        (Diff::Added, "added"),
        (Diff::Removed, "removed"),
    ]
    .iter()
    .flat_map(|(kind, word)| {
        classified
            .iter()
            .filter(move |(_, d)| *d == kind)
            .map(move |(id, _)| format!("{word} {id}"))
    })
    .collect();
    out.extend(
        new.removed
            .iter()
            .filter(|r| !old.removed.contains(r))
            .map(|r| format!("removed {r}")),
    );
    out.extend(
        old.removed
            .iter()
            .filter(|r| !new.removed.contains(r))
            .map(|r| format!("restored {r}")),
    );
    out
}

/// What one `sj spec approve` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approved {
    /// What the approval now covers.
    pub approval: Approval,
    /// The [`differences`] from the previous approval; empty on a first approval.
    pub differences: Vec<String>,
}

/// Compute and write `changes/<change>/approval`, returning what it covers and what changed
/// since the previous approval (SPEC-114). An old approval that cannot be parsed is
/// overwritten and reports no differences.
pub fn approve(c: &Change, date: NaiveDate) -> Result<Approved> {
    let a = compute(c)?;
    let path = c.dir.join(FILE);
    let differences = match std::fs::read_to_string(&path) {
        // An unreadable old approval is overwritten with no difference lines.
        Ok(text) => parse(&text)
            .map(|old| differences(&old, &a))
            .unwrap_or_default(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
    };
    std::fs::write(&path, render(&a, date))
        .with_context(|| format!("cannot write {}", path.display()))?;
    Ok(Approved {
        approval: a,
        differences,
    })
}

/// Today, or `SJ_TODAY` (`YYYY-MM-DD`) when set, so tests are deterministic.
pub fn today() -> NaiveDate {
    std::env::var("SJ_TODAY")
        .ok()
        .and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok())
        .unwrap_or_else(|| chrono::Utc::now().date_naive())
}

/// How a change's deltas stand against its approval file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// A small or bug change: it needs no approval (LOOP-209).
    Skipped,
    /// The approval matches the deltas.
    Approved,
    /// The change has no approval file.
    Unapproved,
    /// The deltas differ from the approval: the [`differences`] lines and the scenario IDs
    /// added, modified or removed, in ID order.
    Changed {
        differences: Vec<String>,
        ids: Vec<String>,
    },
    /// The approval file has an [`Unreadable`] line.
    Unreadable { line: usize },
}

impl State {
    /// What differs from the approval, joined with `, `: the [`differences`] lines for
    /// [`State::Changed`], `approval line <n> unreadable` for [`State::Unreadable`], and `None`
    /// for any other state.
    pub fn differences(&self) -> Option<String> {
        match self {
            State::Changed { differences, .. } => Some(differences.join(", ")),
            State::Unreadable { line } => Some(format!("approval line {line} unreadable")),
            _ => None,
        }
    }
}

/// Whether the change in folder `dir` is a small or bug change, which needs no approval
/// (LOOP-209).
pub fn skipped(dir: &Path) -> Result<bool> {
    let proposal = dir.join("proposal.md");
    if !proposal.is_file() {
        return Ok(false);
    }
    let text = read(&proposal)?;
    Ok(super::is_small(&text) || super::is_bug_proposal(&text))
}

/// The approval state of change `c`, read from its approval file and its deltas now. A small
/// or bug change is [`State::Skipped`]; an approval file with an unreadable line is
/// [`State::Unreadable`].
pub fn state(c: &Change) -> Result<State> {
    if skipped(&c.dir)? {
        return Ok(State::Skipped);
    }
    let path = c.dir.join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(State::Unapproved),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
    };
    let old = match parse(&text) {
        Ok(old) => old,
        Err(Unreadable { line }) => return Ok(State::Unreadable { line }),
    };
    let new = compute(c)?;
    let classified = classify(&old, &new);
    let differences = lines(&old, &new, &classified);
    if differences.is_empty() {
        return Ok(State::Approved);
    }
    let ids = classified
        .into_iter()
        .filter(|(_, d)| *d != Diff::Unchanged)
        .map(|(id, _)| id)
        .collect();
    Ok(State::Changed { differences, ids })
}

/// One `spec-changed` or `unapproved` line about a change, as `sj verify` and `sj gate` print
/// it (LOOP-205..LOOP-208, GATE-190, GATE-192).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// `spec-changed` or `unapproved`.
    pub kind: &'static str,
    pub message: String,
    /// The scenario IDs that differ from the approval, in ID order.
    pub ids: Vec<String>,
    /// The fix line, for `spec-changed`.
    pub hint: Option<String>,
    /// Whether `mode` makes it a failure rather than a warning.
    pub fails: bool,
}

/// Change `c`'s approval [`state`] as a [`Finding`] under `mode`, or `None` when it is
/// approved or needs no approval. An unapproved change is a finding only in `strict`
/// (LOOP-207, GATE-192).
pub fn finding(c: &Change, mode: Mode) -> Result<Option<Finding>> {
    let spec_changed = |message: String, ids: Vec<String>| Finding {
        kind: "spec-changed",
        message,
        ids,
        hint: Some(format!(
            "ask the user to approve the new text, then run sj spec approve {}",
            c.name
        )),
        fails: mode != Mode::Advisory,
    };
    Ok(Some(match state(c)? {
        State::Skipped | State::Approved => return Ok(None),
        State::Unapproved if mode != Mode::Strict => return Ok(None),
        State::Unapproved => Finding {
            kind: "unapproved",
            message: format!(
                "unapproved {0} (run sj spec approve {0} once the user agrees)",
                c.name
            ),
            ids: Vec::new(),
            hint: None,
            fails: true,
        },
        State::Unreadable { line } => spec_changed(
            format!("spec-changed {}: approval line {line} unreadable", c.name),
            Vec::new(),
        ),
        State::Changed { differences, ids } => spec_changed(
            format!("spec-changed {}: {}", c.name, differences.join(", ")),
            ids,
        ),
    }))
}
