//! LOOP-100 to LOOP-103 and LOOP-105 from specjutsu/changes/verify-runs-audit-and-drift:
//! `sj verify` reports the audit's failures on the whole branch, with the gate's line, fix
//! and trailer, leaves out the findings a trailer allows, never looks up a package registry,
//! and reports the audit's warnings as warnings.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use assert_cmd::Command;
use support::Repo;

const ADD_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const ADD_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
/// The test asserts only through `common::check`, a helper in another file that is not in
/// `[audit] assert_helpers`. The audit counts helpers in the test's own file (AUDIT-030).
const MATH_TEST: &str = concat!(
    "mod common;\n\n",
    "#[test]\nfn math_001_two_plus_two_is_four() {\n    common::check(demo::add(2, 2), 4);\n}\n",
);
const COMMON: &str = "pub fn check(got: i32, want: i32) {\n    assert_eq!(got, want);\n}\n";

/// Tests linked to no scenario, on `main`. No line of this file may start with a test
/// attribute, or the audit would read this file's own functions as tests.
const PARSE_TEST: &str = concat!(
    "#[test]\nfn parses_empty_input() {\n    assert_eq!(\"\".len(), 0);\n}\n\n",
    "#[test]\nfn parses_whitespace() {\n    assert_eq!(\" \".trim().len(), 0);\n}\n",
);

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    sj_with(repo, args, &[])
}

fn sj_with(repo: &Repo, args: &[&str], env: &[(&str, &str)]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .envs(env.iter().copied())
        .output()
        .unwrap()
}

/// The change `math` from LOOP-100: MATH-001's test asserts only through `common::check`, and was
/// recorded red, then green.
fn math_proven() -> Repo {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("math", &[("MATH-001", "Two plus two is four")]);
    repo.write(
        "openspec/changes/math/tasks.md",
        "- [ ] 1.1 Add (MATH-001)\n",
    );
    repo.write("tests/common/mod.rs", COMMON);
    repo.write("tests/math.rs", MATH_TEST);
    repo.commit("test(MATH-001): red");
    assert_eq!(sj(&repo, &["test", "MATH-001"]).status.code(), Some(1));
    repo.write("src/lib.rs", ADD_OK);
    repo.commit("feat(MATH-001): green");
    let out = sj(&repo, &["test", "MATH-001"]);
    assert!(out.status.success(), "{out:?}");
    repo
}

#[test]
fn loop_100_verify_fails_on_a_test_that_asserts_only_through_an_unlisted_helper() {
    let repo = math_proven();

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(
            "assertion-free-test tests/math.rs › math_001_two_plus_two_is_four\n        \
             fix: assert the behaviour the test exercises; for an assertion helper in another \
             file, list it in `[audit] assert_helpers`\n"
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
        let test = format!("#[test]\nfn {name}(");
        assert!(src.contains(&test), "no test {name} in tests/parse.rs");
        src.replace(&test, &format!("#[test]\n#[ignore]\nfn {name}("))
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

    let out = sj(&repo, &["verify", "--json", "add-numbers"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let found = json["problems"].as_array().into_iter().flatten().any(|p| {
        p["kind"] == "audit"
            && p["message"] == "skipped-test tests/parse.rs › parses_empty_input"
            && p["allow"]
                == "Specjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input — <reason>"
    });
    assert!(found, "{json}");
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

/// A stand-in registry on 127.0.0.1 that knows no package: it counts the connections made
/// to it and answers each request 404, so a lookup would report `unknown-package`.
fn counting_registry() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            counter.fetch_add(1, Ordering::SeqCst);
            let Ok(read) = stream.try_clone() else {
                continue;
            };
            let mut reader = BufReader::new(read);
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let _ = stream.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });
    (url, hits)
}

#[test]
fn loop_103_verify_never_looks_up_package_registries() {
    let repo = math_proven();
    // `left-padd` is a registry dependency to the audit; the patch builds it from a local
    // crate, so cargo needs no network either.
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [workspace]\n\n[dependencies]\nleft-padd = \"0.1\"\n\n\
         [patch.crates-io]\nleft-padd = { path = \"left-padd\" }\n",
    );
    repo.write(
        "left-padd/Cargo.toml",
        "[package]\nname = \"left-padd\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("left-padd/src/lib.rs", "");
    repo.commit("build: add left-padd");
    let (url, hits) = counting_registry();
    let env = [
        ("SJ_REGISTRY_CRATES", url.as_str()),
        ("CARGO_NET_OFFLINE", "true"),
    ];

    let out = sj_with(&repo, &["verify"], &env);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout
            .lines()
            .any(|l| l == "assertion-free-test tests/math.rs › math_001_two_plus_two_is_four"),
        "{stdout}"
    );
    assert!(!stdout.contains("unknown-package"), "{stdout}");
    assert!(!stdout.contains("new-package"), "{stdout}");
    assert_eq!(hits.load(Ordering::SeqCst), 0, "{stdout}");
    assert_eq!(out.status.code(), Some(1), "{stdout}");

    // The stand-in sees a lookup when one is asked for, and its 404 reports the package.
    let out = sj_with(&repo, &["audit", "--base", "main", "--registry"], &env);
    let audit = String::from_utf8_lossy(&out.stdout);
    assert!(
        audit.contains("unknown-package crates left-padd"),
        "{audit}"
    );
    assert!(hits.load(Ordering::SeqCst) > 0, "{audit}");
}

/// `tests/math.rs` with the existing `doubles_two` expecting `doubled`, and MATH-001's test.
fn math_tests(doubled: i32) -> String {
    format!(
        concat!(
            "#[test]\nfn doubles_two() {{\n    assert_eq!(demo::double(2), {doubled});\n}}\n\n",
            "#[test]\nfn math_001_doubling_adds_one() {{\n    assert_eq!(demo::double(3), 7);\n}}\n",
        ),
        doubled = doubled
    )
}

#[test]
fn loop_105_an_audit_warning_is_a_verify_warning() {
    let repo = Repo::with_lib("pub fn double(x: i32) -> i32 {\n    x * 2\n}\n");
    repo.write(
        "tests/math.rs",
        "#[test]\nfn doubles_two() {\n    assert_eq!(demo::double(2), 4);\n}\n",
    );
    repo.commit("test: doubles_two");
    repo.branch("feature");
    repo.add_change("math", &[("MATH-001", "Doubling adds one")]);
    repo.write(
        "openspec/changes/math/tasks.md",
        "- [ ] 1.1 Double (MATH-001)\n",
    );
    repo.write("tests/math.rs", &math_tests(4));
    repo.commit("test(MATH-001): red");
    assert_eq!(sj(&repo, &["test", "MATH-001"]).status.code(), Some(1));
    repo.write(
        "src/lib.rs",
        "pub fn double(x: i32) -> i32 {\n    x * 2 + 1\n}\n",
    );
    repo.write("tests/math.rs", &math_tests(5));
    repo.commit("feat(MATH-001): green");
    let out = sj(&repo, &["test", "MATH-001"]);
    assert!(out.status.success(), "{out:?}");

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = |want: &str| lines.iter().position(|l| *l == want);
    // On stdout, like the gate's warnings, and before the result.
    let warn = at("warn    rewritten-expectation tests/math.rs › doubles_two: 4 → 5");
    let ok = at("verify: ok");
    assert!(warn.is_some() && ok.is_some() && warn < ok, "{stdout}");
    assert_eq!(out.status.code(), Some(0), "{stdout}");

    let out = sj(&repo, &["verify", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        json["gate_warnings"],
        serde_json::json!(["rewritten-expectation tests/math.rs › doubles_two: 4 → 5"]),
        "{json}"
    );
}
