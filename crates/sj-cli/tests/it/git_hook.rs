//! The opt-in git hook: installed as `commit-msg`, and the checks `sj hook git` runs.

use crate::support;

use assert_cmd::cargo::CommandCargoExt;
use assert_cmd::Command;
use support::Repo;

const CONFIG: &str = "schema = 1\nmode = \"guided\"\n";
const HOOK: &str = ".git/hooks/commit-msg";
/// The command the installed block runs.
const RUNS: &str = "sj hook git commit-msg \"$1\"";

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
    assert!(b.contains(RUNS), "{text}");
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
    let original = "#!/bin/sh\nnpm run commitlint\n";
    repo.write(HOOK, original);
    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(text.starts_with(original), "{text}");
    let lint = text.find("npm run commitlint").unwrap();
    let begin = text.find("# specjutsu:begin").expect("block installed");
    assert!(begin > lint, "{text}");
    assert!(block(&text).unwrap().contains(RUNS));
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

const HOOKS_PATH_NOTICE: &str =
    "git: core.hooksPath is .husky; add 'sj hook git commit-msg \"$1\"' to its commit-msg hook";

#[test]
fn adapt_067_a_hooks_path_set_by_another_tool_is_left_alone() {
    let repo = repo();
    git(&repo, &["config", "core.hooksPath", ".husky"]);
    repo.write(".husky/commit-msg", "#!/bin/sh\nnpx commitlint\n");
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
    assert!(stdout.lines().any(|l| l == HOOKS_PATH_NOTICE), "{stdout}");
    assert_eq!(snapshot(&repo.path().join(".husky")), husky);
    assert_eq!(snapshot(&repo.path().join(".git/hooks")), hooks);
    assert!(!repo.path().join(HOOK).exists());
}

const FOREIGN: &str =
    "git: .git/hooks/commit-msg would not run an appended block; add 'sj hook git commit-msg \"$1\"' to it";

/// What `sj init --agents git` does over a hook holding `original`: its exit code, its
/// stdout, and the hook's bytes after.
struct OverHook {
    code: Option<i32>,
    stdout: String,
    after: Vec<u8>,
}

fn init_over_hook(original: &str) -> OverHook {
    let repo = repo();
    repo.write(HOOK, original);
    let out = sj(&repo)
        .args(["init", "--agents", "git"])
        .output()
        .unwrap();
    OverHook {
        code: out.status.code(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        after: std::fs::read(repo.path().join(HOOK)).unwrap(),
    }
}

#[test]
fn adapt_075_a_python_hook_is_left_alone() {
    let original = "#!/usr/bin/env python3\nprint('lint')\n";
    let r = init_over_hook(original);
    assert_eq!(r.code, Some(0), "{}", r.stdout);
    assert!(r.stdout.lines().any(|l| l == FOREIGN), "{}", r.stdout);
    assert!(!r.stdout.contains("adapters up to date"), "{}", r.stdout);
    assert_eq!(r.after, original.as_bytes());
}

#[test]
fn adapt_075_a_hook_that_execs_is_left_alone() {
    let original = "#!/bin/sh\nexec npx commitlint\n";
    let r = init_over_hook(original);
    assert_eq!(r.code, Some(0), "{}", r.stdout);
    assert!(r.stdout.lines().any(|l| l == FOREIGN), "{}", r.stdout);
    assert!(!r.stdout.contains("adapters up to date"), "{}", r.stdout);
    assert_eq!(r.after, original.as_bytes());
}

#[test]
fn adapt_075_a_plain_sh_hook_still_gets_the_block() {
    let repo = repo();
    repo.write(HOOK, "#!/bin/sh\nnpm run commitlint\n");
    let out = sj(&repo)
        .args(["init", "--agents", "git"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(out).unwrap();
    assert!(!stdout.contains(FOREIGN), "{stdout}");
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(block(&text).is_some(), "{text}");
}

/// stdout of `sj <args>` in `repo`, asserting exit 0.
fn stdout_of(repo: &Repo, args: &[&str]) -> String {
    let out = sj(repo)
        .args(args)
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

// spec: ADAPT-075
#[test]
fn adapt_075_an_exec_after_the_block_still_lets_update_refresh_it() {
    let repo = repo();
    let user = "#!/bin/sh\nnpm run commitlint\n\n";
    let tail = "exec npx commitlint\n";
    repo.write(
        HOOK,
        &format!("{user}# specjutsu:begin\nstale\n# specjutsu:end\n{tail}"),
    );
    let stdout = stdout_of(&repo, &["update"]);
    assert!(!stdout.contains(FOREIGN), "{stdout}");
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(text.starts_with(user), "{text}");
    assert!(text.ends_with(tail), "{text}");
    assert!(block(&text).unwrap().contains(RUNS), "{text}");
}

// spec: ADAPT-075
#[test]
fn adapt_075_update_prints_the_notice_when_exec_is_added_above_the_block() {
    let repo = repo();
    repo.write(HOOK, "#!/bin/sh\nnpm run commitlint\n");
    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    let edited = text.replace("npm run commitlint\n", "exec npx commitlint\n");
    repo.write(HOOK, &edited);
    for args in [&["update"][..], &["update", "--dry-run"][..]] {
        let stdout = stdout_of(&repo, args);
        assert!(stdout.lines().any(|l| l == FOREIGN), "{args:?}: {stdout}");
        assert!(
            !stdout.contains("adapters up to date"),
            "{args:?}: {stdout}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(repo.path().join(HOOK)).unwrap(),
        edited
    );
}

// spec: ADAPT-075
#[test]
fn adapt_075_update_prints_the_notice_when_hooks_path_is_set_later() {
    let repo = repo();
    init(&repo, &["--agents", "git"]);
    git(&repo, &["config", "core.hooksPath", ".husky"]);
    let notice = HOOKS_PATH_NOTICE;
    for args in [&["update"][..], &["update", "--dry-run"][..]] {
        let stdout = stdout_of(&repo, args);
        assert!(stdout.lines().any(|l| l == notice), "{args:?}: {stdout}");
        assert!(
            !stdout.contains("adapters up to date"),
            "{args:?}: {stdout}"
        );
    }
}

// spec: ADAPT-075
#[test]
fn adapt_075_a_line_starting_with_exit_but_not_the_command_gets_the_block() {
    let repo = repo();
    let original = "#!/bin/sh\nexitcode=0\nexit_hook() { :; }\n";
    repo.write(HOOK, original);
    let stdout = stdout_of(&repo, &["init", "--agents", "git"]);
    assert!(!stdout.contains(FOREIGN), "{stdout}");
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(text.starts_with(original), "{text}");
    assert!(block(&text).is_some(), "{text}");
}

#[test]
fn adapt_067_hooks_path_does_not_also_say_up_to_date() {
    let repo = repo();
    git(&repo, &["config", "core.hooksPath", ".husky"]);
    let out = sj(&repo)
        .args(["init", "--agents", "git"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(out).unwrap();
    assert!(!stdout.contains("adapters up to date"), "{stdout}");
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
    assert!(!repo.path().join(".git/hooks/commit-msg").exists());
    assert!(!repo.path().join(".git/hooks/pre-commit").exists());
    // Contrast: the hook can be installed here, so auto chose not to. Either hook name, as
    // the scenario is [keep] and must pass on base too.
    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(repo.path().join(".git/hooks/commit-msg"))
        .or_else(|_| std::fs::read_to_string(repo.path().join(".git/hooks/pre-commit")))
        .unwrap();
    assert!(
        block(&text).is_some_and(|b| b.contains("sj hook git")),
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

/// The `specjutsu: ...` lines of a blocked `sj hook git pre-commit` run from `dir`.
fn blocked_lines(repo: &Repo, dir: &std::path::Path, env: &[(&str, &std::path::Path)]) -> String {
    let mut cmd = sj(repo);
    cmd.current_dir(dir).args(["hook", "git", "pre-commit"]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.assert().code(1).get_output().stderr.clone();
    String::from_utf8(out).unwrap()
}

// spec: ADAPT-069
#[test]
fn adapt_069_the_repository_git_runs_the_hook_in_is_judged_not_claude_project_dir() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    let other = gated();
    let stderr = blocked_lines(&repo, repo.path(), &[("CLAUDE_PROJECT_DIR", other.path())]);
    assert!(stderr.lines().any(|l| l == BLOCKED), "{stderr}");
}

// spec: ADAPT-069
#[test]
fn adapt_069_a_run_from_a_subdirectory_judges_the_whole_repository() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    let stderr = blocked_lines(&repo, &repo.path().join("src"), &[]);
    assert!(stderr.lines().any(|l| l == BLOCKED), "{stderr}");
}

// spec: ADAPT-069
#[test]
fn adapt_069_a_staged_rename_judges_the_deleted_source_path() {
    let repo = gated();
    git(&repo, &["checkout", "--", "src/auth.rs"]);
    git(&repo, &["mv", "src/auth.rs", "lib.rs"]);
    let stderr = blocked_lines(&repo, repo.path(), &[]);
    assert!(stderr.lines().any(|l| l == BLOCKED), "{stderr}");
}

// spec: ADAPT-069
#[cfg(unix)]
#[test]
fn adapt_069_a_staged_type_change_is_judged() {
    let repo = gated();
    std::fs::remove_file(repo.path().join("src/auth.rs")).unwrap();
    // A link to nowhere: decide resolves links, and this one keeps the path src/auth.rs.
    std::os::unix::fs::symlink("gone.rs", repo.path().join("src/auth.rs")).unwrap();
    git(&repo, &["add", "src/auth.rs"]);
    let stderr = blocked_lines(&repo, repo.path(), &[]);
    assert!(stderr.lines().any(|l| l == BLOCKED), "{stderr}");
}

// spec: ADAPT-069
#[test]
fn adapt_069_the_pre_commit_check_leaves_no_edit_trace() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    blocked_lines(&repo, repo.path(), &[]);
    let trace = repo.path().join(".git/specjutsu/edits");
    assert!(
        !trace.exists(),
        "{}",
        std::fs::read_to_string(&trace).unwrap_or_default()
    );
    // Contrast: the agents' edit check on the same path does record it.
    sj(&repo)
        .args(["hook", "check-edit", "src/auth.rs"])
        .assert()
        .code(2);
    assert_eq!(std::fs::read_to_string(&trace).unwrap(), "src/auth.rs\n");
}

#[test]
fn adapt_071_advisory_mode_warns_and_lets_the_commit_through() {
    let repo = gated();
    let config = std::fs::read_to_string(repo.path().join("specjutsu.toml")).unwrap();
    assert!(config.contains("mode = \"guided\""), "{config}");
    repo.write(
        "specjutsu.toml",
        &config.replace("mode = \"guided\"", "mode = \"advisory\""),
    );
    git(&repo, &["add", "src/auth.rs"]);
    let out = pre_commit(&repo).code(0).get_output().stderr.clone();
    let stderr = String::from_utf8(out).unwrap();
    // Nothing is blocked, so there is no --no-verify line to follow it.
    assert_eq!(stderr.lines().collect::<Vec<_>>(), [BLOCKED], "{stderr}");
}

// spec: ADAPT-071
#[test]
fn adapt_071_guided_mode_prints_nothing_for_a_staged_file_no_task_gates() {
    let repo = gated();
    std::fs::remove_dir_all(repo.path().join("specjutsu/changes")).unwrap();
    git(&repo, &["add", "src/auth.rs"]);
    let out = pre_commit(&repo).code(0).get_output().stderr.clone();
    assert_eq!(String::from_utf8(out).unwrap(), "");
}

/// What `git <args>` prints in `repo`, trimmed.
fn git_out(repo: &Repo, args: &[&str]) -> String {
    let out = isolate(std::process::Command::new("git").current_dir(repo.path()))
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// The repository's git directory, as git reports it.
fn git_dir(repo: &Repo) -> std::path::PathBuf {
    repo.path().join(git_out(repo, &["rev-parse", "--git-dir"]))
}

#[test]
fn adapt_072_a_merge_in_progress_is_not_judged() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    // Contrast: without a merge in progress the same staged file blocks.
    pre_commit(&repo).code(1);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    std::fs::write(git_dir(&repo).join("MERGE_HEAD"), format!("{head}\n")).unwrap();
    let out = pre_commit(&repo).code(0).get_output().clone();
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
}

// spec: ADAPT-072
#[test]
fn adapt_072_cherry_picks_and_rebases_are_not_judged() {
    for marker in ["CHERRY_PICK_HEAD", "rebase-merge", "rebase-apply"] {
        let repo = gated();
        git(&repo, &["add", "src/auth.rs"]);
        pre_commit(&repo).code(1);
        let path = git_dir(&repo).join(marker);
        if marker.starts_with("rebase") {
            std::fs::create_dir(&path).unwrap();
        } else {
            let head = git_out(&repo, &["rev-parse", "HEAD"]);
            std::fs::write(&path, format!("{head}\n")).unwrap();
        }
        let out = pre_commit(&repo).code(0).get_output().clone();
        assert_eq!(String::from_utf8(out.stderr).unwrap(), "", "{marker}");
        assert_eq!(String::from_utf8(out.stdout).unwrap(), "", "{marker}");
    }
}

#[test]
fn adapt_120_a_revert_in_progress_is_not_judged() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    // Contrast: without a revert in progress the same staged file blocks.
    pre_commit(&repo).code(1);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    std::fs::write(git_dir(&repo).join("REVERT_HEAD"), format!("{head}\n")).unwrap();
    let out = pre_commit(&repo).code(0).get_output().clone();
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
}

// spec: ADAPT-073
#[test]
fn adapt_073_a_broken_config_lets_the_commit_through_with_a_warning() {
    let repo = gated();
    git(&repo, &["add", "src/auth.rs"]);
    // Contrast: with a valid config the same staged file blocks.
    pre_commit(&repo).code(1);
    repo.write("specjutsu.toml", "schema = = 1\n[[package\n");
    let out = pre_commit(&repo).code(0).get_output().stderr.clone();
    let stderr = String::from_utf8(out).unwrap();
    assert!(
        stderr
            .lines()
            .any(|l| l.starts_with("specjutsu: hook error:") && l.contains("specjutsu.toml")),
        "{stderr}"
    );
}

/// The absolute path of `git` on the test's own `PATH`, so a commit can run with a narrowed one.
fn git_bin() -> std::path::PathBuf {
    let path = std::env::var_os("PATH").unwrap();
    std::env::split_paths(&path)
        .map(|d| d.join("git"))
        .find(|p| p.is_file())
        .expect("git on PATH")
}

/// `git commit -qm auth` in `repo` with `PATH` set to `path`, through the installed hook.
fn commit_with_path(repo: &Repo, path: &std::ffi::OsStr) -> std::process::Output {
    isolate(std::process::Command::new(git_bin()).current_dir(repo.path()))
        .env("PATH", path)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "auth",
        ])
        .output()
        .unwrap()
}

/// `gated()` with the hook installed by `sj init --agents git` and `src/auth.rs` staged.
fn hooked() -> Repo {
    let repo = gated();
    init(&repo, &["--agents", "git"]);
    let hook = std::fs::read_to_string(git_dir(&repo).join("hooks/commit-msg")).unwrap();
    assert!(hook.contains(RUNS), "{hook}");
    git(&repo, &["add", "src/auth.rs"]);
    repo
}

// spec: ADAPT-073
#[cfg(unix)]
#[test]
fn adapt_073_the_installed_hook_lets_the_commit_through_when_sj_is_not_on_path() {
    let repo = hooked();
    let path = "/usr/bin:/bin";
    for dir in path.split(':') {
        assert!(
            !std::path::Path::new(dir).join("sj").exists(),
            "sj in {dir}"
        );
    }
    let before = git_out(&repo, &["rev-parse", "HEAD"]);
    let out = commit_with_path(&repo, path.as_ref());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{stderr}");
    assert_ne!(git_out(&repo, &["rev-parse", "HEAD"]), before);
    assert!(
        stderr
            .lines()
            .any(|l| l == "specjutsu: sj not on PATH; commit not checked"),
        "{stderr}"
    );
}

/// A directory holding an `sj` script that exits with `code`.
#[cfg(unix)]
fn shim(code: u8) -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let sj = dir.path().join("sj");
    std::fs::write(&sj, format!("#!/bin/sh\nexit {code}\n")).unwrap();
    std::fs::set_permissions(&sj, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

/// `PATH` with `dir` first.
fn path_with(dir: &std::path::Path) -> std::ffi::OsString {
    let rest = std::env::var_os("PATH").unwrap();
    std::env::join_paths(std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&rest)))
        .unwrap()
}

// spec: ADAPT-073
#[cfg(unix)]
#[test]
fn adapt_073_the_installed_hook_lets_the_commit_through_when_sj_crashes() {
    // Contrast: an `sj` that blocks (exit 1) stops the commit.
    let repo = hooked();
    let blocker = shim(1);
    let before = git_out(&repo, &["rev-parse", "HEAD"]);
    let out = commit_with_path(&repo, &path_with(blocker.path()));
    assert!(!out.status.success());
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), before);
    // A panic (101) or a usage error (2) is an internal error, not a verdict.
    for code in [101, 2] {
        let repo = hooked();
        let broken = shim(code);
        let before = git_out(&repo, &["rev-parse", "HEAD"]);
        let out = commit_with_path(&repo, &path_with(broken.path()));
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "exit {code}: {stderr}");
        assert_ne!(
            git_out(&repo, &["rev-parse", "HEAD"]),
            before,
            "exit {code}"
        );
        let warning = format!("specjutsu: sj hook failed ({code}); commit not checked");
        assert!(
            stderr.lines().any(|l| l == warning),
            "exit {code}: {stderr}"
        );
    }
}

// spec: ADAPT-073
#[cfg(unix)]
#[test]
fn adapt_073_a_crash_lets_the_commit_through_under_a_user_hook_with_set_e() {
    for (code, lands) in [(1, false), (101, true)] {
        let repo = gated();
        repo.write(HOOK, "#!/bin/sh\nset -e\n");
        // A user's hook that git runs is executable; init keeps its mode (ADAPT-076).
        std::fs::set_permissions(
            repo.path().join(HOOK),
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        init(&repo, &["--agents", "git"]);
        git(&repo, &["add", "src/auth.rs"]);
        let hook = std::fs::read_to_string(git_dir(&repo).join("hooks/commit-msg")).unwrap();
        assert!(hook.starts_with("#!/bin/sh\nset -e\n"), "{hook}");
        assert!(hook.contains(RUNS), "{hook}");
        let sj = shim(code);
        let before = git_out(&repo, &["rev-parse", "HEAD"]);
        let out = commit_with_path(&repo, &path_with(sj.path()));
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.success(), lands, "exit {code}: {stderr}");
        assert_eq!(
            git_out(&repo, &["rev-parse", "HEAD"]) != before,
            lands,
            "exit {code}"
        );
        if lands {
            let warning = format!("specjutsu: sj hook failed ({code}); commit not checked");
            assert!(
                stderr.lines().any(|l| l == warning),
                "exit {code}: {stderr}"
            );
        }
    }
}

#[test]
fn adapt_074_doctor_shows_the_git_hook_or_suggests_it() {
    const HINT: &str = "hint    back the agent hooks with a git pre-commit: sj init --agents git";
    let repo = repo();
    for dir in ["specjutsu/specs", "specjutsu/changes"] {
        std::fs::create_dir_all(repo.path().join(dir)).unwrap();
    }
    init(&repo, &["--agents", "claude"]);

    let first = sj(&repo).arg("doctor").assert().code(0);
    let out = String::from_utf8_lossy(&first.get_output().stdout).to_string();
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines.contains(&"claude: hook"), "{out}");
    assert!(!lines.contains(&"git: hook"), "{out}");
    assert_eq!(lines.iter().filter(|l| **l == HINT).count(), 1, "{out}");

    init(&repo, &["--agents", "git"]);
    let second = sj(&repo).arg("doctor").assert().code(0);
    let out = String::from_utf8_lossy(&second.get_output().stdout).to_string();
    let lines: Vec<&str> = out.lines().collect();
    let at = |want: &str| lines.iter().position(|l| *l == want);
    let claude = at("claude: hook").unwrap_or_else(|| panic!("{out}"));
    let git_line = at("git: hook").unwrap_or_else(|| panic!("{out}"));
    let first_hint = lines.iter().position(|l| l.starts_with("hint")).unwrap();
    assert!(claude < git_line && git_line < first_hint, "{out}");
    assert!(!out.contains("sj init --agents git"), "{out}");
}

/// `repo()` with the spec roots, so doctor has no problem of its own.
fn doctor_repo() -> Repo {
    let repo = repo();
    for dir in ["specjutsu/specs", "specjutsu/changes"] {
        std::fs::create_dir_all(repo.path().join(dir)).unwrap();
    }
    repo
}

fn doctor(repo: &Repo) -> String {
    let run = sj(repo).arg("doctor").assert().code(0);
    String::from_utf8_lossy(&run.get_output().stdout).to_string()
}

// spec: ADAPT-074
#[test]
fn adapt_074_doctor_under_hooks_path_shows_the_hooks_path_line_not_the_init_hint() {
    let repo = doctor_repo();
    init(&repo, &["--agents", "claude,git"]);
    git(&repo, &["config", "core.hooksPath", ".husky"]);

    let out = doctor(&repo);
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines.contains(&"claude: hook"), "{out}");
    assert!(!lines.contains(&"git: hook"), "{out}");
    let notice = format!("hint    {HOOKS_PATH_NOTICE}");
    assert_eq!(
        lines.iter().filter(|l| **l == notice.as_str()).count(),
        1,
        "{out}"
    );
    assert!(!out.contains("sj init --agents git"), "{out}");
}

// spec: ADAPT-074
#[test]
fn adapt_074_doctor_outside_a_git_repository_has_no_git_hint() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.write("specjutsu.toml", CONFIG);
    for dir in ["specjutsu/specs", "specjutsu/changes"] {
        std::fs::create_dir_all(repo.path().join(dir)).unwrap();
    }
    init(&repo, &["--agents", "claude"]);

    let out = doctor(&repo);
    assert!(out.lines().any(|l| l == "claude: hook"), "{out}");
    assert!(!out.contains("git"), "{out}");

    git(&repo, &["init", "-q", "-b", "main"]);
    let out = doctor(&repo);
    let hint = "hint    back the agent hooks with a git pre-commit: sj init --agents git";
    assert_eq!(out.lines().filter(|l| *l == hint).count(), 1, "{out}");
}

#[cfg(unix)]
#[test]
fn adapt_076_an_existing_hook_keeps_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    let repo = repo();
    let hook = repo.path().join(HOOK);
    repo.write(HOOK, "#!/bin/sh\nnpm run commitlint\n");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o644)).unwrap();
    let mode = || std::fs::metadata(&hook).unwrap().permissions().mode() & 0o777;

    init(&repo, &["--agents", "git"]);
    let text = std::fs::read_to_string(&hook).unwrap();
    assert!(block(&text).is_some(), "block not appended: {text}");
    assert_eq!(mode(), 0o644, "after init: {:o}", mode());

    init(&repo, &["--remove-agents", "git"]);
    assert!(hook.exists());
    assert_eq!(mode(), 0o644, "after remove: {:o}", mode());
}

/// A folder in no git repository, with `.claude/`: git looks no higher than its parent.
fn not_a_repo() -> (Repo, String) {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    std::fs::create_dir_all(repo.path().join(".claude")).unwrap();
    let parent = repo.path().canonicalize().unwrap();
    let ceiling = parent.parent().unwrap().display().to_string();
    (repo, ceiling)
}

// spec: ADAPT-077
#[test]
fn adapt_077_outside_a_git_repository_git_is_skipped() {
    let (repo, ceiling) = not_a_repo();
    let out = sj(&repo)
        .env("GIT_CEILING_DIRECTORIES", &ceiling)
        .args(["init", "--agents", "claude,git"])
        .assert()
        .code(0);
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout
            .lines()
            .any(|l| l == "git: not a git repository; skipped"),
        "{stdout}"
    );
    let settings = std::fs::read_to_string(repo.path().join(".claude/settings.json")).unwrap();
    assert!(settings.contains("sj hook claude"), "{settings}");
    assert!(!repo.path().join(".git").exists());
}

// spec: ADAPT-077
#[test]
fn adapt_077_removing_git_outside_a_git_repository_is_a_no_op() {
    let (repo, ceiling) = not_a_repo();
    let out = sj(&repo)
        .env("GIT_CEILING_DIRECTORIES", &ceiling)
        .args(["init", "--remove-agents", "git"])
        .assert()
        .code(0);
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert_eq!(stdout, "no adapter files to remove\n");
    assert!(!repo.path().join(".git").exists());
}

/// What `sj init` with `args` does in a repo with the block installed and no `git` on
/// `PATH`: its exit code, its stderr, and the hook's bytes before and after.
struct WithoutGit {
    code: Option<i32>,
    stderr: String,
    before: Vec<u8>,
    after: Vec<u8>,
}

fn init_without_git(args: &[&str]) -> WithoutGit {
    let repo = repo();
    init(&repo, &["--agents", "git"]);
    let before = std::fs::read(repo.path().join(HOOK)).unwrap();
    let out = sj(&repo)
        .env("PATH", "/nonexistent")
        .arg("init")
        .args(args)
        .output()
        .unwrap();
    WithoutGit {
        code: out.status.code(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        before,
        after: std::fs::read(repo.path().join(HOOK)).unwrap(),
    }
}

// spec: ADAPT-079
#[test]
fn adapt_079_init_exits_2_when_git_cannot_run() {
    let r = init_without_git(&["--agents", "git"]);
    assert_eq!(r.code, Some(2), "{}", r.stderr);
    assert!(r.stderr.contains("cannot run git"), "{}", r.stderr);
    assert_eq!(r.after, r.before);
}

// spec: ADAPT-079
#[test]
fn adapt_079_removal_exits_2_when_git_cannot_run() {
    let r = init_without_git(&["--remove-agents", "git"]);
    assert_eq!(r.code, Some(2), "{}", r.stderr);
    assert!(r.stderr.contains("cannot run git"), "{}", r.stderr);
    assert_eq!(r.after, r.before);
}

/// `gated()` with the project moved into `pkg/` of a repository that has no project file at
/// its top, and `pkg/src/auth.rs` staged.
fn gated_in_pkg() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    git(&repo, &["init", "-q", "-b", "main"]);
    repo.write(
        "pkg/specjutsu.toml",
        "schema = 1\nmode = \"guided\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write("pkg/src/auth.rs", "pub fn auth() {}\n");
    repo.write("pkg/tests/auth.rs", "#[test]\nfn auth_005() {}\n");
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
    repo.write("pkg/specjutsu/specs/.gitkeep", "");
    repo.write(
        "pkg/specjutsu/changes/add-oauth-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: Tokens\nThe system SHALL refresh tokens.\n\n\
         #### Scenario: AUTH-005 Refresh\n- **WHEN** a token expires\n- **THEN** it is refreshed\n",
    );
    repo.write(
        "pkg/specjutsu/changes/add-oauth-login/tasks.md",
        "- [ ] 2.1 Refresh tokens (AUTH-005)\n",
    );
    repo.write("pkg/src/auth.rs", "pub fn auth() -> u8 {\n    5\n}\n");
    git(&repo, &["add", "pkg/src/auth.rs"]);
    repo
}

#[test]
fn adapt_078_a_project_in_a_subfolder_is_judged() {
    let repo = gated_in_pkg();
    assert!(!repo.path().join("specjutsu.toml").exists());
    let out = pre_commit(&repo).code(1).get_output().stderr.clone();
    let stderr = String::from_utf8(out).unwrap();
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [
            "specjutsu: pkg/src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)",
            BYPASS,
        ],
        "{stderr}"
    );
}

const BLOCKED_006: &str =
    "specjutsu: src/auth.rs: write a failing test for AUTH-006 first (sj test AUTH-006)";

/// `gated()` with a second task naming AUTH-006, red runs recorded for exactly `red`, and
/// `src/auth.rs` modified but not staged. The active task names AUTH-005.
fn two_tasks(mode: &str, red: &[&str], keep_006: bool) -> Repo {
    let repo = gated();
    let config = std::fs::read_to_string(repo.path().join("specjutsu.toml")).unwrap();
    repo.write(
        "specjutsu.toml",
        &config.replace("mode = \"guided\"", &format!("mode = \"{mode}\"")),
    );
    let marker = if keep_006 { " [keep]" } else { "" };
    repo.write(
        "specjutsu/changes/add-oauth-login/specs/auth/spec.md",
        &format!(
            "## ADDED Requirements\n\n### Requirement: Tokens\nThe system SHALL refresh tokens.\n\n\
             #### Scenario: AUTH-005 Refresh\n- **WHEN** a token expires\n- **THEN** it is refreshed\n\n\
             #### Scenario: AUTH-006{marker} Revoke\n- **WHEN** a token is revoked\n- **THEN** it is refused\n"
        ),
    );
    repo.write(
        "specjutsu/changes/add-oauth-login/tasks.md",
        "- [ ] 2.1 Refresh tokens (AUTH-005)\n- [ ] 2.2 Revoke tokens (AUTH-006)\n",
    );
    let runs: String = red
        .iter()
        .map(|id| {
            format!(
                "{{\"v\":1,\"run\":\"r\",\"ts\":1,\"tree\":\"t\",\"test\":\"auth.rs::{id}\",\"ids\":[\"{id}\"],\"result\":\"failed\"}}\n"
            )
        })
        .collect();
    if !runs.is_empty() {
        repo.write(".specjutsu/ledger/runs.jsonl", &runs);
    }
    repo
}

/// `sj hook git commit-msg` on a message file holding `message`, as git runs it.
fn commit_msg(repo: &Repo, message: &str) -> assert_cmd::assert::Assert {
    repo.write(".git/COMMIT_EDITMSG", &format!("{message}\n"));
    sj(repo)
        .args(["hook", "git", "commit-msg", ".git/COMMIT_EDITMSG"])
        .assert()
}

/// Exit code, stdout and stderr of a finished run.
fn outcome(run: assert_cmd::assert::Assert) -> (Option<i32>, String, String) {
    let out = run.get_output();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn silent_pass() -> (Option<i32>, String, String) {
    (Some(0), String::new(), String::new())
}

#[test]
fn adapt_089_a_named_scenario_with_no_red_run_is_refused() {
    let repo = two_tasks("guided", &["AUTH-005"], false);
    git(&repo, &["add", "src/auth.rs"]);
    let run = commit_msg(&repo, "feat(AUTH-006): green").code(1);
    let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [BLOCKED_006, BYPASS],
        "{stderr}"
    );
}

#[test]
fn adapt_090_a_later_tasks_commit_passes_on_its_own_red_run() {
    let repo = two_tasks("guided", &["AUTH-006"], false);
    git(&repo, &["add", "src/auth.rs"]);
    assert_eq!(
        outcome(commit_msg(&repo, "feat(AUTH-006): green")),
        silent_pass()
    );
}

#[test]
fn adapt_091_a_fix_is_judged_like_a_feat() {
    let repo = two_tasks("guided", &["AUTH-005"], false);
    git(&repo, &["add", "src/auth.rs"]);
    let run = commit_msg(&repo, "fix(AUTH-006): refresh twice").code(1);
    let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert!(stderr.lines().any(|l| l == BLOCKED_006), "{stderr}");
}

#[test]
fn adapt_095_a_commit_with_no_staged_source_file_passes() {
    let repo = two_tasks("guided", &[], false);
    repo.write("README.md", "# auth\n");
    git(&repo, &["add", "README.md"]);
    assert_eq!(
        outcome(commit_msg(&repo, "feat(AUTH-006): document refresh")),
        silent_pass()
    );
}

#[test]
fn adapt_096_a_keep_scenario_needs_no_red_run() {
    let repo = two_tasks("guided", &[], true);
    git(&repo, &["add", "src/auth.rs"]);
    assert_eq!(
        outcome(commit_msg(&repo, "feat(AUTH-006): move")),
        silent_pass()
    );
}

#[test]
fn adapt_099_advisory_mode_warns_and_lets_the_commit_through() {
    let repo = two_tasks("advisory", &["AUTH-005"], false);
    git(&repo, &["add", "src/auth.rs"]);
    let run = commit_msg(&repo, "feat(AUTH-006): green").code(0);
    let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [BLOCKED_006],
        "{stderr}"
    );
}

#[test]
fn adapt_100_an_unreadable_message_file_never_blocks() {
    let repo = two_tasks("guided", &["AUTH-005"], false);
    git(&repo, &["add", "src/auth.rs"]);
    assert!(!repo.path().join("missing.txt").exists());
    let run = sj(&repo)
        .args(["hook", "git", "commit-msg", "missing.txt"])
        .assert()
        .code(0);
    let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert!(
        stderr
            .lines()
            .any(|l| l.starts_with("specjutsu: hook error:") && l.contains("missing.txt")),
        "{stderr}"
    );
}

#[test]
fn adapt_092_every_scenario_in_a_range_or_list_is_needed() {
    let repo = two_tasks("guided", &["AUTH-005", "AUTH-007"], false);
    let spec = "specjutsu/changes/add-oauth-login/specs/auth/spec.md";
    let text = std::fs::read_to_string(repo.path().join(spec)).unwrap();
    repo.write(
        spec,
        &format!(
            "{text}\n#### Scenario: AUTH-007 Expire\n- **WHEN** a token is old\n- **THEN** it expires\n"
        ),
    );
    git(&repo, &["add", "src/auth.rs"]);
    let run = commit_msg(&repo, "feat(AUTH-005..007): green").code(1);
    let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        [BLOCKED_006, BYPASS],
        "{stderr}"
    );
    commit_msg(&repo, "feat(AUTH-005, AUTH-007): green").code(0);
}

#[test]
fn adapt_093_a_scope_that_is_not_scenario_ids_gets_the_active_task_check() {
    let repo = two_tasks("guided", &[], false);
    git(&repo, &["add", "src/auth.rs"]);
    for message in ["feat(cli): flag", "fix(UTF-8): decode", "chore: tidy"] {
        let run = commit_msg(&repo, message).code(1);
        let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
        assert_eq!(
            stderr.lines().collect::<Vec<_>>(),
            [
                "specjutsu: src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)",
                BYPASS,
            ],
            "{message}: {stderr}"
        );
    }
}

#[test]
fn adapt_094_an_id_no_scenario_has_is_refused() {
    let repo = two_tasks("guided", &["AUTH-005"], false);
    git(&repo, &["add", "src/auth.rs"]);
    let run = commit_msg(&repo, "feat(AUTH-999): green").code(1);
    let stderr = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert!(
        stderr
            .lines()
            .any(|l| l == "specjutsu: src/auth.rs: no scenario AUTH-999"),
        "{stderr}"
    );
}

#[test]
fn adapt_098_the_subject_is_read_past_comments_and_autosquash_prefixes() {
    let repo = two_tasks("guided", &["AUTH-006"], false);
    git(&repo, &["add", "src/auth.rs"]);
    assert_eq!(
        outcome(commit_msg(
            &repo,
            "# comment\n\nfixup! feat(AUTH-006): green"
        )),
        silent_pass()
    );
}

// spec: ADAPT-097
#[cfg(unix)]
#[test]
fn adapt_097_a_clean_merge_is_not_refused() {
    let repo = gated();
    let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = |message: &str| git(&repo, &[&id[..], &["commit", "-qm", message]].concat());
    git(&repo, &["checkout", "--", "src/auth.rs", "tests/auth.rs"]);
    git(&repo, &["checkout", "-q", "-b", "side"]);
    repo.write("src/auth.rs", "pub fn auth() -> u8 {\n    5\n}\n");
    git(&repo, &["add", "src/auth.rs"]);
    commit("side");
    git(&repo, &["checkout", "-q", "main"]);
    let main = git_out(&repo, &["rev-parse", "HEAD"]);
    let side = git_out(&repo, &["rev-parse", "side"]);

    init(&repo, &["--agents", "git"]);
    let hook = std::fs::read_to_string(repo.path().join(".git/hooks/commit-msg"))
        .expect(".git/hooks/commit-msg is installed");
    assert!(block(&hook).is_some_and(|b| b.contains(RUNS)), "{hook}");

    // The hook finds this build's `sj`.
    let bin = assert_cmd::cargo::cargo_bin("sj");
    let out = isolate(std::process::Command::new(git_bin()).current_dir(repo.path()))
        .env("PATH", path_with(bin.parent().unwrap()))
        .env_remove("CLAUDE_PROJECT_DIR")
        .args(id)
        .args(["merge", "--no-ff", "-m", "merge side", "side"])
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains("commit not checked"), "{stderr}");
    assert_eq!(
        git_out(&repo, &["log", "-1", "--format=%P"]),
        format!("{main} {side}")
    );
}

const OLD_HOOK: &str = ".git/hooks/pre-commit";
/// The block as earlier versions installed it, in `pre-commit`.
const OLD_BLOCK: &str = "# specjutsu:begin
if command -v sj >/dev/null 2>&1; then
  specjutsu_status=0
  sj hook git pre-commit || specjutsu_status=$?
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

/// Run `args` over a `pre-commit` holding `user` and the old block, and assert the block
/// moved to `commit-msg` and `pre-commit` is `user` again, byte for byte.
/// Run `args` over an old install: what is left in `pre-commit`, and whether `commit-msg`
/// now holds the block.
fn move_the_block(args: &[&str]) -> (String, bool) {
    let repo = repo();
    let user = "#!/bin/sh\nnpm run lint\n";
    repo.write(OLD_HOOK, &format!("{user}\n{OLD_BLOCK}"));
    assert!(!repo.path().join(HOOK).exists());
    let stdout = stdout_of(&repo, args);
    let left = std::fs::read_to_string(repo.path().join(OLD_HOOK)).unwrap();
    let text = std::fs::read_to_string(repo.path().join(HOOK))
        .unwrap_or_else(|e| panic!("{args:?}: no commit-msg ({e}): {stdout}"));
    (left, block(&text).is_some_and(|b| b.contains(RUNS)))
}

// spec: ADAPT-101
#[test]
fn adapt_101_update_moves_an_installed_pre_commit_block() {
    assert_eq!(
        move_the_block(&["update"]),
        ("#!/bin/sh\nnpm run lint\n".to_string(), true)
    );
}

// spec: ADAPT-101
#[test]
fn adapt_101_init_moves_an_installed_pre_commit_block() {
    assert_eq!(
        move_the_block(&["init", "--agents", "git"]),
        ("#!/bin/sh\nnpm run lint\n".to_string(), true)
    );
}

// spec: ADAPT-101
#[test]
fn adapt_101_a_pre_commit_left_with_only_the_shebang_is_deleted() {
    let repo = repo();
    repo.write(OLD_HOOK, &format!("#!/bin/sh\n\n{OLD_BLOCK}"));
    stdout_of(&repo, &["update"]);
    assert!(!repo.path().join(OLD_HOOK).exists());
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    assert!(block(&text).is_some_and(|b| b.contains(RUNS)), "{text}");
}

// spec: ADAPT-101
#[test]
fn adapt_101_remove_agents_removes_the_block_from_pre_commit_and_commit_msg() {
    let repo = repo();
    let lint = "#!/bin/sh\nnpm run lint\n";
    let commitlint = "#!/bin/sh\nnpm run commitlint\n";
    repo.write(OLD_HOOK, &format!("{lint}\n{OLD_BLOCK}"));
    repo.write(
        HOOK,
        &format!("{commitlint}\n# specjutsu:begin\n{RUNS}\n# specjutsu:end\n"),
    );
    init(&repo, &["--remove-agents", "git"]);
    assert_eq!(
        std::fs::read_to_string(repo.path().join(HOOK)).unwrap(),
        commitlint
    );
    assert_eq!(
        std::fs::read_to_string(repo.path().join(OLD_HOOK)).unwrap(),
        lint
    );
}

/// A `pre-commit` of the user's that is not UTF-8 (a Latin-1 comment) and never held the block.
const LATIN1_HOOK: &[u8] = b"#!/bin/sh\n# v\xe9rifie le code\nnpm run lint\n";

/// Run `args` beside a `pre-commit` that is not UTF-8, over `commit_msg` if given, and assert
/// the current block is in `commit-msg` and `pre-commit` is byte for byte unchanged.
fn install_beside_a_non_utf8_pre_commit(
    args: &[&str],
    commit_msg: Option<&str>,
) -> (bool, Vec<u8>) {
    let repo = repo();
    std::fs::write(repo.path().join(OLD_HOOK), LATIN1_HOOK).unwrap();
    if let Some(text) = commit_msg {
        repo.write(HOOK, text);
    }
    let out = sj(&repo).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(repo.path().join(HOOK)).unwrap();
    (
        block(&text).is_some_and(|b| b.contains(RUNS) && b.contains("commit not checked")),
        std::fs::read(repo.path().join(OLD_HOOK)).unwrap(),
    )
}

// spec: ADAPT-101
#[test]
fn adapt_101_update_leaves_a_non_utf8_pre_commit_alone() {
    let stale = format!("#!/bin/sh\n\n# specjutsu:begin\n{RUNS}\n# specjutsu:end\n");
    assert_eq!(
        install_beside_a_non_utf8_pre_commit(&["update"], Some(&stale)),
        (true, LATIN1_HOOK.to_vec())
    );
}

// spec: ADAPT-101
#[test]
fn adapt_101_init_leaves_a_non_utf8_pre_commit_alone() {
    assert_eq!(
        install_beside_a_non_utf8_pre_commit(&["init", "--agents", "git"], None),
        (true, LATIN1_HOOK.to_vec())
    );
}

// spec: ADAPT-101
#[test]
fn adapt_101_remove_agents_leaves_a_non_utf8_pre_commit_alone() {
    let repo = repo();
    let commitlint = "#!/bin/sh\nnpm run commitlint\n";
    std::fs::write(repo.path().join(OLD_HOOK), LATIN1_HOOK).unwrap();
    repo.write(
        HOOK,
        &format!("{commitlint}\n# specjutsu:begin\n{RUNS}\n# specjutsu:end\n"),
    );
    init(&repo, &["--remove-agents", "git"]);
    assert_eq!(
        std::fs::read_to_string(repo.path().join(HOOK)).unwrap(),
        commitlint
    );
    assert_eq!(
        std::fs::read(repo.path().join(OLD_HOOK)).unwrap(),
        LATIN1_HOOK
    );
}

// spec: ADAPT-102
#[test]
fn adapt_102_a_block_that_cannot_move_stays() {
    let repo = repo();
    let old = format!("#!/bin/sh\nnpm run lint\n\n{OLD_BLOCK}");
    let python = "#!/usr/bin/env python3\nprint('lint')\n";
    repo.write(OLD_HOOK, &old);
    repo.write(HOOK, python);
    for args in [&["update"][..], &["init", "--agents", "git"][..]] {
        let stdout = stdout_of(&repo, args);
        assert!(stdout.lines().any(|l| l == FOREIGN), "{args:?}: {stdout}");
        assert_eq!(
            std::fs::read_to_string(repo.path().join(OLD_HOOK)).unwrap(),
            old,
            "{args:?}"
        );
        assert_eq!(
            std::fs::read_to_string(repo.path().join(HOOK)).unwrap(),
            python,
            "{args:?}"
        );
    }
    // The block that stayed can still be uninstalled.
    init(&repo, &["--remove-agents", "git"]);
    assert_eq!(
        std::fs::read_to_string(repo.path().join(OLD_HOOK)).unwrap(),
        "#!/bin/sh\nnpm run lint\n"
    );
    assert_eq!(
        std::fs::read_to_string(repo.path().join(HOOK)).unwrap(),
        python
    );
}

/// A `pre-commit` of the user's that still holds the block an earlier version installed.
fn old_hook() -> String {
    format!("#!/bin/sh\nnpm run lint\n\n{OLD_BLOCK}")
}

#[cfg(unix)]
fn chmod(path: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
fn mode_of(path: &std::path::Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

// spec: ADAPT-103
#[cfg(unix)]
#[test]
fn adapt_103_a_block_does_not_move_into_a_hook_git_would_not_run() {
    let repo = repo();
    let (pre, msg) = (repo.path().join(OLD_HOOK), repo.path().join(HOOK));
    repo.write(OLD_HOOK, &old_hook());
    chmod(&pre, 0o755);
    repo.write(HOOK, "#!/bin/sh\n");
    chmod(&msg, 0o644);
    let out = sj(&repo).arg("update").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        std::fs::read_to_string(&pre).ok(),
        Some(old_hook()),
        "{stdout}"
    );
    assert_eq!(mode_of(&pre), 0o755);
    assert_eq!(std::fs::read_to_string(&msg).unwrap(), "#!/bin/sh\n");
    assert_eq!(mode_of(&msg), 0o644);
    let notice =
        "git: .git/hooks/commit-msg is not executable; make it executable and run sj update";
    assert!(stdout.lines().any(|l| l == notice), "{stdout}");
    assert_eq!(out.status.code(), Some(0));
}

// spec: ADAPT-104
#[cfg(unix)]
#[test]
fn adapt_104_a_block_does_not_move_into_its_own_file() {
    let repo = repo();
    let (pre, msg) = (repo.path().join(OLD_HOOK), repo.path().join(HOOK));
    repo.write(OLD_HOOK, &old_hook());
    chmod(&pre, 0o755);
    std::os::unix::fs::symlink("pre-commit", &msg).unwrap();
    let out = sj(&repo).arg("update").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        std::fs::read_link(&msg).ok(),
        Some(std::path::PathBuf::from("pre-commit")),
        "{stdout}"
    );
    assert!(std::fs::symlink_metadata(&pre).unwrap().is_file());
    assert_eq!(
        std::fs::read_to_string(&pre).unwrap(),
        old_hook(),
        "{stdout}"
    );
    assert_eq!(mode_of(&pre), 0o755);
    let notice = "git: .git/hooks/commit-msg and .git/hooks/pre-commit are the same file; give commit-msg its own file and run sj update";
    assert!(stdout.lines().any(|l| l == notice), "{stdout}");
    assert_eq!(out.status.code(), Some(0));
}

// spec: ADAPT-105
#[test]
fn adapt_105_a_commit_msg_that_is_not_text_is_left_alone() {
    let repo = repo();
    let (pre, msg) = (repo.path().join(OLD_HOOK), repo.path().join(HOOK));
    repo.write(OLD_HOOK, &old_hook());
    std::fs::write(&msg, LATIN1_HOOK).unwrap();
    // Executable, so that being non-text is the only reason to leave it.
    #[cfg(unix)]
    chmod(&msg, 0o755);
    let out = sj(&repo).arg("update").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "update: {stdout}{stderr}");
    let notice = "git: .git/hooks/commit-msg would not run an appended block; add 'sj hook git commit-msg \"$1\"' to it";
    assert!(stdout.lines().any(|l| l == notice), "{stdout}");
    assert_eq!(std::fs::read_to_string(&pre).unwrap(), old_hook());
    assert_eq!(std::fs::read(&msg).unwrap(), LATIN1_HOOK);

    let out = sj(&repo)
        .args(["init", "--remove-agents", "git"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "remove: {stderr}");
    assert_eq!(
        std::fs::read_to_string(&pre).unwrap(),
        "#!/bin/sh\nnpm run lint\n"
    );
    assert_eq!(std::fs::read(&msg).unwrap(), LATIN1_HOOK);
}
