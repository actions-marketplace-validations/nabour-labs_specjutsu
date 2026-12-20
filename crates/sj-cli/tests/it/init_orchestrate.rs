//! CONF-084..086 from specjutsu/changes/orchestrate-model: `sj init` suggests the
//! orchestrator's settings as a commented `[orchestrate]` block after the commented
//! `[models]` block, and so does `sj adopt`.

use crate::support;

use assert_cmd::Command;
use sj_core::config;
use support::Repo;

const FINISH: &str = "# finish = { model = \"claude-sonnet-5-5\", effort = \"low\" }";

const SUGGESTED: [&str; 6] = [
    "# [orchestrate]",
    "# usage = true",
    "# model = \"claude-opus-5-5\"",
    "# effort = \"medium\"",
    "# feature_model = \"claude-fable-5-2\"",
    "# feature_effort = \"high\"",
];

fn init_empty_repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    Command::cargo_bin("sj")
        .unwrap()
        .arg("init")
        .arg("--root")
        .arg(repo.path())
        .assert()
        .success();
    repo
}

fn written(repo: &Repo) -> String {
    std::fs::read_to_string(repo.path().join(config::FILE)).unwrap()
}

/// The index of the `# [orchestrate]` line, which must come after the `# finish` line.
fn block_start(lines: &[&str], text: &str) -> usize {
    let finish = lines
        .iter()
        .position(|l| *l == FINISH)
        .unwrap_or_else(|| panic!("no `# finish` line in:\n{text}"));
    lines
        .iter()
        .enumerate()
        .skip(finish + 1)
        .find(|(_, l)| **l == SUGGESTED[0])
        .map(|(i, _)| i)
        .unwrap_or_else(|| {
            panic!("no `# [orchestrate]` line after the `# finish` line in:\n{text}")
        })
}

// spec: CONF-084
#[test]
fn conf_084_init_writes_the_orchestrators_settings_commented_out() {
    let repo = init_empty_repo();
    let text = written(&repo);
    let lines: Vec<&str> = text.lines().collect();
    let start = block_start(&lines, &text);
    assert_eq!(
        lines.get(start..start + SUGGESTED.len()),
        Some(&SUGGESTED[..]),
        "{text}"
    );

    let o = config::load(repo.path()).unwrap().orchestrate;
    assert!(!o.usage, "{o:?}");
    assert_eq!(
        (o.model.as_deref(), o.effort.as_deref()),
        (None, None),
        "{o:?}"
    );
    assert_eq!(
        (o.feature_model.as_deref(), o.feature_effort.as_deref()),
        (None, None),
        "{o:?}"
    );
}

// spec: CONF-085
#[test]
fn conf_085_adopt_writes_the_same_commented_orchestrator_settings() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let adopt = |extra: &[&str]| {
        Command::cargo_bin("sj")
            .unwrap()
            .arg("adopt")
            .args(extra)
            .arg("--root")
            .arg(dir.path())
            .assert()
            .success()
            .get_output()
            .clone()
    };
    let feature_model = SUGGESTED[4];

    let printed = String::from_utf8(adopt(&["--dry-run"]).stdout).unwrap();
    let printed_lines: Vec<&str> = printed.lines().collect();
    assert!(printed_lines.contains(&"# [orchestrate]"), "{printed}");
    assert!(printed_lines.contains(&feature_model), "{printed}");

    adopt(&[]);
    let text = std::fs::read_to_string(dir.path().join(config::FILE)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"# [orchestrate]"), "{text}");
    assert!(lines.contains(&feature_model), "{text}");
}

// spec: CONF-086
#[test]
fn conf_086_the_uncommented_orchestrator_suggestion_is_a_valid_orchestrate_table() {
    let repo = init_empty_repo();
    let text = written(&repo);
    let lines: Vec<&str> = text.lines().collect();
    let start = block_start(&lines, &text);
    let uncommented: String = lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if (start..start + SUGGESTED.len()).contains(&i) {
                l.strip_prefix("# ").unwrap_or(l)
            } else {
                l
            }
        })
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(repo.path().join(config::FILE), &uncommented).unwrap();

    let o = config::load(repo.path()).unwrap().orchestrate;
    assert!(o.usage, "{o:?}");
    assert_eq!(
        (o.model.as_deref(), o.effort.as_deref()),
        (Some("claude-opus-5-5"), Some("medium")),
        "{o:?}"
    );
    assert_eq!(
        (o.feature_model.as_deref(), o.feature_effort.as_deref()),
        (Some("claude-fable-5-2"), Some("high")),
        "{o:?}"
    );
}
