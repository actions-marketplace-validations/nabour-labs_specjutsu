//! `sj spec approve`: record a hash of every scenario in a change's deltas (SPEC-110..112).

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::NaiveDate;

use super::{blocks, read, spec_files, Change};
use crate::spec;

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
    Ok(errors.first().map(|e| {
        let more = match errors.len() - 1 {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        format!("{}{more} (see sj spec validate {})", e.message, c.name)
    }))
}

/// Compute and write `changes/<change>/approval`, returning what it covers.
pub fn approve(c: &Change, date: NaiveDate) -> Result<Approval> {
    let a = compute(c)?;
    let path = c.dir.join(FILE);
    std::fs::write(&path, render(&a, date))
        .with_context(|| format!("cannot write {}", path.display()))?;
    Ok(a)
}

/// Today, or `SJ_TODAY` (`YYYY-MM-DD`) when set, so tests are deterministic.
pub fn today() -> NaiveDate {
    std::env::var("SJ_TODAY")
        .ok()
        .and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok())
        .unwrap_or_else(|| chrono::Utc::now().date_naive())
}
