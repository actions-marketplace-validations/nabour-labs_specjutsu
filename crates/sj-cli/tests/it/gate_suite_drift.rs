//! GATE-173..175 (specjutsu/changes/suite-replay-tests): the gate's test-drift replay on a
//! vitest suite whose dependencies need `setup`.
//!
//! A fake `pnpm` on PATH stands in for vitest (Unix only). Its vitest run fails without a
//! report unless `pnpm install` ran in the package first, crashes after writing a report that
//! does not name the test when `src/auth.ts` holds a `crash` marker, and otherwise passes the
//! AUTH-004 test only when `src/auth.ts` holds the fix (`rejectExpired`).

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const BASE_SPEC: &str =
    "## Requirements\n\n### Requirement: Auth\nThe system SHALL authenticate.\n\n\
    #### Scenario: AUTH-001 Accepts a valid token\n- **WHEN** x\n- **THEN** y\n";

const AUTH_004: &str =
    "\n#### Scenario: AUTH-004 Rejects an expired token\n- **WHEN** x\n- **THEN** y\n";

const CONFIG: &str = r#"schema = 1

[[package]]
path = "apps/api"
sources = ["apps/api/src/**"]

[[package.suite]]
runner = "vitest"
tests = ["apps/api/src/**/*.test.ts"]
setup = "pnpm install --frozen-lockfile"
"#;

const BUGGY: &str = "export const check = (t) => true\n";
const FIXED: &str = "export const check = (t) => rejectExpired(t)\n";
const COMMENTED: &str =
    "// expired tokens are rejected\nexport const check = (t) => rejectExpired(t)\n";
const CRASHING: &str = "export const check = (t) => rejectExpired(crash(t))\n";

const TEST: &str = "import { check } from './auth'\n\
    it(\"AUTH-004 rejects expired token\", () => { expect(check('old')).toBe(false) })\n";
const WEAKENED_TEST: &str = "import { check } from './auth'\n\
    it(\"AUTH-004 rejects expired token\", () => { expect(check('old')).toBe(true) })\n";

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// A repo on `feature` (off `main`) with `test(AUTH-004): red` adding the scenario and its
/// vitest test over buggy code, then `feat(AUTH-004): green` fixing `src/auth.ts`.
fn repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    let r = repo.path();
    write(r, "specjutsu.toml", CONFIG);
    write(r, ".gitignore", "node_modules/\n");
    write(r, "pnpm-lock.yaml", "");
    write(r, "openspec/specs/auth/spec.md", BASE_SPEC);
    write(r, "apps/api/src/auth.ts", BUGGY);
    // The head checkout has its dependencies; a base or replay worktree only gets them from
    // `setup`.
    write(r, "apps/api/node_modules/.installed", "");
    repo.commit("base");
    repo.branch("feature");
    write(
        r,
        "openspec/specs/auth/spec.md",
        &format!("{BASE_SPEC}{AUTH_004}"),
    );
    write(r, "apps/api/src/auth.test.ts", TEST);
    repo.commit("test(AUTH-004): red");
    write(r, "apps/api/src/auth.ts", FIXED);
    repo.commit("feat(AUTH-004): green");
    repo
}

#[cfg(unix)]
fn fake_bin(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let pnpm = r#"#!/bin/sh
if [ "$1" = install ]; then
  mkdir -p node_modules && touch node_modules/.installed
  exit 0
fi
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
[ -f node_modules/.installed ] || { echo "Error: Cannot find module 'vitest'" >&2; exit 1; }
[ -f src/auth.test.ts ] || { echo "No test files found" >&2; exit 1; }
if grep -q crash src/auth.ts; then
  printf '<testsuites><testsuite name="vitest"><testcase classname="src/other.test.ts" name="other"/></testsuite></testsuites>' > "$out"
  echo "Segmentation fault" >&2
  exit 139
fi
case_='<testcase classname="src/auth.test.ts" name="AUTH-004 rejects expired token"'
if grep -q rejectExpired src/auth.ts; then
  body="$case_/>"
  code=0
else
  body="$case_><failure message=\"assertion failed\"/></testcase>"
  code=1
fi
printf '<testsuites><testsuite name="vitest">%s</testsuite></testsuites>' "$body" > "$out"
exit $code
"#;
    let p = dir.join("pnpm");
    std::fs::write(&p, pnpm).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Runs `sj gate --base main` with the fake `pnpm` first on PATH.
#[cfg(unix)]
fn gate(repo: &Repo) -> (Option<i32>, String) {
    let bin = tempfile::tempdir().unwrap();
    fake_bin(bin.path());
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--root"])
        .arg(repo.path())
        .env("PATH", path)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

#[cfg(unix)]
#[test]
fn gate_173_a_vitest_test_that_still_passes_on_head_passes_the_gate() {
    let repo = repo();
    // The replay only runs once a later commit touches the test file (GATE-156), so this
    // commit adds a comment line to both files and leaves every assertion and the fix.
    write(repo.path(), "apps/api/src/auth.ts", COMMENTED);
    write(
        repo.path(),
        "apps/api/src/auth.test.ts",
        &format!("// expired tokens\n{TEST}"),
    );
    repo.commit("docs: comment auth and its test");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("gate: pass"), "{out}");
    assert!(!out.contains("test-weakened"), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_174_a_vitest_test_weakened_after_its_red_commit_fails_the_gate() {
    let repo = repo();
    write(repo.path(), "apps/api/src/auth.ts", BUGGY);
    write(repo.path(), "apps/api/src/auth.test.ts", WEAKENED_TEST);
    repo.commit("chore: simplify auth");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened AUTH-004"), "{out}");
}

#[cfg(unix)]
#[test]
fn gate_175_a_vitest_run_that_dies_before_reporting_the_test_is_weakened() {
    let repo = repo();
    // The replay only runs once a later commit touches the test file (GATE-156), so the crash
    // commit also reformats the test, which keeps its assertion.
    write(repo.path(), "apps/api/src/auth.ts", CRASHING);
    write(
        repo.path(),
        "apps/api/src/auth.test.ts",
        &format!("// expired tokens\n{TEST}"),
    );
    repo.commit("chore: rework auth");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened AUTH-004"), "{out}");
}
