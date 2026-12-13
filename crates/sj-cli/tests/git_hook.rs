//! The opt-in git pre-commit hook from specjutsu/changes/git-pre-commit-hook.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::cargo::CommandCargoExt;
use assert_cmd::Command;
use support::Repo;

const CONFIG: &str = "schema = 1\nmode = \"guided\"\n";
const HOOK: &str = ".git/hooks/pre-commit";

/// Point git at no global or system config, so a developer's `core.hooksPath` can't leak in.
fn isolate(cmd: &mut std::process::Command) -> &mut std::process::Command {
    cmd.env("GIT_CONFIG_GLOBAL", "/nonexistent/specjutsu-test-gitconfig")
        .env("GIT_CONFIG_NOSYSTEM", "1")
}

fn git(repo: &Repo, args: &[&str]) {
    let out = isolate(std::process::Command::new("git").current_dir(repo.path()))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `sj` in `repo`, isolated from the developer's git config and Claude session.
fn sj(repo: &Repo) -> Command {
    let mut cmd = std::process::Command::cargo_bin("sj").unwrap();
    isolate(&mut cmd)
        .current_dir(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR");
    Command::from_std(cmd)
}

fn repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    git(&repo, &["init", "-q", "-b", "main"]);
    repo.write("specjutsu.toml", CONFIG);
    repo
}

fn init(repo: &Repo, args: &[&str]) {
    sj(repo).arg("init").args(args).assert().success();
}

/// The text between `# specjutsu:begin` and `# specjutsu:end`, or `None`.
fn block(text: &str) -> Option<&str> {
    let b = text.find("# specjutsu:begin")?;
    let e = text[b..].find("# specjutsu:end")? + b;
    Some(&text[b..e])
}

#[test]
fn adapt_065_init_creates_an_executable_pre_commit_with_the_block() {
    let repo = repo();
    assert!(!repo.path().join(HOOK).exists());
    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(text.starts_with("#!/bin/sh\n"), "{text}");
    let b = block(&text).unwrap_or_else(|| panic!("no marked block: {text}"));
    assert!(b.contains("sj hook git pre-commit"), "{text}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(repo.path().join(HOOK))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "mode {mode:o}");
    }
}

#[test]
fn adapt_066_an_existing_pre_commit_is_kept_and_restored_on_removal() {
    let repo = repo();
    let original = "#!/bin/sh\nnpm run lint\n";
    repo.write(HOOK, original);
    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(text.starts_with(original), "{text}");
    let lint = text.find("npm run lint").unwrap();
    let begin = text.find("# specjutsu:begin").expect("block installed");
    assert!(begin > lint, "{text}");
    assert!(block(&text).unwrap().contains("sj hook git pre-commit"));
    init(&repo, &["--remove-agents", "git"]);
    assert_eq!(
        std::fs::read(repo.path().join(HOOK)).unwrap(),
        original.as_bytes()
    );
}

/// Every file under `dir` with its bytes, sorted by path.
fn snapshot(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                todo.push(p);
            } else {
                let bytes = std::fs::read(&p).unwrap();
                out.push((p, bytes));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn adapt_067_a_hooks_path_set_by_another_tool_is_left_alone() {
    let repo = repo();
    git(&repo, &["config", "core.hooksPath", ".husky"]);
    repo.write(".husky/pre-commit", "#!/bin/sh\nnpx lint-staged\n");
    let husky = snapshot(&repo.path().join(".husky"));
    let hooks = snapshot(&repo.path().join(".git/hooks"));
    let out = sj(&repo)
        .args(["init", "--agents", "git"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(out).unwrap();
    assert!(
        stdout.lines().any(|l| l
            == "git: core.hooksPath is .husky; add \"sj hook git pre-commit\" to its pre-commit hook"),
        "{stdout}"
    );
    assert_eq!(snapshot(&repo.path().join(".husky")), husky);
    assert_eq!(snapshot(&repo.path().join(".git/hooks")), hooks);
    assert!(!repo.path().join(HOOK).exists());
}

#[test]
fn adapt_068_auto_never_installs_the_git_hook() {
    let repo = repo();
    std::fs::create_dir_all(repo.path().join(".claude")).unwrap();
    init(&repo, &["--agents", "auto"]);
    assert!(
        repo.path().join(".claude/settings.json").exists(),
        "auto should have installed the claude adapter"
    );
    assert!(!repo.path().join(HOOK).exists());
    // Contrast: the hook can be installed here, so auto chose not to.
    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(
        block(&text).unwrap().contains("sj hook git pre-commit"),
        "{text}"
    );
}

const BLOCKED: &str =
    "specjutsu: src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)";
const BYPASS: &str = "specjutsu: to commit anyway, git commit --no-verify";

/// A guided cargo package with `src/auth.rs` and `tests/auth.rs` committed, then an
/// uncommitted change whose active task names AUTH-005 with no red record, and both files
/// modified but not staged.
fn gated() -> Repo {
    let repo = repo();
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"guided\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write("src/auth.rs", "pub fn auth() {}\n");
    repo.write("tests/auth.rs", "#[test]\nfn auth_005() {}\n");
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "base",
        ],
    );
    repo.write("specjutsu/specs/.gitkeep", "");
    repo.write(
        "specjutsu/changes/add-oauth-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Tokens\nThe system SHALL refresh tokens.\n\n\
         #### Scenario: AUTH-005 Refresh\n- **WHEN** a token expires\n- **THEN** it is refreshed\n",
    );
    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        "- [ ] 2.1 Refresh tokens (AUTH-005)\n",
    );
    repo.write("src/auth.rs", "pub fn auth() -> u8 {\n    5\n}\n");
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_005() {\n    assert_eq!(1, 1);\n}\n",
    );
    repo
}

fn pre_commit(repo: &Repo) -> assert_cmd::assert::Assert {
    sj(repo).args(["hook", "git", "pre-commit"]).assert()
}

#[test]
fn adapt_069_a_staged_source_file_before_red_blocks_the_commit() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    let out = pre_commit(&repo).code(1).get_output().stderr.clone();
    let stderr = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = stderr.lines().collect();
    assert!(lines.contains(&BLOCKED), "{stderr}");
    assert_eq!(lines.last(), Some(&BYPASS), "{stderr}");
}

#[test]
fn adapt_070_only_staged_files_are_judged() {
    let repo = gated();
    git(&repo, &["add", "tests/auth.rs"]);
    pre_commit(&repo).code(0);
    // Contrast: the same unstaged src/auth.rs blocks once it is staged, so the 0 came from
    // judging only what the commit contains.
    git(&repo, &["add", "src/auth.rs"]);
    let out = pre_commit(&repo).code(1).get_output().stderr.clone();
    let stderr = String::from_utf8(out).unwrap();
    assert!(stderr.lines().any(|l| l == BLOCKED), "{stderr}");
}
