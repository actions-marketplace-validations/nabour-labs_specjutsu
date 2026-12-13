//! LOOP-100 to LOOP-102 from specjutsu/changes/verify-runs-audit-and-drift: `sj verify`
//! reports the audit's failures on the whole branch, with the gate's line, fix and trailer,
//! and leaves out the findings a trailer allows.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const ADD_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const ADD_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
/// The test asserts only through `check`, a helper not in `[audit] assert_helpers`.
const MATH_TEST: &str = concat!(
    "fn check(got: i32, want: i32) {\n    assert_eq!(got, want);\n}\n\n",
    "#[test]\nfn math_001_two_plus_two_is_four() {\n    check(demo::add(2, 2), 4);\n}\n",
);

/// Tests linked to no scenario, on `main`. No line of this file may start with a test
/// attribute, or the audit would read this file's own functions as tests.
const PARSE_TEST: &str = concat!(
    "#[test]\nfn parses_empty_input() {\n    assert_eq!(\"\".len(), 0);\n}\n\n",
    "#[test]\nfn parses_whitespace() {\n    assert_eq!(\" \".trim().len(), 0);\n}\n",
);

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .output()
        .unwrap()
}

#[test]
fn loop_100_verify_fails_on_a_test_that_asserts_only_through_an_unlisted_helper() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("math", &[("MATH-001", "Two plus two is four")]);
    repo.write(
        "openspec/changes/math/tasks.md",
        "- [ ] 1.1 Add (MATH-001)\n",
    );
    repo.write("tests/math.rs", MATH_TEST);
    repo.commit("test(MATH-001): red");
    assert_eq!(sj(&repo, &["test", "MATH-001"]).status.code(), Some(1));
    repo.write("src/lib.rs", ADD_OK);
    repo.commit("feat(MATH-001): green");
    let out = sj(&repo, &["test", "MATH-001"]);
    assert!(out.status.success(), "{out:?}");

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(
            "assertion-free-test tests/math.rs › math_001_two_plus_two_is_four\n        \
             fix: assert the behaviour the test exercises\n"
        ),
        "{stdout}"
    );
    assert!(!stdout.contains("verify: ok"), "{stdout}");
    assert_eq!(out.status.code(), Some(1), "{stdout}");
}

/// `tests/parse.rs` on `main`, then a `feature` branch whose change `add-numbers` proves
/// MATH-001 red, then green.
fn add_numbers_proven() -> Repo {
    let repo = Repo::with_lib(ADD_BUG);
    repo.write("tests/parse.rs", PARSE_TEST);
    repo.commit("test: parse");
    repo.branch("feature");
    repo.add_change("add-numbers", &[("MATH-001", "Two plus two is four")]);
    repo.write(
        "openspec/changes/add-numbers/tasks.md",
        "- [ ] 1.1 Add (MATH-001)\n",
    );
    repo.write(
        "tests/math.rs",
        concat!(
            "#[test]\nfn math_001_two_plus_two_is_four() ",
            "{\n    assert_eq!(demo::add(2, 2), 4);\n}\n",
        ),
    );
    repo.commit("test(MATH-001): red");
    assert_eq!(sj(&repo, &["test", "MATH-001"]).status.code(), Some(1));
    repo.write("src/lib.rs", ADD_OK);
    repo.commit("feat(MATH-001): green");
    let out = sj(&repo, &["test", "MATH-001"]);
    assert!(out.status.success(), "{out:?}");
    repo
}

/// `tests/parse.rs` with `#[ignore]` added to each of `names`.
fn parse_skipping(names: &[&str]) -> String {
    names.iter().fold(PARSE_TEST.to_string(), |src, name| {
        src.replace(
            &format!("#[test]\nfn {name}("),
            &format!("#[test]\n#[ignore]\nfn {name}("),
        )
    })
}

#[test]
fn loop_101_verify_audits_tests_outside_the_change_s_scenarios() {
    let repo = add_numbers_proven();
    repo.write("tests/parse.rs", &parse_skipping(&["parses_empty_input"]));
    repo.commit("test: skip parse");

    let out = sj(&repo, &["verify", "add-numbers"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let want = concat!(
        "skipped-test tests/parse.rs › parses_empty_input\n",
        "        fix: remove the skip marker, or allow it with a `Specjutsu-Allow:` trailer ",
        "and a reason\n",
        "        Specjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input — <reason>\n",
    );
    assert!(stdout.contains(want), "{stdout}");
    assert_eq!(out.status.code(), Some(1), "{stdout}");
}

#[test]
fn loop_102_an_allowed_audit_finding_does_not_fail_verify() {
    let repo = add_numbers_proven();
    repo.write(
        "tests/parse.rs",
        &parse_skipping(&["parses_empty_input", "parses_whitespace"]),
    );
    repo.commit(
        "test: skip parse\n\nSpecjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input \
         — flaky on Windows, tracked in #88",
    );

    let out = sj(&repo, &["verify", "add-numbers"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout
            .lines()
            .any(|l| l == "skipped-test tests/parse.rs › parses_whitespace"),
        "{stdout}"
    );
    assert!(!stdout.contains("parses_empty_input"), "{stdout}");
    assert_eq!(out.status.code(), Some(1), "{stdout}");
}
