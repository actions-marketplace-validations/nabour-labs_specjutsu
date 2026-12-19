//! The repository's local `.specjutsu/` folder: in the main worktree, shared by every linked
//! worktree, and never committed (it ignores itself).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::git::Git;

/// `.specjutsu/` of the main worktree of the repository `root` is in (the first entry of
/// `git worktree list`), created with a `.gitignore` holding `*` when it has none (IDS-037).
pub fn dir(root: &Path) -> Result<PathBuf> {
    let dir = path(root)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let ignore = dir.join(".gitignore");
    if !ignore.exists() {
        std::fs::write(&ignore, "*\n").with_context(|| format!("writing {}", ignore.display()))?;
    }
    Ok(dir)
}

/// Where `.specjutsu/` of the main worktree of the repository `root` is in, without creating it.
pub fn path(root: &Path) -> Result<PathBuf> {
    let main = Git::new(root)
        .worktrees()?
        .into_iter()
        .next()
        .context("git worktree list printed no worktree")?
        .path;
    Ok(main.join(".specjutsu"))
}
