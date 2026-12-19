//! `sj ids reserve`: scenario numbers held for a change in `.specjutsu/ids.json` of the main
//! worktree, under a lock so concurrent runs never hand out the same number.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// One held range of a prefix's numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reservation {
    pub change: String,
    pub prefix: String,
    pub from: u64,
    pub to: u64,
    /// When it was made, RFC 3339 UTC.
    pub at: String,
}

/// The contents of `ids.json`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Reservations {
    pub v: u32,
    pub reservations: Vec<Reservation>,
}

const LOCK_WAIT: Duration = Duration::from_secs(5);
const LOCK_STALE: Duration = Duration::from_secs(60);

/// Reserve the next `n` (1..=100) free numbers of `prefix` for `change`: one more than the
/// highest number used under `spec_root` or held by any reservation (IDS-029..031).
pub fn reserve(
    project_root: &Path,
    spec_root: &Path,
    change: &str,
    prefix: &str,
    n: u64,
) -> Result<Reservation> {
    if !(1..=100).contains(&n) {
        bail!("n must be between 1 and 100, got {n}");
    }
    if !super::is_prefix(prefix) {
        bail!("`{prefix}` is not an ID prefix: a capital letter, then capitals or digits");
    }
    let used = super::highest_numbers(spec_root)?
        .get(prefix)
        .copied()
        .unwrap_or(0);
    let dir = crate::local::dir(project_root)?;
    let _lock = Lock::take(&dir)?;
    let path = dir.join("ids.json");
    let mut all = read(&path)?;
    let held = all
        .reservations
        .iter()
        .filter(|r| r.prefix == prefix)
        .map(|r| r.to)
        .max()
        .unwrap_or(0);
    let from = used.max(held) + 1;
    let r = Reservation {
        change: change.to_string(),
        prefix: prefix.to_string(),
        from,
        to: from + n - 1,
        at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    };
    all.v = 1;
    all.reservations.push(r.clone());
    write(&dir, &path, &all)?;
    Ok(r)
}

fn read(path: &Path) -> Result<Reservations> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Reservations {
            v: 1,
            reservations: Vec::new(),
        }),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Write `all` to `path` through a temporary file in `dir` and a rename.
fn write(dir: &Path, path: &Path, all: &Reservations) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(serde_json::to_string_pretty(all)?.as_bytes())?;
    tmp.write_all(b"\n")?;
    tmp.persist(path)
        .with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// `ids.lock`, created exclusively and removed on drop.
struct Lock(PathBuf);

impl Lock {
    fn take(dir: &Path) -> Result<Lock> {
        let path = dir.join("ids.lock");
        let start = Instant::now();
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Ok(Lock(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if is_stale(&path) {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    if start.elapsed() >= LOCK_WAIT {
                        bail!(
                            "{} is held by another sj run; try again, or remove it if no sj \
                             is running",
                            path.display()
                        );
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => return Err(e).with_context(|| format!("creating {}", path.display())),
            }
        }
    }
}

fn is_stale(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age > LOCK_STALE)
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
