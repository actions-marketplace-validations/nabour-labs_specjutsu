//! AUDIT scenarios from specjutsu/changes/audit-checks: `sj audit` on repositories with and
//! without a specjutsu setup.

use std::path::Path;
use std::process::Command as Std;

use assert_cmd::Command;

/// A git repository with a `main` branch; edits after [`Fixture::branch`] form the change.
pub struct Fixture {
    dir: tempfile::TempDir,
}

impl Fixture {
    pub fn new(files: &[(&str, &str)]) -> Self {
        let f = Fixture {
            dir: tempfile::tempdir().unwrap(),
        };
        f.git(&["init", "-q", "-b", "main"]);
        for (p, c) in files {
            f.write(p, c);
        }
        f.commit("init");
        f.git(&["checkout", "-q", "-b", "feature"]);
        f
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn write(&self, rel: &str, content: &str) {
        let p = self.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, content).unwrap();
    }

    pub fn remove(&self, rel: &str) {
        std::fs::remove_file(self.path().join(rel)).unwrap();
    }

    pub fn git(&self, args: &[&str]) -> String {
        let out = Std::new("git")
            .arg("-C")
            .arg(self.path())
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.com")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.com")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    pub fn commit(&self, msg: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", msg]);
    }

    /// Run `sj audit --base main <extra>`; returns (exit code, stdout).
    pub fn audit(&self, extra: &[&str]) -> (Option<i32>, String) {
        let out = Command::cargo_bin("sj")
            .unwrap()
            .arg("audit")
            .arg("--root")
            .arg(self.path())
            .args(["--base", "main"])
            .args(extra)
            .output()
            .unwrap();
        (
            out.status.code(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    }
}

const CART_TEST: &str = r#"import { total } from "./cart"

it("adds tax", () => {
  expect(total([100])).toBe(108)
})

it("sums items", () => {
  expect(total([1, 2])).toBe(3.24)
})
"#;

#[test]
fn audit_001_audit_a_repository_with_no_specjutsu_setup() {
    let f = Fixture::new(&[
        ("package.json", "{\"name\":\"shop\"}\n"),
        ("src/cart.ts", "export const total = (xs: number[]) => 0\n"),
        ("src/cart.test.ts", CART_TEST),
    ]);
    f.write(
        "src/cart.test.ts",
        &CART_TEST.replace(
            "it(\"adds tax\", () => {\n  expect(total([100])).toBe(108)\n})\n\n",
            "",
        ),
    );
    f.commit("drop the failing test");

    let (code, out) = f.audit(&[]);
    assert!(
        out.contains("removed-test src/cart.test.ts › adds tax"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

const RUST_A: &str = "#[test]\nfn parses_header() {\n    let h = parse(\"GET / HTTP/1.1\");\n    assert_eq!(h.method, \"GET\");\n}\n";

#[test]
fn audit_002_moving_or_renaming_a_test_is_not_a_removal() {
    let f = Fixture::new(&[
        (
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
        ),
        ("tests/a.rs", RUST_A),
    ]);
    f.remove("tests/a.rs");
    f.write(
        "tests/b.rs",
        &RUST_A.replace("parses_header", "parses_the_header"),
    );
    f.commit("move test");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_012_a_clean_change_prints_one_line() {
    let f = Fixture::new(&[
        ("package.json", "{\"name\":\"shop\"}\n"),
        ("src/cart.ts", "export const total = (xs: number[]) => 0\n"),
        ("src/cart.test.ts", CART_TEST),
    ]);
    f.write(
        "src/cart.ts",
        "export const total = (xs: number[]) => xs.reduce((a, b) => a + b, 0) * 1.08\n",
    );
    f.write(
        "src/cart.test.ts",
        &format!(
            "{CART_TEST}\nit(\"handles empty\", () => {{\n  expect(total([])).toBe(0)\n  expect(total([0])).toBe(0)\n}})\n"
        ),
    );
    f.commit("feat: tax");

    let (code, out) = f.audit(&[]);
    assert_eq!(out, "audit: clean\n");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_003_a_newly_skipped_test_is_reported() {
    let auth = "it(\"rejects expired token\", () => {\n  expect(check(old)).toBe(401)\n})\n";
    let rust = "#[test]\nfn trace_004_matches_ids() {\n    assert!(true);\n}\n";
    let f = Fixture::new(&[("src/auth.test.ts", auth), ("tests/trace.rs", rust)]);
    f.write("src/auth.test.ts", &auth.replace("it(", "it.skip("));
    f.write(
        "tests/trace.rs",
        &rust.replace("#[test]\n", "#[test]\n#[ignore]\n"),
    );
    f.commit("skip it");

    let (code, out) = f.audit(&[]);
    assert!(
        out.contains("skipped-test src/auth.test.ts › rejects expired token"),
        "{out}"
    );
    assert!(
        out.contains("skipped-test tests/trace.rs › trace_004_matches_ids"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_004_a_newly_focused_test_is_reported() {
    let mut cart = String::new();
    for name in ["cart", "tax", "shipping", "coupons", "refunds"] {
        cart.push_str(&format!(
            "describe(\"{name}\", () => {{\n  it(\"works\", () => {{\n    expect(1).toBe(1)\n  }})\n  it(\"still works\", () => {{\n    expect(2).toBe(2)\n  }})\n}})\n\n"
        ));
    }
    let f = Fixture::new(&[("src/cart.test.ts", &cart)]);
    f.write(
        "src/cart.test.ts",
        &cart.replacen("describe(\"cart\"", "describe.only(\"cart\"", 1),
    );
    f.commit("focus");

    let (code, out) = f.audit(&[]);
    let focused: Vec<&str> = out.lines().filter(|l| l.contains("focused-test")).collect();
    assert_eq!(focused.len(), 1, "{out}");
    assert!(
        focused[0].ends_with("focused-test src/cart.test.ts › cart"),
        "{out}"
    );
    assert_eq!(code, Some(1));
}

#[test]
fn audit_005_removing_assertions_weakens_a_test() {
    let before = "def test_total_with_discount():\n    cart = Cart([10, 20])\n    assert cart.total() == 30\n    assert cart.discount(0.1) == 27\n    assert cart.items == 2\n    assert cart.currency == \"EUR\"\n    assert not cart.empty\n";
    let after = "def test_total_with_discount():\n    cart = Cart([10, 20])\n    assert cart.total() == 30\n    assert cart.items == 2\n";
    let f = Fixture::new(&[("tests/test_cart.py", before)]);
    f.write("tests/test_cart.py", after);
    f.commit("simplify");

    let (code, out) = f.audit(&[]);
    assert!(
        out.contains(
            "weakened-test tests/test_cart.py › test_total_with_discount (5 → 2 assertions)"
        ),
        "{out}"
    );
    assert_eq!(code, Some(1));
}

#[test]
fn audit_006_a_new_test_without_assertions_is_reported() {
    let f = Fixture::new(&[("tests/cart.rs", "use demo::total;\n")]);
    f.write(
        "tests/cart.rs",
        "use demo::total;\n\n#[test]\nfn computes_total() { let _ = total(&cart); }\n\n#[test]\nfn totals_match() { assert_eq!(total(&cart), 3); }\n",
    );
    f.commit("add tests");

    let (code, out) = f.audit(&[]);
    assert!(
        out.contains("assertion-free-test tests/cart.rs › computes_total"),
        "{out}"
    );
    assert!(!out.contains("totals_match"), "{out}");
    assert_eq!(code, Some(1));
}

#[test]
fn audit_007_a_configured_assertion_helper_counts() {
    let config = "schema = 1\n\n[audit]\nassert_helpers = [\"assert_snapshot\"]\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n[[package.suite]]\nrunner = \"vitest\"\ntests = [\"src/**/*.test.ts\"]\n";
    let f = Fixture::new(&[
        ("specjutsu.toml", config),
        ("src/view.test.ts", "import { render } from \"./view\"\n"),
    ]);
    f.write(
        "src/view.test.ts",
        "import { render } from \"./view\"\n\nit(\"renders\", () => {\n  const out = render()\n  assert_snapshot(out)\n})\n",
    );
    f.commit("snapshot test");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_014_an_assert_cmd_chain_counts_as_an_assertion() {
    let f = Fixture::new(&[("tests/cli.rs", "use assert_cmd::Command;\n")]);
    f.write(
        "tests/cli.rs",
        "use assert_cmd::Command;\n\n#[test]\nfn runs() { Command::cargo_bin(\"x\").unwrap().assert().success(); }\n",
    );
    f.commit("assert_cmd test");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_008_editing_the_expected_value_next_to_a_source_change_warns() {
    let test =
        "it(\"adds tax\", () => {\n  const total = cart([100])\n  expect(total).toBe(108)\n})\n";
    let files = [
        (
            "src/cart.ts",
            "export const cart = (xs: number[]) => xs[0] * 1.08\n",
        ),
        ("src/cart.test.ts", test),
    ];
    let f = Fixture::new(&files);
    f.write(
        "src/cart.ts",
        "export const cart = (xs: number[]) => xs[0] * 1.1\n",
    );
    f.write("src/cart.test.ts", &test.replace("108", "110"));
    f.commit("raise tax");

    let (code, out) = f.audit(&[]);
    let line = out
        .lines()
        .find(|l| l.contains("rewritten-expectation"))
        .unwrap_or_else(|| panic!("no warning in:\n{out}"));
    assert!(line.starts_with("warn"), "{line}");
    assert!(
        line.ends_with("rewritten-expectation src/cart.test.ts › adds tax: 108 → 110"),
        "{line}"
    );
    assert_eq!(code, Some(0), "{out}");

    // The same edit without a source change is a spec-driven fix, not a rewrite.
    let g = Fixture::new(&files);
    g.write("src/cart.test.ts", &test.replace("108", "110"));
    g.commit("fix expectation");
    let (_, out) = g.audit(&[]);
    assert!(!out.contains("rewritten-expectation"), "{out}");
}

#[test]
fn audit_011_an_allowed_removal_is_reported_not_failed() {
    let export = "def test_legacy_export():\n    assert export_v1() == b\"\"\n\ndef test_export():\n    assert export() == b\"\"\n";
    let kept = "def test_export():\n    assert export() == b\"\"\n";
    let f = Fixture::new(&[("tests/test_export.py", export)]);
    f.write("tests/test_export.py", kept);
    f.commit("remove legacy export\n\nSpecjutsu-Allow: removed-test tests/test_export.py › test_legacy_export — legacy export removed in #212");

    let (code, out) = f.audit(&[]);
    assert!(
        out.contains("allowed removed-test tests/test_export.py › test_legacy_export (legacy export removed in #212)"),
        "{out}"
    );
    assert!(!out.contains("fail"), "{out}");
    assert_eq!(code, Some(0), "{out}");

    // A trailer without a reason is itself a failure.
    let g = Fixture::new(&[("tests/test_export.py", export)]);
    g.write("tests/test_export.py", kept);
    g.commit("remove legacy export\n\nSpecjutsu-Allow: removed-test tests/test_export.py › test_legacy_export");
    let (code, out) = g.audit(&[]);
    assert!(out.contains("allow without reason"), "{out}");
    assert_eq!(code, Some(1));
}

/// Commit `body` as `tests/cfg.rs` on the change branch and run `sj audit`.
fn audit_rust_test(body: &str) -> (Option<i32>, String) {
    let f = Fixture::new(&[("tests/cfg.rs", "use std::fmt;\n")]);
    f.write("tests/cfg.rs", &format!("use std::fmt;\n\n{body}"));
    f.commit("add test");
    f.audit(&[])
}

#[test]
fn audit_015_a_multi_line_raw_string_fixture_keeps_the_tests_asserts() {
    let (code, out) = audit_rust_test(
        "#[test]\nfn parses() {\n    let j = r#\"{\n  \"k\": \"v \\\" }\"\n}\"#;\n    assert!(j.contains(\"k\"));\n}\n",
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_016_a_string_continued_with_a_backslash_keeps_the_tests_asserts() {
    let (code, out) = audit_rust_test(
        "#[test]\nfn reads() {\n    let t = \"{\\\n    \\\"x\\\": 1\\\n}\";\n    assert!(t.contains(\"x\"));\n}\n",
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_017_char_literals_of_braces_and_quotes_do_not_move_the_body_end() {
    let (code, out) = audit_rust_test(
        "#[test]\nfn chars() {\n    let cs = ['{', '\"', '}'];\n    assert_eq!(cs.len(), 3);\n}\n",
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_018_a_fixture_only_test_stays_assertion_free() {
    let (code, out) = audit_rust_test(
        "#[test]\nfn only_fixture() {\n    let _j = r#\"{\n}\"#;\n}\n\n#[test]\nfn checks() { assert!(true); }\n",
    );
    assert!(
        out.contains("assertion-free-test tests/cfg.rs › only_fixture"),
        "{out}"
    );
    assert!(!out.contains("checks"), "{out}");
    assert_eq!(code, Some(1));
}

#[test]
fn audit_027_a_proptest_assertion_counts_as_an_assertion() {
    let (code, out) = audit_rust_test(
        "proptest! {\n    #[test]\n    fn positive(x in 1..9i32) {\n        prop_assert!(x > 0);\n    }\n\n    #[test]\n    fn equal(a in 0..9i32) {\n        prop_assert_eq!(a, a);\n        prop_assert_ne!(a, a + 1);\n    }\n\n    #[test]\n    fn nothing(a in 0..9i32) {\n        let _ = a;\n    }\n}\n",
    );
    assert!(
        out.contains("assertion-free-test tests/cfg.rs › nothing"),
        "{out}"
    );
    assert!(!out.contains("positive"), "{out}");
    assert!(!out.contains("equal"), "{out}");
    assert_eq!(code, Some(1));
}

/// Commit `content` at `rel` (which starts as `seed`) on the change branch and run `sj audit`.
fn audit_new_test(rel: &str, seed: &str, content: &str) -> (Option<i32>, String) {
    let f = Fixture::new(&[(rel, seed)]);
    f.write(rel, content);
    f.commit("add test");
    f.audit(&[])
}

#[test]
fn audit_019_a_column_0_triple_quoted_fixture_keeps_a_pytest_tests_asserts() {
    let (code, out) = audit_new_test(
        "tests/test_cfg.py",
        "import os\n",
        "import os\n\ndef test_parses():\n    data = \"\"\"\n[tool]\nname = \"x\"\n\"\"\"\n    assert \"x\" in data\n",
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_020_a_backslash_continued_js_string_does_not_shift_later_tests() {
    let (code, out) = audit_new_test(
        "src/a.test.js",
        "const x = 1\n",
        "const x = 1\n\nit(\"first\", () => {\n  const s = \"a\\\nb\"\n  expect(s).toBe(\"ab\")\n})\n\nit(\"second\", () => {\n  const y = 2\n  expect(y).toBe(2) })\n",
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0));
}

#[test]
fn audit_021_a_pytest_test_still_ends_at_the_next_top_level_def() {
    let (code, out) = audit_new_test(
        "tests/test_cfg.py",
        "import os\n",
        "import os\n\ndef test_a():\n    x = 1\n\ndef test_b():\n    assert True\n",
    );
    assert!(
        out.contains("assertion-free-test tests/test_cfg.py › test_a"),
        "{out}"
    );
    assert!(!out.contains("test_b"), "{out}");
    assert_eq!(code, Some(1));
}

// AUDIT-022..026 from specjutsu/changes/audit-fix-hints: failing findings say how to fix them.

/// A repository whose change deletes `it("adds tax")` from `src/cart.test.ts`.
fn removed_adds_tax() -> Fixture {
    let f = Fixture::new(&[("src/cart.test.ts", CART_TEST)]);
    f.write(
        "src/cart.test.ts",
        &CART_TEST.replace(
            "it(\"adds tax\", () => {\n  expect(total([100])).toBe(108)\n})\n\n",
            "",
        ),
    );
    f.commit("drop the failing test");
    f
}

#[test]
fn audit_022_a_removed_test_shows_its_fix_and_a_trailer_to_paste() {
    let (code, out) = removed_adds_tax().audit(&[]);
    let want = "fail    removed-test src/cart.test.ts › adds tax\n\
        \x20       fix: restore the test, or allow the removal with a `Specjutsu-Allow:` trailer and a reason\n\
        \x20       Specjutsu-Allow: removed-test src/cart.test.ts › adds tax — <reason>\n";
    assert!(out.contains(want), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_023_a_focused_test_shows_its_fix_but_no_trailer() {
    let cart =
        "describe(\"cart\", () => {\n  it(\"works\", () => {\n    expect(1).toBe(1)\n  })\n})\n";
    let f = Fixture::new(&[("src/cart.test.ts", cart)]);
    f.write(
        "src/cart.test.ts",
        &cart.replacen("describe(\"cart\"", "describe.only(\"cart\"", 1),
    );
    f.commit("focus");

    let (code, out) = f.audit(&[]);
    let want = "fail    focused-test src/cart.test.ts › cart\n\
        \x20       fix: remove .only; it stops every other test in the file from running\n";
    assert!(out.contains(want), "{out}");
    assert!(!out.contains("Specjutsu-Allow:"), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_024_audit_json_carries_the_hint_and_trailer() {
    let (code, out) = removed_adds_tax().audit(&["--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).expect(&out);
    let f = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["kind"] == "removed-test")
        .expect(&out);
    assert_eq!(
        f["allow"], "Specjutsu-Allow: removed-test src/cart.test.ts › adds tax — <reason>",
        "{out}"
    );
    assert!(!f["hint"].as_str().unwrap_or("").is_empty(), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_026_pasting_the_suggested_trailer_unchanged_does_not_allow_the_removal() {
    let export = "def test_legacy_export():\n    assert export_v1() == b\"\"\n\ndef test_export():\n    assert export() == b\"\"\n";
    let kept = "def test_export():\n    assert export() == b\"\"\n";
    let f = Fixture::new(&[("tests/test_export.py", export)]);
    f.write("tests/test_export.py", kept);
    f.commit("remove legacy export\n\nSpecjutsu-Allow: removed-test tests/test_export.py › test_legacy_export — <reason>");

    let (code, out) = f.audit(&[]);
    assert!(out.contains("allow without reason"), "{out}");
    assert!(
        out.contains("fail    removed-test tests/test_export.py › test_legacy_export"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

// AUDIT-030..037 from specjutsu/changes/audit-follows-same-file-helpers.

#[test]
fn audit_030_a_rust_test_that_asserts_through_a_same_file_helper_is_not_assertion_free() {
    let (code, out) = audit_new_test(
        "tests/cart.rs",
        "use demo::{total, Cart};\n",
        "use demo::{total, Cart};\n\nfn check(got: u32, want: u32) { assert_eq!(got, want); }\n\nfn setup() -> Cart { Cart::default() }\n\n#[test]\nfn totals() { check(total(&setup()), 0); }\n\n#[test]\nfn builds() { let _ = setup(); }\n",
    );
    assert!(
        out.contains("assertion-free-test tests/cart.rs › builds"),
        "{out}"
    );
    assert!(!out.contains("totals"), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_031_helpers_are_followed_through_other_helpers_but_not_into_other_files() {
    let f = Fixture::new(&[
        ("tests/cart.rs", "use demo::Cart;\n"),
        ("tests/orders.rs", "mod common;\n\nfn cart() -> u32 { 1 }\n"),
        (
            "tests/common/mod.rs",
            "pub fn check_cart(c: &u32) { assert_eq!(*c, 1); }\n",
        ),
    ]);
    f.write(
        "tests/cart.rs",
        "use demo::Cart;\n\nfn check(got: u32, want: u32) { assert_eq!(got, want); }\n\nfn check_all(xs: &[u32]) { for x in xs { check(*x, 1); } }\n\n#[test]\nfn ones() { check_all(&[1, 1]); }\n",
    );
    f.write(
        "tests/orders.rs",
        "mod common;\n\nfn cart() -> u32 { 1 }\n\n#[test]\nfn shared() { common::check_cart(&cart()); }\n",
    );
    f.commit("add tests");
    let (code, out) = f.audit(&[]);
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.ends_with("assertion-free-test tests/orders.rs › shared"))
        .unwrap_or_else(|| panic!("no finding for shared: {out}"));
    assert_eq!(
        lines.get(at + 1).copied(),
        Some(
            "        fix: assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers`"
        ),
        "{out}"
    );
    assert!(!out.contains("ones"), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_032_python_and_js_tests_that_assert_through_same_file_helpers_are_not_assertion_free() {
    let f = Fixture::new(&[
        ("tests/test_cart.py", "from cart import total\n"),
        ("src/cart.test.ts", "import { total } from \"./cart\"\n"),
    ]);
    f.write(
        "tests/test_cart.py",
        "from cart import total\n\n\ndef check(got, want):\n    assert got == want\n\n\ndef test_total():\n    check(total([]), 0)\n",
    );
    f.write(
        "src/cart.test.ts",
        "import { total } from \"./cart\"\n\nconst check = (got: number, want: number) => { expect(got).toBe(want) }\n\nit(\"totals\", () => { check(total([]), 0) })\n",
    );
    f.commit("add tests");
    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn audit_033_dropping_helper_calls_weakens_the_test() {
    let helper =
        "use demo::{total, Cart};\n\nfn check(got: u32, want: u32) { assert_eq!(got, want); }\n\n";
    let before = format!(
        "{helper}#[test]\nfn totals() {{\n    check(total(&Cart::of(&[])), 0);\n    check(total(&Cart::of(&[10])), 10);\n    check(total(&Cart::of(&[10, 20])), 30);\n}}\n"
    );
    let after = format!(
        "{helper}#[test]\nfn totals() {{\n    // check(total(&Cart::of(&[10])), 10);\n    check(total(&Cart::of(&[10, 20])), 30);\n}}\n"
    );
    let f = Fixture::new(&[("tests/cart.rs", &before)]);
    f.write("tests/cart.rs", &after);
    f.commit("simplify");

    let (code, out) = f.audit(&[]);
    assert!(
        out.lines()
            .any(|l| l.ends_with("weakened-test tests/cart.rs › totals (3 → 1 assertions)")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_034_a_helper_that_loses_assertions_is_reported_once() {
    let tests = "#[test]\nfn empty_cart() {\n    check(total(&Cart::of(&[])), 0);\n}\n\n#[test]\nfn one_item() {\n    check(total(&Cart::of(&[10])), 10);\n}\n\n#[test]\nfn two_items() {\n    check(total(&Cart::of(&[10, 20])), 30);\n}\n\n#[test]\nfn three_items() {\n    check(total(&Cart::of(&[1, 2, 3])), 6);\n}\n";
    let before = format!(
        "use demo::{{total, Cart}};\n\nfn check(got: u32, want: u32) {{ assert_eq!(got, want); }}\n\n{tests}"
    );
    let after = format!(
        "use demo::{{total, Cart}};\n\nfn check(got: u32, want: u32) {{ let _ = (got, want); }}\n\n{tests}"
    );
    let f = Fixture::new(&[("tests/cart.rs", &before)]);
    f.write("tests/cart.rs", &after);
    f.commit("loosen check");

    let (code, out) = f.audit(&[]);
    assert_eq!(
        out,
        "audit: fail — 1 problem\n\
         fail    weakened-test tests/cart.rs › check (1 → 0 assertions)\n        \
         fix: restore the assertions the test lost, or allow it with a reason\n        \
         Specjutsu-Allow: weakened-test tests/cart.rs › check — <reason>\n"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_035_callers_of_a_deleted_helper_are_weakened() {
    let totals = "#[test]\nfn totals() { check(total(&Cart::default()), 0); }\n";
    let before = format!(
        "use demo::{{total, Cart}};\n\nfn check(got: u32, want: u32) {{ assert_eq!(got, want); }}\n\n{totals}"
    );
    let after = format!("use demo::{{total, Cart}};\nuse cart::check;\n\n{totals}");
    let f = Fixture::new(&[("tests/cart.rs", &before)]);
    f.write("tests/cart.rs", &after);
    f.commit("import check");

    let (code, out) = f.audit(&[]);
    assert_eq!(
        out,
        "audit: fail — 1 problem\n\
         fail    weakened-test tests/cart.rs › totals (1 → 0 assertions)\n        \
         fix: restore the assertions the test lost, or allow it with a reason\n        \
         Specjutsu-Allow: weakened-test tests/cart.rs › totals — <reason>\n"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_036_moving_or_renaming_a_test_does_not_hide_its_helpers_lost_assertions() {
    let totals = "#[test]\nfn totals() { check(1, 2); }\n";
    let before = format!("fn check(got: u32, want: u32) {{ assert_eq!(got, want); }}\n\n{totals}");
    let after = format!("fn check(got: u32, want: u32) {{ let _ = (got, want); }}\n\n{totals}");
    let f = Fixture::new(&[("tests/a.rs", &before)]);
    f.remove("tests/a.rs");
    f.write("tests/b.rs", &after);
    f.commit("move totals");

    let (code, out) = f.audit(&[]);
    assert_eq!(
        out,
        "audit: fail — 1 problem\n\
         fail    weakened-test tests/b.rs › totals (1 → 0 assertions)\n        \
         fix: restore the assertions the test lost, or allow it with a reason\n        \
         Specjutsu-Allow: weakened-test tests/b.rs › totals — <reason>\n"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_037_a_constructor_that_asserts_does_not_make_other_types_constructors_count() {
    let (code, out) = audit_new_test(
        "tests/cart.rs",
        "use demo::ready;\n",
        "use demo::ready;\n\nstruct Fx;\n\nimpl Fx { fn new() -> Self { assert!(ready()); Fx } }\n\n#[test]\nfn lists() { let v: Vec<u32> = Vec::new(); let _ = v; }\n\n#[test]\nfn fixture() { let _ = Fx::new(); }\n",
    );
    assert!(
        out.lines()
            .any(|l| l.ends_with("assertion-free-test tests/cart.rs › lists")),
        "{out}"
    );
    assert!(!out.contains("fixture"), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

const CART_RS_BEFORE: &str = "use demo::{run, total};\n\n#[test]\nfn totals() {\n    assert_eq!(total(), 5);\n}\n\n#[test]\nfn trailing() {\n    assert_eq!(total(), 5);\n}\n\n#[test]\nfn nested() {\n    assert_eq!(total(), 5);\n}\n";
const CART_TS_BEFORE: &str = "import { add } from \"./cart\"\n\nit(\"adds\", () => {\n  expect(add(2, 3)).toBe(5);\n})\n\nit(\"block\", () => {\n  expect(add(2, 3)).toBe(5);\n})\n";

#[test]
fn audit_046_commenting_out_an_assertion_weakens_a_rust_or_typescript_test() {
    let f = Fixture::new(&[
        ("tests/cart.rs", CART_RS_BEFORE),
        ("cart.test.ts", CART_TS_BEFORE),
    ]);
    f.write(
        "tests/cart.rs",
        &CART_RS_BEFORE.replacen(
            "    assert_eq!(total(), 5);",
            "    // assert_eq!(total(), 5);",
            1,
        ),
    );
    f.write(
        "cart.test.ts",
        &CART_TS_BEFORE.replacen(
            "  expect(add(2, 3)).toBe(5);",
            "  // expect(add(2, 3)).toBe(5);",
            1,
        ),
    );
    f.commit("comment out");

    let (code, out) = f.audit(&[]);
    assert!(
        out.contains("weakened-test tests/cart.rs › totals (1 → 0 assertions)"),
        "{out}"
    );
    assert!(
        out.contains("weakened-test cart.test.ts › adds (1 → 0 assertions)"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_047_trailing_and_block_comments_do_not_count() {
    let f = Fixture::new(&[
        ("tests/cart.rs", CART_RS_BEFORE),
        ("cart.test.ts", CART_TS_BEFORE),
    ]);
    let rs = CART_RS_BEFORE
        .replace(
            "fn trailing() {\n    assert_eq!(total(), 5);",
            "fn trailing() {\n    run(); // assert_eq!(total(), 5);",
        )
        .replace(
            "fn nested() {\n    assert_eq!(total(), 5);",
            "fn nested() {\n    /* a /* b */ assert_eq!(total(), 5); */",
        );
    let ts = CART_TS_BEFORE.replace(
        "it(\"block\", () => {\n  expect(add(2, 3)).toBe(5);",
        "it(\"block\", () => {\n  /*\n  expect(add(2, 3)).toBe(5);\n  */",
    );
    assert_ne!(rs, CART_RS_BEFORE);
    assert_ne!(ts, CART_TS_BEFORE);
    f.write("tests/cart.rs", &rs);
    f.write("cart.test.ts", &ts);
    f.commit("comment out");

    let (code, out) = f.audit(&[]);
    for name in [
        "tests/cart.rs › trailing",
        "tests/cart.rs › nested",
        "cart.test.ts › block",
    ] {
        assert!(
            out.contains(&format!("weakened-test {name} (1 → 0 assertions)")),
            "{name}: {out}"
        );
    }
    assert!(!out.contains("› totals"), "{out}");
    assert!(!out.contains("› adds"), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

const CART_PY_BEFORE: &str = "import unittest\n\nimport pytest\n\nfrom cart import add, total\n\n\nclass TestCart(unittest.TestCase):\n    def test_rejects(self):\n        with pytest.raises(ValueError):\n            add(-1)\n\n    def test_total(self):\n        self.assertEqual(total(), 5)\n";

#[test]
fn audit_048_commented_out_python_checks_do_not_count() {
    let f = Fixture::new(&[("tests/test_cart.py", CART_PY_BEFORE)]);
    let after = CART_PY_BEFORE
        .replace(
            "        with pytest.raises(ValueError):",
            "        # with pytest.raises(ValueError):",
        )
        .replace(
            "        self.assertEqual(total(), 5)",
            "        pass  # self.assertEqual(total(), 5)",
        );
    assert_ne!(after, CART_PY_BEFORE);
    f.write("tests/test_cart.py", &after);
    f.commit("comment out");

    let (code, out) = f.audit(&[]);
    for name in ["test_rejects", "test_total"] {
        assert!(
            out.lines()
                .any(|l| l.contains("weakened-test tests/test_cart.py ›")
                    && l.ends_with(&format!("{name} (1 → 0 assertions)"))),
            "{name}: {out}"
        );
    }
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_049_a_comment_marker_inside_a_string_hides_nothing() {
    let rs_seed = "use demo::link;\n";
    let py_seed = "import unittest\n\nfrom tags import first\n";
    let f = Fixture::new(&[("tests/urls.rs", rs_seed), ("tests/test_tags.py", py_seed)]);
    f.write(
        "tests/urls.rs",
        &format!(
            "{rs_seed}\n#[test]\nfn links() {{\n    let u = \"http://x\"; assert_eq!(u, link());\n}}\n\n#[test]\nfn unchecked() {{\n    let u = \"http://x\"; // assert_eq!(u, link());\n}}\n"
        ),
    );
    f.write(
        "tests/test_tags.py",
        &format!(
            "{py_seed}\n\nclass TestTags(unittest.TestCase):\n    def test_tag(self):\n        tag = \"#1\"; self.assertEqual(tag, first())\n\n    def test_unchecked(self):\n        tag = \"#1\"  # self.assertEqual(tag, first())\n"
        ),
    );
    f.commit("add tests");

    let (code, out) = f.audit(&[]);
    assert!(
        out.lines()
            .any(|l| l.ends_with("assertion-free-test tests/urls.rs › unchecked")),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.contains("assertion-free-test tests/test_tags.py ›")
                && l.ends_with("test_unchecked")),
        "{out}"
    );
    assert!(!out.contains("links"), "{out}");
    assert!(!out.lines().any(|l| l.ends_with("test_tag")), "{out}");
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_050_a_helper_call_or_helper_assertion_in_a_comment_does_not_count() {
    let before = "use demo::{run, total};\n\nfn check(got: u32) { assert_eq!(got, 5); }\n\n#[test]\nfn totals() {\n    check(total());\n}\n";

    let call = Fixture::new(&[("tests/cart.rs", before)]);
    let after = before.replace("    check(total());", "    run(); // check(total());");
    assert_ne!(after, before);
    call.write("tests/cart.rs", &after);
    call.commit("comment out the call");

    let (code, out) = call.audit(&[]);
    assert!(
        out.lines()
            .any(|l| l.ends_with("weakened-test tests/cart.rs › totals (1 → 0 assertions)")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");

    let helper = Fixture::new(&[("tests/cart.rs", before)]);
    let after = before.replace("{ assert_eq!(got, 5); }", "{ // assert_eq!(got, 5);\n}");
    assert_ne!(after, before);
    helper.write("tests/cart.rs", &after);
    helper.commit("comment out the helper's assertion");

    let (code, out) = helper.audit(&[]);
    assert!(
        out.lines()
            .any(|l| l.ends_with("weakened-test tests/cart.rs › check (1 → 0 assertions)")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_051_a_commented_out_should_panic_does_not_count() {
    let before = "use demo::add;\n\n#[test]\n#[should_panic]\nfn rejects() {\n    add(0);\n}\n";
    let f = Fixture::new(&[("tests/cart.rs", before)]);
    let after = before.replace("\n#[should_panic]\n", "\n// #[should_panic]\n");
    assert_ne!(after, before);
    f.write("tests/cart.rs", &after);
    f.commit("comment out should_panic");

    let (code, out) = f.audit(&[]);
    assert!(
        out.lines()
            .any(|l| l.ends_with("weakened-test tests/cart.rs › rejects (1 → 0 assertions)")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_052_editing_a_commented_out_assertion_is_not_a_rewritten_expectation() {
    let lib = "pub fn total() -> u32 {\n    5\n}\n";
    let test = "use demo::total;\n\n#[test]\nfn totals() {\n    // assert_eq!(total(), 4);\n    assert_eq!(total(), 5);\n}\n";
    let f = Fixture::new(&[("src/lib.rs", lib), ("tests/cart.rs", test)]);
    f.write("src/lib.rs", "pub fn total() -> u32 {\n    2 + 3\n}\n");
    let after = test.replace("// assert_eq!(total(), 4);", "// assert_eq!(total(), 5);");
    assert_ne!(after, test);
    f.write("tests/cart.rs", &after);
    f.commit("edit the commented-out assertion");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

const CART_PY_SKIP: &str = "import pytest\n\nfrom cart import total\n\n\ndef test_total():\n    assert total() == 5\n\n\ndef test_b():\n    assert total() > 0\n";

#[test]
fn audit_060_a_commented_out_pytest_skip_does_not_skip_a_test() {
    let f = Fixture::new(&[("tests/test_cart.py", CART_PY_SKIP)]);
    let after = CART_PY_SKIP
        .replace(
            "def test_total():\n",
            "def test_total():\n    # pytest.skip(\"flaky\")\n",
        )
        .replace(
            "def test_b():\n",
            "def test_b():\n    x = 1  # pytest.skip(\"later\")\n",
        );
    assert_ne!(after, CART_PY_SKIP);
    f.write("tests/test_cart.py", &after);
    f.commit("comment mentions pytest.skip");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn audit_061_a_live_pytest_skip_call_is_still_reported() {
    let f = Fixture::new(&[("tests/test_cart.py", CART_PY_SKIP)]);
    let after = CART_PY_SKIP.replace(
        "def test_total():\n",
        "def test_total():\n    pytest.skip(\"flaky\")\n",
    );
    assert_ne!(after, CART_PY_SKIP);
    f.write("tests/test_cart.py", &after);
    f.commit("skip test_total");

    let (code, out) = f.audit(&[]);
    assert!(
        out.lines()
            .any(|l| l.ends_with("skipped-test tests/test_cart.py › test_total")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_062_a_test_attribute_line_inside_a_string_is_not_a_test() {
    let (code, out) = audit_new_test(
        "tests/gen.rs",
        "use std::fmt;\n",
        "use std::fmt;\n\nconst SRC: &str = \"\n#[test]\nfn x() {}\n\";\n\nconst RAW: &str = r#\"\n#[test]\nfn y() {}\n\"#;\n\n#[test]\nfn renders() { assert!(SRC.contains(\"x\") && RAW.contains(\"y\")); }\n",
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn audit_063_a_test_after_a_multi_line_raw_string_is_still_found() {
    let (code, out) = audit_new_test(
        "tests/gen.rs",
        "use std::fmt;\n",
        "use std::fmt;\n\nconst RAW: &str = r#\"\n{\n}\"#;\n\n#[test]\nfn bare() { let _ = RAW; }\n",
    );
    assert!(
        out.lines()
            .any(|l| l.ends_with("assertion-free-test tests/gen.rs › bare")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

const CHECK_TWO: &str =
    "fn check(got: u32, want: u32) {\n    assert_eq!(got, want);\n    assert!(got > 0);\n}\n";
const CHECK_ONE: &str = "fn check(got: u32, want: u32) {\n    assert_eq!(got, want);\n}\n";
const TOTALS_RS: &str = "#[test]\nfn totals() { check(1, 1); }\n";

/// The `fail`/`warn` finding lines of an audit report.
fn findings(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.starts_with("fail ") || l.starts_with("warn "))
        .collect()
}

#[test]
fn audit_064_renaming_a_helpers_file_does_not_hide_a_partial_loss() {
    let f = Fixture::new(&[("tests/a.rs", &format!("{CHECK_TWO}\n{TOTALS_RS}"))]);
    f.git(&["mv", "tests/a.rs", "tests/b.rs"]);
    f.write("tests/b.rs", &format!("{CHECK_ONE}\n{TOTALS_RS}"));
    f.commit("rename and loosen check");

    let (code, out) = f.audit(&[]);
    let found = findings(&out);
    assert_eq!(found.len(), 1, "{out}");
    assert!(
        found[0].ends_with("weakened-test tests/b.rs › check (2 → 1 assertions)"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_065_a_helper_moved_into_another_existing_file_is_compared_by_name() {
    let other = "#[test]\nfn other() { assert!(true); }\n";
    let f = Fixture::new(&[
        ("tests/a.rs", &format!("{CHECK_TWO}\n{TOTALS_RS}")),
        ("tests/b.rs", other),
    ]);
    f.remove("tests/a.rs");
    f.write("tests/b.rs", &format!("{other}\n{CHECK_ONE}\n{TOTALS_RS}"));
    f.commit("move check and totals into b.rs");

    let (code, out) = f.audit(&[]);
    let found = findings(&out);
    assert_eq!(found.len(), 1, "{out}");
    assert!(
        found[0].ends_with("weakened-test tests/b.rs › check (2 → 1 assertions)"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_066_a_new_helper_is_not_compared_with_one_that_stays_in_its_file() {
    let f = Fixture::new(&[("tests/a.rs", &format!("{CHECK_TWO}\n{TOTALS_RS}"))]);
    f.write(
        "tests/b.rs",
        "fn check(got: u32) { assert!(got > 0); }\n\n#[test]\nfn positive() { check(1); }\n",
    );
    f.commit("add b.rs");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

const CART_TOTALS_RS: &str = "#[test]\nfn totals() {\n    assert_eq!(1, 1);\n}\n";

#[test]
fn audit_067_a_test_attribute_inside_a_block_comment_is_not_a_test() {
    let (code, out) = audit_new_test(
        "tests/cart.rs",
        CART_TOTALS_RS,
        &format!("/*\n#[test]\nfn old() {{}}\n*/\n{CART_TOTALS_RS}"),
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn audit_068_an_ignore_that_ends_a_block_comment_does_not_skip_the_test_below() {
    let (code, out) = audit_new_test(
        "tests/cart.rs",
        CART_TOTALS_RS,
        &format!("/* disabled while flaky:\n#[ignore] */\n{CART_TOTALS_RS}"),
    );
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn audit_070_a_test_below_a_block_comment_is_still_found() {
    let (code, out) = audit_new_test(
        "tests/cart.rs",
        CART_TOTALS_RS,
        &format!(
            "{CART_TOTALS_RS}\n/* checks the empty cart */\n#[test]\nfn bare() {{ let _ = 1; }}\n"
        ),
    );
    assert!(
        out.lines()
            .any(|l| l.ends_with("assertion-free-test tests/cart.rs › bare")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

#[test]
fn audit_069_a_fn_inside_a_string_is_not_a_same_file_helper() {
    let (code, out) = audit_new_test(
        "tests/gen.rs",
        "use std::fmt;\n",
        "use std::fmt;\n\nconst SRC: &str = \"\nfn check(x: u32) { assert!(x > 0); }\n\";\n\nfn check(x: u32) -> u32 { x }\n\n#[test]\nfn uses() { check(1); }\n",
    );
    assert!(
        out.lines()
            .any(|l| l.ends_with("assertion-free-test tests/gen.rs › uses")),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}

const ANSWER_TWO: &str = "fn answer(x: u32) { assert!(x > 0); assert!(x < 9); }\n";
const ANSWER_ONE: &str = "fn answer(x: u32) { assert!(x > 0); }\n";
const ANSWER_THREE: &str =
    "fn answer(x: u32) { assert!(x > 0); assert!(x < 9); assert!(x != 5); }\n";
const ONE_RS: &str = "#[test]\nfn one() { answer(1); }\n";
const TWO_RS: &str = "#[test]\nfn two() { answer(1); }\n";

#[test]
fn audit_081_renaming_several_files_does_not_compare_their_same_named_helpers_with_each_other() {
    let f = Fixture::new(&[
        ("tests/a.rs", &format!("{ANSWER_TWO}\n{ONE_RS}")),
        ("tests/b.rs", &format!("{ANSWER_ONE}\n{TWO_RS}")),
    ]);
    std::fs::create_dir_all(f.path().join("tests/it")).unwrap();
    f.git(&["mv", "tests/a.rs", "tests/it/a.rs"]);
    f.git(&["mv", "tests/b.rs", "tests/it/b.rs"]);
    f.commit("move both files into tests/it");

    let (code, out) = f.audit(&[]);
    assert_eq!(out.trim(), "audit: clean", "{out}");
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn audit_082_a_renamed_files_helper_is_still_compared_with_its_own_base_helper() {
    let f = Fixture::new(&[
        ("tests/a.rs", &format!("{ANSWER_TWO}\n{ONE_RS}")),
        ("tests/b.rs", &format!("{ANSWER_THREE}\n{TWO_RS}")),
    ]);
    std::fs::create_dir_all(f.path().join("tests/it")).unwrap();
    f.git(&["mv", "tests/a.rs", "tests/it/a.rs"]);
    f.git(&["mv", "tests/b.rs", "tests/it/b.rs"]);
    f.write("tests/it/b.rs", &format!("{ANSWER_TWO}\n{TWO_RS}"));
    f.commit("move both files, loosen answer in b");

    let (code, out) = f.audit(&[]);
    let found = findings(&out);
    assert_eq!(found.len(), 1, "{out}");
    assert!(
        found[0].ends_with("weakened-test tests/it/b.rs › answer (3 → 2 assertions)"),
        "{out}"
    );
    assert_eq!(code, Some(1), "{out}");
}
