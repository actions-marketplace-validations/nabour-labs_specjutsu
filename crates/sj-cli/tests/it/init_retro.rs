//! ADAPT-125 from specjutsu/changes/add-sj-retro: `sj init --agents claude,codex` installs
//! `sj-retro` in Claude Code's own copy and in the shared `.agents/skills/` copy.

use assert_cmd::Command;
use sj_adapters::claude;

/// The embedded `sj-retro/SKILL.md`.
fn embedded_retro() -> &'static str {
    claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-retro")
        .map(|(_, src)| *src)
        .expect("sj-retro is not in the embedded SKILLS")
}

/// `text` without the `model:` and `effort:` lines Claude Code's copy may carry in its
/// frontmatter, with CRLF read as LF.
fn without_model_lines(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut out = String::new();
    let mut fences = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == "---" {
            fences += 1;
        }
        let in_frontmatter = fences == 1;
        if in_frontmatter && (line.starts_with("model:") || line.starts_with("effort:")) {
            continue;
        }
        out.push_str(line);
    }
    out
}

// spec: ADAPT-125
#[test]
fn adapt_125_sj_retro_is_installed_for_claude_code_and_the_shared_copy() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(root)
        .status()
        .unwrap();
    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .args(["init", "--agents", "claude,codex"])
        .assert()
        .success();

    let source = without_model_lines(embedded_retro());
    for rel in [
        ".claude/skills/sj-retro/SKILL.md",
        ".agents/skills/sj-retro/SKILL.md",
    ] {
        let path = root.join(rel);
        assert!(path.is_file(), "{rel} was not installed");
        let installed = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            without_model_lines(claude::strip_generated(&installed)),
            source,
            "{rel} differs from the embedded sj-retro/SKILL.md"
        );
    }
}

/// The frontmatter lines of `text`, between its opening and closing `---`.
fn frontmatter(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let rest = text.strip_prefix("---\n").expect("no frontmatter");
    let end = rest.find("\n---\n").expect("frontmatter not closed");
    rest[..end].lines().map(str::to_string).collect()
}

// spec: ADAPT-126
#[test]
fn adapt_126_the_retro_skill_takes_the_review_stage_model() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(root)
        .status()
        .unwrap();
    std::fs::write(
        root.join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n\n[models]\nreview = { model = \"opus\", effort = \"high\" }\n",
    )
    .unwrap();
    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("HOME", root.join("home"))
        .args(["init", "--agents", "claude,codex"])
        .assert()
        .success();

    let claude_copy =
        std::fs::read_to_string(root.join(".claude/skills/sj-retro/SKILL.md")).unwrap();
    let front = frontmatter(&claude_copy);
    assert!(
        front.iter().any(|l| l == "model: opus"),
        ".claude/skills/sj-retro/SKILL.md lacks `model: opus`: {front:?}"
    );
    assert!(
        front.iter().any(|l| l == "effort: high"),
        ".claude/skills/sj-retro/SKILL.md lacks `effort: high`: {front:?}"
    );

    let shared = std::fs::read_to_string(root.join(".agents/skills/sj-retro/SKILL.md")).unwrap();
    for line in shared.lines() {
        assert_ne!(
            line.trim_end(),
            "model: opus",
            ".agents copy has `model: opus`"
        );
        assert_ne!(
            line.trim_end(),
            "effort: high",
            ".agents copy has `effort: high`"
        );
    }
}
