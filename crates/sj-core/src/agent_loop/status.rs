//! `sj status`: where each open change stands.

use std::path::{Component, Path};

use anyhow::Result;
use serde::Serialize;

use super::{targets, Evidence, Ledger};
use crate::authoring::{self, Change};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Scenarios {
    pub proven: Vec<String>,
    pub green_unproven: Vec<String>,
    pub red: Vec<String>,
    pub untested: Vec<String>,
}

impl Scenarios {
    pub fn total(&self) -> usize {
        self.proven.len() + self.green_unproven.len() + self.red.len() + self.untested.len()
    }

    /// (state, IDs) in display order.
    pub fn by_state(&self) -> [(Evidence, &Vec<String>); 4] {
        [
            (Evidence::Proven, &self.proven),
            (Evidence::GreenUnproven, &self.green_unproven),
            (Evidence::Red, &self.red),
            (Evidence::Untested, &self.untested),
        ]
    }
}

/// One change's status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    pub name: String,
    pub tasks_done: usize,
    pub tasks_total: usize,
    pub scenarios: Scenarios,
    /// The first unchecked task's text.
    pub next: Option<String>,
}

pub fn status_of(change: &Change, ledger: &Ledger) -> Result<Status> {
    let tasks = authoring::tasks(&change.dir.join("tasks.md"))?;
    let mut scenarios = Scenarios::default();
    for id in targets(change)? {
        let bucket = match ledger.evidence(&id) {
            Evidence::Proven => &mut scenarios.proven,
            Evidence::GreenUnproven => &mut scenarios.green_unproven,
            Evidence::Red => &mut scenarios.red,
            Evidence::Untested => &mut scenarios.untested,
        };
        bucket.push(id);
    }
    Ok(Status {
        name: change.name.clone(),
        tasks_done: tasks.iter().filter(|t| t.done).count(),
        tasks_total: tasks.len(),
        scenarios,
        next: tasks.iter().find(|t| !t.done).map(|t| t.text.clone()),
    })
}

/// Status of the named change, or of every open change in name order.
pub fn status(root: &Path, spec_root: &Path, change: Option<&str>) -> Result<Vec<Status>> {
    status_of_changes(root, &changes(spec_root, change)?)
}

/// The named change, or every open change in name order: what `status` reports on.
pub fn changes(spec_root: &Path, change: Option<&str>) -> Result<Vec<Change>> {
    Ok(match change {
        Some(name) => vec![authoring::find_change(spec_root, name)?],
        None => authoring::open_changes(spec_root)?,
    })
}

/// Status of each of `changes`, in order.
pub fn status_of_changes(root: &Path, changes: &[Change]) -> Result<Vec<Status>> {
    let ledger = Ledger::load(root)?;
    changes.iter().map(|c| status_of(c, &ledger)).collect()
}

/// One git worktree's open changes, read from its own spec root and ledger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorktreeStatus {
    /// The worktree's folder relative to the one the command runs in (`.` for that one).
    pub path: String,
    /// The checked-out branch; `None` when detached.
    pub branch: Option<String>,
    /// Whether this is the worktree the command runs in.
    pub current: bool,
    /// Whether git still lists the worktree but its folder is gone (LOOP-181).
    pub missing: bool,
    pub changes: Vec<Status>,
}

/// Every worktree of `root`'s repository, the main one first, each with the status of its
/// open changes (LOOP-180). Each worktree is read at the project's folder in it (`root`'s
/// prefix in the repository), with its own config and ledger; `spec_root`, when given,
/// overrides each one's configured spec root.
pub fn worktrees(root: &Path, spec_root: Option<&Path>) -> Result<Vec<WorktreeStatus>> {
    let here = root.canonicalize()?;
    let git = crate::git::Git::new(&here);
    let prefix = git.prefix()?;
    git.worktrees()?
        .into_iter()
        .map(|w| {
            let project = w.path.join(&prefix);
            let project = project.canonicalize().unwrap_or(project);
            if !w.path.exists() {
                return Ok(WorktreeStatus {
                    path: relative(&project, &here),
                    branch: w.branch,
                    current: false,
                    missing: true,
                    changes: Vec::new(),
                });
            }
            let spec_root = match spec_root {
                Some(s) => project.join(s),
                None => project.join(crate::config::load(&project)?.spec_root),
            };
            Ok(WorktreeStatus {
                path: relative(&project, &here),
                branch: w.branch,
                current: project == here,
                missing: false,
                changes: status(&project, &spec_root, None)?,
            })
        })
        .collect()
}

/// `path` relative to `base`, `/`-separated, climbing with `..` where needed; both absolute.
fn relative(path: &Path, base: &Path) -> String {
    let p: Vec<Component> = path.components().collect();
    let b: Vec<Component> = base.components().collect();
    let common = p.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<String> = vec!["..".to_string(); b.len() - common];
    parts.extend(
        p[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// The text for one worktree: a `<path> (<branch>)` header, then its changes indented.
pub fn render_worktree(w: &WorktreeStatus) -> Vec<String> {
    let mut head = match &w.branch {
        Some(b) => format!("{} ({b})", w.path),
        None => format!("{} (detached)", w.path),
    };
    if w.current {
        head.push_str("  current");
    }
    let mut out = vec![head];
    if w.missing {
        out.push("  missing (git worktree prune removes it)".to_string());
    } else if w.changes.is_empty() {
        out.push("  no open changes".to_string());
    }
    for s in &w.changes {
        out.extend(render(s).into_iter().map(|l| format!("  {l}")));
    }
    out
}

/// IDs of the scenarios marked `[assumed]` in the capability specs and open changes, sorted
/// (LOOP-057). Project-wide, whichever change is asked about.
pub fn assumed(spec_root: &Path) -> Result<Vec<String>> {
    let scenarios = crate::spec::load_scenarios(spec_root)?;
    Ok(crate::spec::assumed_ids(&scenarios).into_iter().collect())
}

/// `assumed: <N> (<ID>, …)`, or `None` when nothing is assumed (LOOP-057).
pub fn render_assumed(ids: &[String]) -> Option<String> {
    (!ids.is_empty()).then(|| format!("assumed: {} ({})", ids.len(), ids.join(", ")))
}

/// Most IDs listed on one line before `… +<n>`.
pub const MAX_IDS: usize = 8;

/// The compact text for one change: at most five lines.
pub fn render(s: &Status) -> Vec<String> {
    let counts: Vec<String> = s
        .scenarios
        .by_state()
        .iter()
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(e, ids)| format!("{} {}", ids.len(), e.as_str()))
        .collect();
    let total = s.scenarios.total();
    let noun = if total == 1 { "scenario" } else { "scenarios" };
    let mut head = format!(
        "{}  {}/{} tasks  {total} {noun}",
        s.name, s.tasks_done, s.tasks_total
    );
    if !counts.is_empty() {
        head.push_str(&format!(": {}", counts.join(", ")));
    }
    let mut out = vec![head];
    for (e, ids) in s.scenarios.by_state() {
        if e == Evidence::Proven || ids.is_empty() {
            continue;
        }
        let mut line = format!(
            "  {} {}",
            e.as_str(),
            ids.iter()
                .take(MAX_IDS)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        );
        if ids.len() > MAX_IDS {
            line.push_str(&format!(" … +{}", ids.len() - MAX_IDS));
        }
        out.push(line);
    }
    out.push(match &s.next {
        Some(t) => format!("  next {t}"),
        None => "  all tasks done".to_string(),
    });
    out
}
