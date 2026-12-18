//! `sj next --task` and `sj next --brief` (specjutsu/changes/apply-briefs).

use crate::support;

use assert_cmd::Command;
use support::Repo;

/// The scenario text of AUTO-007 and AUTO-008, distinct so a brief shows which one it carries.
const AUTO_007: &str = "#### Scenario: AUTO-007 Hold the window\n\
     - **WHEN** a run starts inside the window\n\
     - **THEN** the window stays held for 30 minutes\n";
const AUTO_008: &str = "#### Scenario: AUTO-008 Release the window\n\
     - **WHEN** the run finishes early\n\
     - **THEN** the window is released within 5 seconds\n";

/// A git repo on `main` with a specjutsu project, then a `feature` branch with the open change
/// `autorun-window`: tasks 1.1 (AUTO-007) and 1.2 (AUTO-008), both open.
fn repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(".gitignore", ".specjutsu/\nhome/\n");
    repo.write("specjutsu.toml", "schema = 1\nmode = \"guided\"\n");
    repo.write("specjutsu/specs/.gitkeep", "");
    repo.commit("init");

    repo.branch("feature");
    repo.write(
        "specjutsu/changes/autorun-window/proposal.md",
        "## Why\n\nHold the autorun window.\n",
    );
    repo.write(
        "specjutsu/changes/autorun-window/specs/auto/spec.md",
        &format!(
            "## ADDED Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
             {AUTO_007}\n{AUTO_008}"
        ),
    );
    repo.write(
        "specjutsu/changes/autorun-window/tasks.md",
        "# Tasks\n\n## 1. Window\n\n\
         - [ ] 1.1 Hold the window (AUTO-007)\n\
         - [ ] 1.2 Release the window (AUTO-008)\n",
    );
    repo.commit("propose autorun-window");
    repo
}

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("HOME", repo.path().join("home"))
        .args(args)
        .output()
        .unwrap()
}

// spec: LOOP-131
#[test]
fn loop_131_sj_next_task_picks_the_task() {
    let repo = repo();

    let out = sj(&repo, &["next", "autorun-window", "--task", "1.2"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        stdout.lines().any(|l| l.starts_with("task 1.2 ")),
        "no line starting `task 1.2 `:\n{stdout}"
    );
    for line in AUTO_008.lines() {
        assert!(
            stdout.contains(line),
            "missing AUTO-008 text {line:?}:\n{stdout}"
        );
    }
    assert!(
        !stdout.contains("AUTO-007"),
        "AUTO-007 in the output:\n{stdout}"
    );
    for line in AUTO_007.lines().skip(1) {
        assert!(
            !stdout.contains(line),
            "AUTO-007 text {line:?} in the output:\n{stdout}"
        );
    }

    let out = sj(&repo, &["next", "autorun-window", "--task", "9.9"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr:\n{stderr}");
    assert!(
        stderr
            .lines()
            .any(|l| l == "sj: autorun-window has no open task 9.9"),
        "stderr:\n{stderr}"
    );
}

/// The shipped test-writer prompt, the built-in copy a project without its own skill gets.
const SHIPPED_TEST_WRITER: &str = include_str!("../../../../skills/sj-apply/test-writer-prompt.md");

/// A prompt that shows the review fields, as a project's own edited prompt.
const FIELDS_PROMPT: &str = "# Mine\n\n---\n\ncommits=<commits> base=<BASE> head=<HEAD>\n";

/// The text after the prompt's first line that is exactly `---`.
fn body(prompt: &str) -> &str {
    let at = prompt.find("\n---\n").expect("prompt has a `---` line");
    &prompt[at + "\n---\n".len()..]
}

fn short(repo: &Repo, rev: &str) -> String {
    repo.git(&["rev-parse", "--short", rev]).trim().to_string()
}

/// Write `file` and commit it with `msg`, so each commit has its own change.
fn commit_file(repo: &Repo, file: &str, msg: &str) -> String {
    repo.write(file, msg);
    repo.commit(msg);
    short(repo, "HEAD")
}

fn ok_stdout(out: &std::process::Output) -> String {
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    stdout
}

// spec: LOOP-132
#[test]
fn loop_132_tests_brief_is_the_filled_in_shipped_prompt() {
    let repo = repo();
    let task = ok_stdout(&sj(&repo, &["next", "autorun-window", "--task", "1.1"]));

    let brief = ok_stdout(&sj(&repo, &["next", "autorun-window", "--brief", "tests"]));

    let first = brief.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    assert!(
        first.contains("autorun-window, task 1.1"),
        "first line {first:?}:\n{brief}"
    );
    // The task output less the controller's lines: `notice:`, `files` with its indented
    // paths, `review:` and `pairing:`.
    let mut kept = Vec::new();
    let mut in_files = false;
    for line in task.lines() {
        if in_files && line.starts_with("  ") {
            continue;
        }
        in_files = line == "files";
        if in_files
            || line.starts_with("notice:")
            || line.starts_with("review:")
            || line.starts_with("pairing:")
        {
            continue;
        }
        kept.push(line);
    }
    let want = kept.join("\n");
    assert!(
        brief.contains(want.trim_end()),
        "the `sj next autorun-window --task 1.1` output, less its controller lines, is not in the brief:\n{want}\n---\n{brief}"
    );
    for placeholder in ["<change>", "<N>", "<sj next output>", "<spec_root>"] {
        assert!(
            !brief.contains(placeholder),
            "{placeholder} left in the brief:\n{brief}"
        );
    }
    // It is the shipped prompt from after its `---` line: nothing before it, and every
    // line with no field in it, in order.
    assert!(
        !brief.contains("# Test-writer prompt"),
        "text before `---` in the brief:\n{brief}"
    );
    let mut rest = brief.as_str();
    for line in body(SHIPPED_TEST_WRITER)
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.contains('<'))
    {
        let at = rest
            .find(line)
            .unwrap_or_else(|| panic!("shipped line {line:?} missing or out of order:\n{brief}"));
        rest = &rest[at + line.len()..];
    }
}

// spec: LOOP-133
#[test]
fn loop_133_review_brief_names_only_the_tasks_commits() {
    let repo = repo();
    repo.write(
        ".claude/skills/sj-apply/task-reviewer-prompt.md",
        FIELDS_PROMPT,
    );
    repo.commit("project review prompt");
    let b = short(&repo, "HEAD");
    let red = commit_file(&repo, "a/red-007.txt", "test(AUTO-007): red");
    let other = commit_file(&repo, "a/red-008.txt", "test(AUTO-008): red");
    let green = commit_file(&repo, "a/green-007.txt", "feat(AUTO-007): green");

    let brief = ok_stdout(&sj(
        &repo,
        &[
            "next",
            "autorun-window",
            "--task",
            "1.1",
            "--brief",
            "review",
        ],
    ));

    let want = format!("commits={red} {green} base={b} head={green}");
    assert!(
        brief.lines().any(|l| l == want),
        "no line {want:?}:\n{brief}"
    );
    assert!(
        !brief.contains(&other),
        "the AUTO-008 commit {other} is in the brief:\n{brief}"
    );
}

// spec: LOOP-134
#[test]
fn loop_134_re_review_needs_the_commit_it_starts_after() {
    let repo = repo();
    repo.write(".claude/skills/sj-apply/re-review-prompt.md", FIELDS_PROMPT);
    repo.commit("project re-review prompt");
    commit_file(&repo, "a/red-007.txt", "test(AUTO-007): red");
    let r = commit_file(&repo, "a/green-007.txt", "feat(AUTO-007): green");
    let fix = commit_file(&repo, "a/fix-007.txt", "fix(AUTO-007): review finding");

    let out = sj(
        &repo,
        &[
            "next",
            "autorun-window",
            "--task",
            "1.1",
            "--brief",
            "re-review",
        ],
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr:\n{stderr}");
    assert!(
        stderr
            .lines()
            .any(|l| l == "sj: --brief re-review for task 1.1 needs --since <commit>"),
        "stderr:\n{stderr}"
    );

    let brief = ok_stdout(&sj(
        &repo,
        &[
            "next",
            "autorun-window",
            "--task",
            "1.1",
            "--brief",
            "re-review",
            "--since",
            &r,
        ],
    ));
    let want = format!("commits={fix} base={r} head={fix}");
    assert!(
        brief.lines().any(|l| l == want),
        "no line {want:?}:\n{brief}"
    );
}

// spec: LOOP-155
#[test]
fn loop_155_a_spec_commit_is_not_a_tasks_commit() {
    let repo = repo();
    repo.write(
        ".claude/skills/sj-apply/task-reviewer-prompt.md",
        FIELDS_PROMPT,
    );
    repo.commit("project review prompt");
    let spec = commit_file(
        &repo,
        "a/spec-007.txt",
        "spec(autorun-window): AUTO-007 covers the empty window",
    );
    let red = commit_file(&repo, "a/red-007.txt", "test(AUTO-007): red");
    let green = commit_file(&repo, "a/green-007.txt", "feat(AUTO-007): green");

    let brief = ok_stdout(&sj(
        &repo,
        &[
            "next",
            "autorun-window",
            "--task",
            "1.1",
            "--brief",
            "review",
        ],
    ));

    let want = format!("commits={red} {green} base={spec} head={green}");
    assert!(
        brief.lines().any(|l| l == want),
        "no line {want:?}:\n{brief}"
    );
}

// spec: LOOP-156
#[test]
fn loop_156_a_re_review_leaves_out_another_tasks_commits() {
    let repo = repo();
    repo.write(".claude/skills/sj-apply/re-review-prompt.md", FIELDS_PROMPT);
    repo.commit("project re-review prompt");
    commit_file(&repo, "a/red-007.txt", "test(AUTO-007): red");
    let r = commit_file(&repo, "a/green-007.txt", "feat(AUTO-007): green");
    let other = commit_file(&repo, "a/fix-008.txt", "fix(AUTO-008): trim the window");
    let fix = commit_file(&repo, "a/fix-007.txt", "fix(AUTO-007): clamp the window");
    let style = commit_file(&repo, "a/style.txt", "style: rustfmt");
    let shared = commit_file(
        &repo,
        "a/fix-shared.txt",
        "fix(AUTO-007, AUTO-008): share the clamp",
    );

    let brief = ok_stdout(&sj(
        &repo,
        &[
            "next",
            "autorun-window",
            "--task",
            "1.1",
            "--brief",
            "re-review",
            "--since",
            &r,
        ],
    ));

    let want = format!("commits={fix} {style} {shared} base={r} head={shared}");
    assert!(
        brief.lines().any(|l| l == want),
        "no line {want:?}:\n{brief}"
    );
    assert!(
        !brief.contains(&other),
        "the AUTO-008 commit {other} is in the brief:\n{brief}"
    );
}

// spec: LOOP-157
#[test]
fn loop_157_a_brief_can_be_printed_for_a_done_task() {
    let repo = repo();
    repo.write(
        "specjutsu/changes/autorun-window/tasks.md",
        "# Tasks\n\n## 1. Window\n\n\
         - [x] 1.1 Hold the window (AUTO-007)\n\
         - [ ] 1.2 Release the window (AUTO-008)\n",
    );
    repo.commit("close nothing yet: task 1.1 is checked");
    let b = short(&repo, "HEAD");
    let red = commit_file(&repo, "a/red-007.txt", "test(AUTO-007): red");
    let green = commit_file(&repo, "a/green-007.txt", "feat(AUTO-007): green");

    let brief = ok_stdout(&sj(
        &repo,
        &[
            "next",
            "autorun-window",
            "--task",
            "1.1",
            "--brief",
            "review",
        ],
    ));

    let first = brief.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    assert!(
        first.contains("autorun-window, task 1.1"),
        "first line {first:?}:\n{brief}"
    );
    for line in AUTO_007.lines() {
        assert!(
            brief.contains(line),
            "missing AUTO-007 text {line:?}:\n{brief}"
        );
    }
    let commits = format!("`{red} {green}`");
    assert!(
        brief.contains(&commits),
        "no commits {commits} in the brief:\n{brief}"
    );
    let base = format!("the code before them is `{b}`");
    assert!(
        brief.contains(&base),
        "no base {base:?} in the brief:\n{brief}"
    );

    let out = sj(&repo, &["next", "autorun-window", "--task", "1.1"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr:\n{stderr}");
    assert!(
        stderr
            .lines()
            .any(|l| l == "sj: autorun-window has no open task 1.1"),
        "stderr:\n{stderr}"
    );
}

// spec: LOOP-135
#[test]
fn loop_135_the_projects_edited_prompt_wins() {
    let repo = repo();
    repo.write(
        ".claude/skills/sj-apply/test-writer-prompt.md",
        "# Mine\n\n---\n\nTests for <change>, task <N>.\n",
    );

    let brief = ok_stdout(&sj(&repo, &["next", "autorun-window", "--brief", "tests"]));

    assert_eq!(
        brief.trim(),
        "Tests for autorun-window, task 1.1.",
        "brief:\n{brief}"
    );

    // An installed copy ends with the generated marker; the brief leaves it out.
    repo.write(
        ".claude/skills/sj-apply/test-writer-prompt.md",
        "# Mine\n\n---\n\nTests for <change>, task <N>.\n\
         <!-- specjutsu:generated 0123456789abcdef -->\n",
    );

    let brief = ok_stdout(&sj(&repo, &["next", "autorun-window", "--brief", "tests"]));

    assert_eq!(
        brief.trim(),
        "Tests for autorun-window, task 1.1.",
        "brief with the marker:\n{brief}"
    );
}

// spec: LOOP-136
#[test]
fn loop_136_brief_leaves_out_the_controllers_lines() {
    let repo = repo();
    repo.write("app/src/window.ts", "export const held = true;\n");
    repo.commit("window");

    let brief = ok_stdout(&sj(&repo, &["next", "autorun-window", "--brief", "tests"]));

    assert!(
        brief
            .lines()
            .any(|l| l == "task 1.1 Hold the window (AUTO-007)"),
        "no task line:\n{brief}"
    );
    for line in AUTO_007.lines() {
        assert!(
            brief.contains(line),
            "missing AUTO-007 text {line:?}:\n{brief}"
        );
    }
    assert!(
        brief.contains("sj test AUTO-007"),
        "no `sj test AUTO-007`:\n{brief}"
    );
    assert!(
        !brief.lines().any(|l| l == "files"),
        "a `files` line in the brief:\n{brief}"
    );
    assert!(
        !brief.lines().any(|l| l == "  app/src/window.ts"),
        "the changed file is listed in the brief:\n{brief}"
    );
    assert!(
        !brief.lines().any(|l| l.starts_with("review:")),
        "a `review:` line in the brief:\n{brief}"
    );
}

// spec: LOOP-153
#[test]
fn loop_153_single_brief_is_the_filled_in_shipped_prompt() {
    let repo = repo();

    let brief = ok_stdout(&sj(&repo, &["next", "autorun-window", "--brief", "single"]));

    let first = brief.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    assert!(
        first.contains("autorun-window, task 1.1"),
        "first line {first:?}:\n{brief}"
    );
    for line in AUTO_007.lines() {
        assert!(
            brief.contains(line),
            "missing AUTO-007 text {line:?}:\n{brief}"
        );
    }
    assert!(
        brief.contains("sj test AUTO-007"),
        "no `sj test AUTO-007`:\n{brief}"
    );
    for prefix in ["review:", "pairing:"] {
        assert!(
            !brief.lines().any(|l| l.starts_with(prefix)),
            "a `{prefix}` line in the brief:\n{brief}"
        );
    }
    // Read at run time, so the other tests here compile before the prompt exists.
    let shipped = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../skills/sj-apply/single-prompt.md"),
    )
    .expect("skills/sj-apply/single-prompt.md is shipped");
    let (before, after) = shipped
        .split_once("\n---\n")
        .expect("single-prompt.md has a `---` line");
    for line in before.lines().filter(|l| !l.trim().is_empty()) {
        assert!(
            !brief.lines().any(|l| l == line),
            "line {line:?} from before `---` is in the brief:\n{brief}"
        );
    }
    let mut rest = brief.as_str();
    for line in after
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.contains('<'))
    {
        let at = rest
            .find(line)
            .unwrap_or_else(|| panic!("shipped line {line:?} missing or out of order:\n{brief}"));
        rest = &rest[at + line.len()..];
    }
}

// spec: LOOP-154
#[test]
fn loop_154_a_task_with_no_scenario_has_no_single_brief() {
    // The marker decides, also when the task line mentions a scenario ID.
    for task in [
        "Update the README (no-scenario: docs)",
        "Update the README for AUTO-007 (no-scenario: docs)",
    ] {
        let repo = repo();
        repo.write(
            "specjutsu/changes/autorun-window/tasks.md",
            &format!("# Tasks\n\n## 1. Window\n\n- [ ] 1.1 {task}\n"),
        );
        repo.commit("a task with no scenario");

        let out = sj(&repo, &["next", "autorun-window", "--brief", "single"]);

        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{task}\nstdout:\n{stdout}\nstderr:\n{stderr}"
        );
        assert!(
            stderr
                .lines()
                .any(|l| l == "sj: --brief single for task 1.1 needs a task that names a scenario"),
            "{task}\nstderr:\n{stderr}"
        );
    }
}
