//! `sj next --brief`: a subagent's prompt from the `sj-apply` skill, filled in for one task.

use std::path::Path;
use std::sync::OnceLock;

use anyhow::{bail, Context, Result};
use regex::{Captures, Regex};

use super::{default_base, next, task_number};
use crate::authoring::blocks;
use crate::git::Git;

/// The `sj-apply` stage a brief is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Tests,
    Implement,
    Single,
    Review,
    ReReview,
}

impl Stage {
    /// The stage's name on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Stage::Tests => "tests",
            Stage::Implement => "implement",
            Stage::Single => "single",
            Stage::Review => "review",
            Stage::ReReview => "re-review",
        }
    }

    /// The stage's prompt file in the `sj-apply` skill.
    pub fn file(self) -> &'static str {
        match self {
            Stage::Tests => "test-writer-prompt.md",
            Stage::Implement => "implementer-prompt.md",
            Stage::Single => "single-prompt.md",
            Stage::Review => "task-reviewer-prompt.md",
            Stage::ReReview => "re-review-prompt.md",
        }
    }

    fn reviews(self) -> bool {
        matches!(self, Stage::Review | Stage::ReReview)
    }
}

/// The stage's prompt: the project's `.claude/skills/sj-apply/` copy, then
/// `.agents/skills/sj-apply/`, else the one built into `sj`; an installed copy's
/// generated-file marker line left out.
pub fn prompt(root: &Path, stage: Stage) -> Result<String> {
    for dir in [".claude", ".agents"] {
        let path = root.join(dir).join("skills/sj-apply").join(stage.file());
        if path.is_file() {
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            return Ok(sj_adapters::claude::strip_generated(&text).to_string());
        }
    }
    sj_adapters::claude::REFERENCES
        .iter()
        .find(|(skill, file, _)| *skill == "sj-apply" && *file == stage.file())
        .map(|(_, _, text)| text.to_string())
        .with_context(|| format!("no built-in sj-apply/{}", stage.file()))
}

/// The text after the first line that is exactly `---` (the whole text if none), leading
/// blank lines dropped.
pub fn body(prompt: &str) -> &str {
    let mut at = 0;
    let mut found = None;
    for line in prompt.split_inclusive('\n') {
        at += line.len();
        if line.trim_end_matches(['\n', '\r']) == "---" {
            found = Some(at);
            break;
        }
    }
    let rest = &prompt[found.unwrap_or(0)..];
    let mut start = 0;
    for line in rest.split_inclusive('\n') {
        if !line.trim().is_empty() {
            break;
        }
        start += line.len();
    }
    &rest[start..]
}

/// The commits a review covers, as short hashes oldest first, with `BASE` and `HEAD`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commits {
    pub base: String,
    pub head: String,
    pub commits: Vec<String>,
}

/// Task `n`'s commits. With `since`: `<since>..HEAD` less commits that name a scenario ID and
/// none of `ids` (another task's); commits naming no ID stay, and `BASE` is `since` itself.
/// Without it: those since the merge-base with the base branch whose subject names one of
/// `ids`, where a `spec(...)` commit is not a task's commit even when it names an ID, and
/// `BASE` is the parent of the first.
pub fn task_commits(
    root: &Path,
    n: &str,
    ids: &[String],
    since: Option<&str>,
    base: Option<&str>,
) -> Result<Commits> {
    let git = Git::new(root);
    let (from, label) = match since {
        Some(rev) => (
            git.resolve(rev)
                .map_err(|_| anyhow::anyhow!("--since {rev}: no such commit"))?,
            rev.to_string(),
        ),
        None => {
            let base = default_base(root, base)
                .context("no base branch found; pass --base or --since <commit>")?;
            (git.merge_base(&base, "HEAD")?, base)
        }
    };
    let log = git.run(&[
        "log",
        "--reverse",
        "--format=%h%x00%s",
        &format!("{from}..HEAD"),
    ])?;
    let commits: Vec<String> = log
        .lines()
        .filter_map(|l| l.split_once('\0'))
        .filter(|(_, subject)| {
            let named = blocks::task_ids(subject);
            if since.is_some() {
                named.is_empty() || named.iter().any(|id| ids.contains(id))
            } else {
                subject.split(['(', ':']).next() != Some("spec")
                    && named.iter().any(|id| ids.contains(id))
            }
        })
        .map(|(hash, _)| hash.to_string())
        .collect();
    let Some(first) = commits.first() else {
        bail!("task {n} has no commits since {label}");
    };
    let short = |rev: &str| -> Result<String> {
        Ok(git.run(&["rev-parse", "--short", rev])?.trim().to_string())
    };
    Ok(Commits {
        base: match since {
            Some(_) => short(&from)?,
            None => short(&format!("{first}^"))?,
        },
        head: short("HEAD")?,
        commits,
    })
}

/// The filled-in brief for `stage` of the task `task` (the first open one when `None`; a done
/// task is accepted when a change is named too), or `None` when no task is open.
pub fn brief(
    root: &Path,
    spec_root: &Path,
    change: Option<&str>,
    task: Option<&str>,
    stage: Stage,
    since: Option<&str>,
    base: Option<&str>,
) -> Result<Option<String>> {
    let Some(n) = next::next_task_in(root, spec_root, change, task, base, change.is_some())? else {
        return Ok(None);
    };
    let number = task_number(&n.task).to_string();
    let ids: Vec<String> = n.scenarios.iter().map(|s| s.id.clone()).collect();
    if stage == Stage::Single && n.pairing.is_none() {
        bail!("--brief single for task {number} needs a task that names a scenario");
    }
    let commits = if stage.reviews() {
        if since.is_none() && (stage == Stage::ReReview || ids.is_empty()) {
            bail!(
                "--brief {} for task {number} needs --since <commit>",
                stage.name()
            );
        }
        Some(task_commits(root, &number, &ids, since, base)?)
    } else {
        None
    };
    let output = next::render_brief(&n);
    let spec_root_rel = spec_root
        .strip_prefix(root)
        .unwrap_or(spec_root)
        .to_string_lossy()
        .replace('\\', "/");
    let prompt = prompt(root, stage)?;

    static FIELD: OnceLock<Regex> = OnceLock::new();
    let field = FIELD.get_or_init(|| {
        Regex::new(r"<(change|N|sj next output|spec_root|BASE|HEAD|commits)>").unwrap()
    });
    // One pass, so text filled in (a scenario's own `<...>`) is never filled again.
    let filled = field.replace_all(body(&prompt), |c: &Captures| -> String {
        let review = commits.as_ref();
        match (&c[1], review) {
            ("change", _) => n.change.clone(),
            ("N", _) => number.clone(),
            ("sj next output", _) => output.trim_end().to_string(),
            ("spec_root", _) => spec_root_rel.clone(),
            ("BASE", Some(r)) => r.base.clone(),
            ("HEAD", Some(r)) => r.head.clone(),
            ("commits", Some(r)) => r.commits.join(" "),
            _ => c[0].to_string(),
        }
    });
    Ok(Some(filled.into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_is_after_the_first_rule_line() {
        assert_eq!(body("# T\n\n---\n\nHi <N>.\n---\nx\n"), "Hi <N>.\n---\nx\n");
        assert_eq!(body("\n\nno rule\n"), "no rule\n");
        assert_eq!(body("a\n----\nb\n"), "a\n----\nb\n");
    }
}
