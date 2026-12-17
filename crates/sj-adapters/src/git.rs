//! The opt-in git hook: a marked block in `hooks/commit-msg` of the repository's
//! common git directory, so linked worktrees share it. The user's script stays first and
//! unchanged; removal restores it byte for byte.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::claude::{put, read_opt, rel, Change};

const BEGIN: &str = "# specjutsu:begin";
const END: &str = "# specjutsu:end";
const SHEBANG: &str = "#!/bin/sh\n";

/// The block as written. Only exit 1 from `sj` blocks; any other failure (a panic, a usage
/// error, a signal) or no `sj` on `PATH` lets the commit through with a warning. The `||`
/// keeps a user script's `set -e` from exiting on sj's status before it is read.
const BLOCK: &str = "# specjutsu:begin
if command -v sj >/dev/null 2>&1; then
  specjutsu_status=0
  sj hook git commit-msg \"$1\" || specjutsu_status=$?
  if [ \"$specjutsu_status\" -eq 1 ]; then
    exit 1
  elif [ \"$specjutsu_status\" -ne 0 ]; then
    echo \"specjutsu: sj hook failed ($specjutsu_status); commit not checked\" >&2
  fi
else
  echo \"specjutsu: sj not on PATH; commit not checked\" >&2
fi
# specjutsu:end
";

/// `commit-msg` in the hooks folder of the common git directory of `root`, or `None` when
/// `root` is not in a git repository. Failing to run git at all is an error.
fn path(root: &Path) -> Result<Option<PathBuf>> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--git-common-dir"])
        .output()
        .context("cannot run git")?;
    if !out.status.success() {
        return Ok(None);
    }
    let dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok(Some(root.join(dir).join("hooks").join("commit-msg")))
}

/// `core.hooksPath` as git reports it, when another tool has set it.
fn hooks_path(root: &Path) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["config", "core.hooksPath"])
        .output()
        .ok()?;
    let value = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !value.is_empty()).then_some(value)
}

/// What `sj init --agents git` prints instead of writing: outside a git repository, when
/// `core.hooksPath` is set, or when the existing hook would not run an appended block.
pub fn notice(root: &Path) -> Option<String> {
    // First: a global or system `core.hooksPath` is visible outside a repository too.
    let Some(p) = path(root).ok()? else {
        return Some("git: not a git repository; skipped".to_string());
    };
    if let Some(h) = hooks_path(root) {
        return Some(format!(
            "git: core.hooksPath is {h}; add 'sj hook git commit-msg \"$1\"' to its commit-msg hook"
        ));
    }
    refusal(&p, root)
}

/// Why the commit-msg hook at `p` is left as it is: an appended block would not run in it,
/// or moving the block there from `pre-commit` would lose the check.
fn refusal(p: &Path, root: &Path) -> Option<String> {
    let appendable = match std::fs::read_to_string(p) {
        Ok(text) => runs_appended(&text),
        Err(e) => e.kind() != std::io::ErrorKind::InvalidData,
    };
    if !appendable {
        return Some(format!(
            "git: {} would not run an appended block; add 'sj hook git commit-msg \"$1\"' to it",
            rel(p, root)
        ));
    }
    let pre = old_path(p);
    read_old(&pre)?;
    unsafe_move(p, &pre, root)
}

/// Why the block in `pre` cannot move to the existing hook at `p`.
#[cfg(unix)]
fn unsafe_move(p: &Path, pre: &Path, root: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let (msg, old) = (std::fs::metadata(p).ok()?, std::fs::metadata(pre).ok()?);
    if (msg.dev(), msg.ino()) == (old.dev(), old.ino()) {
        return Some(format!(
            "git: {} and {} are the same file; give commit-msg its own file and run sj update",
            rel(p, root),
            rel(pre, root)
        ));
    }
    (msg.mode() & 0o111 == 0).then(|| {
        format!(
            "git: {} is not executable; make it executable and run sj update",
            rel(p, root)
        )
    })
}

#[cfg(not(unix))]
fn unsafe_move(_p: &Path, _pre: &Path, _root: &Path) -> Option<String> {
    None
}

/// Whether a `sh` block appended to `text` would run: its shebang, if any, names a
/// Bourne-style shell, and no line before our block (or in the whole file, without one) is
/// an `exec` or `exit` command at its first column. Lines after the block run after it.
fn runs_appended(text: &str) -> bool {
    let before = match block_range(text) {
        Some((b, _)) => &text[..b],
        None => text,
    };
    if let Some(line) = text.lines().next().and_then(|l| l.strip_prefix("#!")) {
        let mut words = line.split_whitespace();
        let mut prog = words.next().unwrap_or("");
        if prog.rsplit('/').next() == Some("env") {
            prog = words.find(|w| !w.starts_with('-')).unwrap_or("");
        }
        let name = prog.rsplit('/').next().unwrap_or("");
        if !["sh", "bash", "dash", "ksh", "zsh"].contains(&name) {
            return false;
        }
    }
    !before.lines().any(|l| {
        l.starts_with("exec ")
            || l.strip_prefix("exit")
                .is_some_and(|r| r.is_empty() || r.starts_with([' ', '\t', ';']))
    })
}

/// The byte range of the block, its trailing newline included.
fn block_range(text: &str) -> Option<(usize, usize)> {
    let b = text.find(BEGIN)?;
    let e = text[b..].find(END)? + b + END.len();
    let e = if text[e..].starts_with('\n') {
        e + 1
    } else {
        e
    };
    Some((b, e))
}

/// Whether `root` is inside a git repository.
pub fn is_repo(root: &Path) -> bool {
    matches!(path(root), Ok(Some(_)))
}

/// The hook earlier versions installed the block in, beside `commit-msg`.
fn old_path(p: &Path) -> PathBuf {
    p.with_file_name("pre-commit")
}

/// The old hook's text when it holds our block. Any other `pre-commit` (unreadable as UTF-8,
/// a compiled hook) is not ours to touch.
fn read_old(p: &Path) -> Option<String> {
    std::fs::read_to_string(p)
        .ok()
        .filter(|t| t.contains(BEGIN))
}

fn holds_block(p: &Path) -> bool {
    std::fs::read_to_string(p).is_ok_and(|t| t.contains(BEGIN))
}

/// Whether the commit-msg hook holds the specjutsu block, or the pre-commit hook still holds
/// the one an earlier version installed there.
pub fn is_installed(root: &Path) -> bool {
    path(root)
        .ok()
        .flatten()
        .is_some_and(|p| holds_block(&p) || holds_block(&old_path(&p)))
}

/// Whether the commit-msg hook holds the specjutsu block, so commits are checked.
pub fn checks_commits(root: &Path) -> bool {
    path(root).ok().flatten().is_some_and(|p| holds_block(&p))
}

/// `text` without its block and the line break before it, or `None` when it has no block.
fn without_block(text: &str) -> Option<String> {
    let (b, e) = block_range(text)?;
    let before = &text[..b];
    let before = before.strip_suffix('\n').unwrap_or(before);
    Some(format!("{before}{}", &text[e..]))
}

/// Append the block to the hook, or refresh it in place; a missing hook is created with a
/// `#!/bin/sh` line and made executable; an existing hook keeps its mode. Nothing is written
/// when `core.hooksPath` is set: those hooks belong to another tool. Nor when the existing
/// hook would not run the block, nor outside a git repository.
pub fn plan(root: &Path) -> Result<Vec<crate::plan::Step>> {
    let Some(p) = path(root)? else {
        return Ok(Vec::new());
    };
    if hooks_path(root).is_some() {
        return Ok(Vec::new());
    }
    if refusal(&p, root).is_some() {
        return Ok(Vec::new());
    }
    let old = read_opt(&p)?;
    let new = match old.as_deref() {
        None => format!("{SHEBANG}\n{BLOCK}"),
        Some(t) => match block_range(t) {
            Some((b, e)) => format!("{}{BLOCK}{}", &t[..b], &t[e..]),
            None => format!("{t}\n{BLOCK}"),
        },
    };
    let pre = old_path(&p);
    let mut steps: Vec<_> = crate::plan::put(p, root, old.as_deref(), new)
        .map(crate::plan::Step::executable)
        .into_iter()
        .collect();
    // After the block is in `commit-msg`, take the old one out of `pre-commit`.
    if let Some(t) = read_old(&pre) {
        match without_block(&t) {
            Some(rest) if rest.is_empty() || rest == SHEBANG => {
                steps.push(crate::plan::Step::delete(pre, root));
            }
            Some(rest) => steps.extend(crate::plan::put(pre, root, Some(&t), rest)),
            None => {}
        }
    }
    Ok(steps)
}

/// Remove the block and the line break before it, from `commit-msg` and from a `pre-commit`
/// an earlier version installed it in; a hook left with only the shebang is deleted. Outside
/// a git repository there is nothing to remove.
pub fn remove(root: &Path) -> Result<Vec<Change>> {
    let mut out = Vec::new();
    let Some(p) = path(root)? else {
        return Ok(out);
    };
    let pre = old_path(&p);
    let from_pre = read_old(&pre).map(|t| (pre, t));
    // A hook that is not text holds no block of ours.
    let from_msg = match std::fs::read(&p).map(String::from_utf8) {
        Ok(Err(_)) => None,
        _ => read_opt(&p)?.map(|t| (p, t)),
    };
    for (p, old) in from_pre.into_iter().chain(from_msg) {
        let Some(new) = without_block(&old) else {
            continue;
        };
        if new.is_empty() || new == SHEBANG {
            std::fs::remove_file(&p)?;
            out.push(Change::Removed(rel(&p, root)));
        } else {
            put(&p, root, Some(&old), &new, &mut out)?;
        }
    }
    Ok(out)
}
