//! The opt-in git pre-commit hook from specjutsu/changes/git-pre-commit-hook.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const CONFIG: &str = "schema = 1\nmode = \"guided\"\n";
const HOOK: &str = ".git/hooks/pre-commit";

fn repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write("specjutsu.toml", CONFIG);
    repo
}

fn init(repo: &Repo, args: &[&str]) {
    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .arg("init")
        .args(args)
        .assert()
        .success();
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
