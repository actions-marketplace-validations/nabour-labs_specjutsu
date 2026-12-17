//! `sj test --affected`: what the files changed since the merge-base with the base branch
//! could break.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{anyhow, bail, Context, Result};

use crate::config::{Config, Runner};
use crate::git::Git;

/// The Cargo part of an affected set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CargoPick {
    /// No Cargo test runs.
    #[default]
    None,
    /// A root build file changed: every member runs.
    Workspace,
    /// These members, by name.
    Members(BTreeSet<String>),
}

/// What `sj test --affected` runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Affected {
    /// The base branch the changes are measured from.
    pub base: String,
    pub cargo: CargoPick,
}

impl Affected {
    /// The names printed after `affected: `: the Cargo members in name order, or `workspace`.
    pub fn names(&self) -> Vec<String> {
        match &self.cargo {
            CargoPick::None => Vec::new(),
            CargoPick::Workspace => vec!["workspace".to_string()],
            CargoPick::Members(m) => m.iter().cloned().collect(),
        }
    }
}

/// Files at the Cargo workspace root whose change can affect any member.
fn is_root_build_file(path: &str) -> bool {
    matches!(
        path,
        "Cargo.toml" | "Cargo.lock" | "rust-toolchain" | "rust-toolchain.toml"
    ) || path.starts_with(".cargo/")
}

/// The affected set at `root`, measured from the merge-base of `base` (else the default base
/// `sj next` uses) and `HEAD`, counting uncommitted and untracked files. Only the suites
/// `config` lists count: with no Cargo suite, no Cargo member is looked for.
pub fn affected(root: &Path, config: &Config, base: Option<&str>) -> Result<Affected> {
    let base = crate::agent_loop::default_base(root, base)
        .ok_or_else(|| anyhow!("no base branch found; pass --base <ref>"))?;
    let git = Git::new(root);
    let mb = git.merge_base(&base, "HEAD")?;
    let changed = git.changed_files(&mb)?;
    let mut cargo = CargoPick::None;
    for s in config.packages.iter().flat_map(|p| &p.suites) {
        // The Cargo suite runs at the root, as one workspace.
        if s.runner == Runner::Cargo
            && cargo == CargoPick::None
            && root.join("Cargo.toml").is_file()
        {
            cargo = cargo_pick(root, &changed)?;
        }
    }
    Ok(Affected { base, cargo })
}

/// The members holding a changed file and every member that depends on one of them.
fn cargo_pick(root: &Path, changed: &[String]) -> Result<CargoPick> {
    if changed.iter().any(|f| is_root_build_file(f)) {
        return Ok(CargoPick::Workspace);
    }
    let out = std::process::Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .context("running cargo metadata")?;
    if !out.status.success() {
        bail!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    let root_abs = std::fs::canonicalize(root)?;
    // Member name → (folder relative to the root, `/`-separated, names of member path deps).
    let mut members: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let (Some(name), Some(manifest)) = (p["name"].as_str(), p["manifest_path"].as_str()) else {
            continue;
        };
        let dir = Path::new(manifest).parent().unwrap_or(Path::new(""));
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        // A member outside the root holds none of the changed files.
        let Ok(rel) = dir.strip_prefix(&root_abs) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let deps = p["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["path"].is_string())
            .filter_map(|d| d["name"].as_str().map(str::to_string))
            .collect();
        members.insert(name.to_string(), (rel, deps));
    }

    // Each changed file belongs to the member with the deepest folder holding it.
    let mut picked: BTreeSet<String> = BTreeSet::new();
    for f in changed {
        let owner = members
            .iter()
            .filter(|(_, (dir, _))| dir.is_empty() || f.starts_with(&format!("{dir}/")))
            .max_by_key(|(_, (dir, _))| dir.len());
        if let Some((name, _)) = owner {
            picked.insert(name.clone());
        }
    }
    // Close over reverse dependencies.
    loop {
        let more: Vec<String> = members
            .iter()
            .filter(|(n, (_, deps))| {
                !picked.contains(*n) && deps.iter().any(|d| picked.contains(d))
            })
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        picked.extend(more);
    }
    Ok(if picked.is_empty() {
        CargoPick::None
    } else {
        CargoPick::Members(picked)
    })
}
