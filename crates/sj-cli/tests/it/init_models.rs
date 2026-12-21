//! CONF-071..073 from specjutsu/changes/skill-chain-instructions: `sj init` suggests
//! the recommended stage models as a commented `[models]` block, and so does `sj adopt`.

use crate::support;

use assert_cmd::Command;
use sj_adapters::stages::Stage;
use sj_core::config;
use support::Repo;

const SUGGESTED: [&str; 6] = [
    "# [models]",
    "# explore = { model = \"claude-opus-5-5\", effort = \"high\" }",
    "# tests = { model = \"claude-sonnet-5-5\", effort = \"high\" }",
    "# review = { model = \"claude-opus-5-5\", effort = \"medium\" }",
    "# implement = { model = \"claude-sonnet-5-5\", effort = \"medium\" }",
    "# finish = { model = \"claude-sonnet-5-5\", effort = \"low\" }",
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

// spec: CONF-071
#[test]
fn conf_071_init_writes_the_recommended_models_commented_out() {
    let repo = init_empty_repo();
    let text = written(&repo);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| *l == SUGGESTED[0])
        .unwrap_or_else(|| panic!("no `# [models]` line in:\n{text}"));
    assert_eq!(
        lines.get(start..start + SUGGESTED.len()),
        Some(&SUGGESTED[..]),
        "{text}"
    );

    let c = config::load(repo.path()).unwrap();
    let expected = [
        (Stage::Explore, "claude-opus-5-5", "high"),
        (Stage::Tests, "claude-sonnet-5-5", "high"),
        (Stage::Review, "claude-opus-5-5", "medium"),
        (Stage::Implement, "claude-sonnet-5-5", "medium"),
        (Stage::Finish, "claude-sonnet-5-5", "low"),
    ];
    for (stage, model, effort) in expected {
        let m = c.stages.model(stage);
        assert_eq!(
            (m.model.as_deref(), m.effort.as_deref()),
            (Some(model), Some(effort)),
            "stage {}",
            stage.as_str()
        );
    }
}

// spec: CONF-073
#[test]
fn conf_073_the_uncommented_suggestion_is_a_valid_models_table() {
    let repo = init_empty_repo();
    let text = written(&repo);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| *l == SUGGESTED[0])
        .unwrap_or_else(|| panic!("no `# [models]` line in:\n{text}"));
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

    let c = config::load(repo.path()).unwrap();
    let expected = [
        (Stage::Explore, "claude-opus-5-5", "high"),
        (Stage::Tests, "claude-sonnet-5-5", "high"),
        (Stage::Review, "claude-opus-5-5", "medium"),
        (Stage::Implement, "claude-sonnet-5-5", "medium"),
        (Stage::Finish, "claude-sonnet-5-5", "low"),
    ];
    for (stage, model, effort) in expected {
        let m = c.stages.model(stage);
        assert_eq!(
            (m.model.as_deref(), m.effort.as_deref()),
            (Some(model), Some(effort)),
            "stage {}",
            stage.as_str()
        );
    }
}

// spec: CONF-072
#[test]
fn conf_072_adopt_writes_the_same_commented_models() {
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
    let review = SUGGESTED[3];

    let printed = String::from_utf8(adopt(&["--dry-run"]).stdout).unwrap();
    let printed_lines: Vec<&str> = printed.lines().collect();
    assert!(printed_lines.contains(&"# [models]"), "{printed}");
    assert!(printed_lines.contains(&review), "{printed}");

    adopt(&[]);
    let text = std::fs::read_to_string(dir.path().join(config::FILE)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"# [models]"), "{text}");
    assert!(lines.contains(&review), "{text}");
}
