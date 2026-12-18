//! TRACE-030..041, AUDIT-028..029 and AUDIT-038..045 from specjutsu/changes/language-neutral-test-discovery:
//! `sj trace` reads tests in languages without a dedicated reader inside a `junit` suite, and
//! `sj audit` counts their assertions.
//!
//! Fixture sources are built from single-line strings so no line of this file starts with a
//! `spec:` comment that specjutsu's own trace would read.

use std::path::Path;
use std::process::Command as Std;

use assert_cmd::Command;
use serde_json::Value;

const CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = []\n\n\
                      [[package.suite]]\nrunner = \"junit\"\n\
                      tests = [\"**/*_test.go\", \"spec/**/*.rb\", \"test/**/*.lua\", \"src/test/**/*.kt\", \"Tests/**/*.swift\"]\n\
                      command = \"true\"\nreport = \"report.xml\"\n";

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// A project with one junit suite, scenarios PAY-001..PAY-008, and the given test files.
fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "specjutsu.toml", CONFIG);
    std::fs::create_dir_all(r.join("specjutsu/changes")).unwrap();
    let mut spec = String::from("## Requirements\n\n### Requirement: Pay\nThe system SHALL pay.\n");
    for n in 1..=8 {
        spec.push_str(&format!(
            "\n#### Scenario: PAY-00{n} Case {n}\n- **WHEN** x\n- **THEN** y\n"
        ));
    }
    write(r, "specjutsu/specs/pay/spec.md", &spec);
    for (rel, content) in files {
        write(r, rel, content);
    }
    dir
}

fn trace_json(root: &Path) -> Value {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--json", "--root"])
        .arg(root)
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)))
}

/// The tests linked to `id`, as (name, file).
fn linked(v: &Value, id: &str) -> Vec<(String, String)> {
    v["mapped"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["id"] == id)
        .flat_map(|m| m["tests"].as_array().unwrap().iter())
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_string(),
                t["file"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// Every test in the trace (mapped and orphaned) from `file`, by name.
fn tests_in(v: &Value, file: &str) -> Vec<String> {
    let mapped = v["mapped"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["tests"].as_array().unwrap().iter());
    let orphans = v["orphans"].as_array().unwrap().iter().map(|o| &o["test"]);
    mapped
        .chain(orphans)
        .filter(|t| t["file"] == file)
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn trace_030_a_spec_comment_links_a_go_test() {
    let go = [
        "package pay",
        "",
        "import \"testing\"",
        "",
        "// Refunds.",
        "",
        "// spec: PAY-001",
        "func TestRefund(t *testing.T) {",
        "}",
        "",
    ]
    .join("\n");
    let dir = project(&[("pay/refund_test.go", &go)]);
    let v = trace_json(dir.path());
    let pay = v["mapped"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "PAY-001")
        .unwrap_or_else(|| panic!("PAY-001 not mapped: {v}"));
    let t = &pay["tests"][0];
    assert_eq!(t["name"], "TestRefund");
    assert_eq!(t["file"], "pay/refund_test.go");
    assert_eq!(t["line"], 8);
    assert_eq!(t["suite"], "junit");
}

#[test]
fn trace_031_any_comment_marker_introduces_a_spec_comment() {
    let rb = "# spec: PAY-002\ndef test_refund\nend\n";
    let lua = "-- spec: PAY-003\nfunction test_refund()\nend\n";
    let dir = project(&[("spec/refund.rb", rb), ("test/refund.lua", lua)]);
    let v = trace_json(dir.path());
    assert_eq!(
        linked(&v, "PAY-002"),
        vec![("test_refund".to_string(), "spec/refund.rb".to_string())]
    );
    assert_eq!(
        linked(&v, "PAY-003"),
        vec![("test_refund".to_string(), "test/refund.lua".to_string())]
    );
}

#[test]
fn trace_032_ids_in_a_configured_test_name_pattern() {
    let rb = "describe Refund do\n  it \"PAY-004 refunds the charge\" do\n    refund\n  end\nend\n";
    let dir = project(&[("spec/refund_spec.rb", rb)]);
    let config = CONFIG.replace(
        "command = ",
        r#"test_pattern = '^\s*it\s+"([^"]+)"'
command = "#,
    );
    write(dir.path(), "specjutsu.toml", &config);
    let v = trace_json(dir.path());
    assert_eq!(
        linked(&v, "PAY-004"),
        vec![(
            "PAY-004 refunds the charge".to_string(),
            "spec/refund_spec.rb".to_string()
        )]
    );
}

#[test]
fn trace_033_an_id_in_a_go_tests_name_links_it() {
    let go = "package pay\n\nfunc TestPAY_005_partial(t *testing.T) {\n}\n";
    let dir = project(&[("pay/refund_test.go", go)]);
    let v = trace_json(dir.path());
    assert_eq!(
        linked(&v, "PAY-005"),
        vec![(
            "TestPAY_005_partial".to_string(),
            "pay/refund_test.go".to_string()
        )]
    );
}

#[test]
fn trace_034_annotations_between_the_comment_and_the_test_keep_the_link() {
    let kt =
        "class RefundTest {\n    // spec: PAY-006\n    @Test\n    fun refundsTwice() {\n    }\n}\n";
    let dir = project(&[("src/test/kotlin/RefundTest.kt", kt)]);
    let v = trace_json(dir.path());
    assert_eq!(
        linked(&v, "PAY-006"),
        vec![(
            "refundsTwice".to_string(),
            "src/test/kotlin/RefundTest.kt".to_string()
        )]
    );
}

#[test]
fn trace_035_code_between_the_comment_and_the_test_breaks_the_link() {
    // A sibling test directly under its comment shows the file is read.
    let go = "package pay\n\n// spec: PAY-007\nvar fixture = 1\nfunc TestRefund(t *testing.T) {\n}\n\n// spec: \
              PAY-008\nfunc TestRefundTwice(t *testing.T) {\n}\n";
    let dir = project(&[("pay/refund_test.go", go)]);
    let v = trace_json(dir.path());
    assert_eq!(linked(&v, "PAY-007"), Vec::<(String, String)>::new(), "{v}");
    assert_eq!(
        linked(&v, "PAY-008"),
        vec![(
            "TestRefundTwice".to_string(),
            "pay/refund_test.go".to_string()
        )]
    );
}

#[test]
fn trace_036_functions_without_an_id_are_not_tests() {
    // A sibling file in the same suite with an ID shows the suite's files are read.
    let go =
        "package pay\n\nfunc helper() int {\n\treturn 1\n}\n\nfunc TestRefund(t *testing.T) {\n}\n";
    let other = "package pay\n\nfunc TestPAY_004_x(t *testing.T) {\n}\n";
    let dir = project(&[("pay/refund_test.go", go), ("pay/other_test.go", other)]);
    let v = trace_json(dir.path());
    assert_eq!(
        tests_in(&v, "pay/refund_test.go"),
        Vec::<String>::new(),
        "{v}"
    );
    assert_eq!(
        tests_in(&v, "pay/other_test.go"),
        vec!["TestPAY_004_x".to_string()]
    );
}

fn git(root: &Path, args: &[&str]) {
    let out = Std::new("git")
        .arg("-C")
        .arg(root)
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
}

/// `sj audit --base main` on a change that adds `files` to [`project`]; returns its output.
fn audit_adding(files: &[(&str, &str)]) -> String {
    audit_adding_status(files).0
}

/// [`audit_adding`] with the exit code.
fn audit_adding_status(files: &[(&str, &str)]) -> (String, Option<i32>) {
    audit_changing(&[], files)
}

/// `sj audit --base main` on a change from [`project`] with `base` files to `head` files;
/// returns its output and exit code.
fn audit_changing(base: &[(&str, &str)], head: &[(&str, &str)]) -> (String, Option<i32>) {
    let dir = project(base);
    let r = dir.path();
    git(r, &["init", "-q", "-b", "main"]);
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "init"]);
    git(r, &["checkout", "-q", "-b", "feature"]);
    for (rel, content) in head {
        write(r, rel, content);
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "change"]);
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["audit", "--base", "main", "--root"])
        .arg(r)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (text, out.status.code())
}

#[test]
fn trace_037_a_generic_tests_body_runs_until_the_next_declaration() {
    let go = [
        "// spec: PAY-001",
        "func TestRefund(t *testing.T) {",
        "got := refund(5)",
        "assert.Equal(t, 5, got)",
        "}",
        "",
        "// spec: PAY-002",
        "func TestVoid(t *testing.T) {",
        "void(5)",
        "}",
        "",
    ]
    .join("\n");
    let out = audit_adding(&[("pay/refund_test.go", &go)]);
    assert!(
        out.contains("assertion-free-test pay/refund_test.go › TestVoid"),
        "{out}"
    );
    assert!(!out.contains("TestRefund"), "{out}");
}

#[test]
fn trace_038_lowercase_name_segments_carry_no_id() {
    // A sibling file in the same suite, its test directly under a spec comment and with no
    // assertion, shows that trace and audit both read the suite's Ruby files.
    let rb = "def test_refund_2\n  refund(2)\nend\n\ndef helper_v_2\n  2\nend\n";
    let other = "# spec: PAY-005\ndef test_refund\n  refund(1)\nend\n";
    let files = [("spec/refund.rb", rb), ("spec/other.rb", other)];
    let dir = project(&files);
    let v = trace_json(dir.path());
    assert_eq!(tests_in(&v, "spec/refund.rb"), Vec::<String>::new(), "{v}");
    assert_eq!(
        linked(&v, "PAY-005"),
        vec![("test_refund".to_string(), "spec/other.rb".to_string())],
        "{v}"
    );
    let out = audit_adding(&files);
    assert!(!out.contains("spec/refund.rb"), "{out}");
    assert!(
        out.contains("assertion-free-test spec/other.rb › test_refund"),
        "{out}"
    );
}

#[test]
fn trace_039_an_annotation_on_the_declaration_line_keeps_the_link() {
    let kt = "// spec: PAY-001\n@Test fun refundsFive() { refund(5) }\nfun other() { refund(6) }\n";
    let dir = project(&[("src/test/kotlin/RefundTest.kt", kt)]);
    let v = trace_json(dir.path());
    assert_eq!(
        linked(&v, "PAY-001"),
        vec![(
            "refundsFive".to_string(),
            "src/test/kotlin/RefundTest.kt".to_string()
        )],
        "{v}"
    );
    assert_eq!(
        tests_in(&v, "src/test/kotlin/RefundTest.kt"),
        ["refundsFive"],
        "{v}"
    );
}

#[test]
fn trace_040_an_annotated_declaration_the_pattern_misses_breaks_the_link() {
    for decl in [
        "@Test fun `refunds five`() { refund(5) }",
        "@Test private fun refundsFive() { refund(5) }",
        "#[Test] public function refundsFive() { refund(5); }",
    ] {
        let kt = format!("// spec: PAY-001\n{decl}\nfun other() {{\n}}\n");
        // A sibling test directly under its comment shows the suite's Kotlin files are read.
        let control = "// spec: PAY-002\nfun voidsFive() {\n}\n";
        let dir = project(&[
            ("src/test/kotlin/RefundTest.kt", &kt),
            ("src/test/kotlin/VoidTest.kt", control),
        ]);
        let v = trace_json(dir.path());
        assert_eq!(
            linked(&v, "PAY-001"),
            Vec::<(String, String)>::new(),
            "{decl}: {v}"
        );
        assert_eq!(
            linked(&v, "PAY-002"),
            vec![(
                "voidsFive".to_string(),
                "src/test/kotlin/VoidTest.kt".to_string()
            )]
        );
    }
}

#[test]
fn trace_041_brackets_inside_annotation_arguments_keep_the_link() {
    let kt = [
        "// spec: PAY-001",
        "@DisplayName(\"refund :) (five)\") @Tag(name(1)) // slow",
        "#[Group(\"a]\")]",
        "fun refundsFive() {",
        "}",
        "",
    ]
    .join("\n");
    let dir = project(&[("src/test/kotlin/RefundTest.kt", &kt)]);
    let v = trace_json(dir.path());
    assert_eq!(
        linked(&v, "PAY-001"),
        vec![(
            "refundsFive".to_string(),
            "src/test/kotlin/RefundTest.kt".to_string()
        )],
        "{v}"
    );
}

#[test]
fn audit_028_go_testing_failures_count_as_assertions() {
    let go = "// spec: PAY-001\nfunc TestRefund(t *testing.T) {\n\tif got := refund(5); got != 5 { t.Errorf(\"got %d\", got) }\n}\n";
    let (out, code) = audit_adding_status(&[("pay/refund_test.go", go)]);
    assert!(out.contains("audit: clean"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    // Control: the same suite with an unchecked sibling is reported, so the clean result above
    // comes from counting `t.Errorf`, not from the Go file going unread.
    let control = "// spec: PAY-002\nfunc TestVoid(t *testing.T) {\n\tvoid(5)\n}\n";
    let out = audit_adding(&[("pay/refund_test.go", go), ("pay/void_test.go", control)]);
    assert!(
        out.contains("assertion-free-test pay/void_test.go › TestVoid"),
        "{out}"
    );
    assert!(!out.contains("TestRefund"), "{out}");
}

#[test]
fn audit_029_ruby_and_kotlin_assertions_count() {
    let rb = "# spec: PAY-002\ndef test_refund\n  assert_equal 5, refund(5)\nend\n";
    let kt = "// spec: PAY-003\n@Test\nfun refundsFive() {\n    assertEquals(5, refund(5))\n}\n";
    let files = [("spec/refund.rb", rb), ("src/test/RefundTest.kt", kt)];
    let (out, code) = audit_adding_status(&files);
    assert!(out.contains("audit: clean"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    // Control: unchecked siblings in both languages are reported, so the clean result above
    // comes from counting the assertions, not from the files going unread.
    let rb_control = "# spec: PAY-004\ndef test_void\n  void(5)\nend\n";
    let kt_control = "// spec: PAY-005\n@Test\nfun voidsFive() {\n    void(5)\n}\n";
    let out = audit_adding(&[
        files[0],
        files[1],
        ("spec/void.rb", rb_control),
        ("src/test/VoidTest.kt", kt_control),
    ]);
    assert!(
        out.contains("assertion-free-test spec/void.rb › test_void"),
        "{out}"
    );
    assert!(
        out.contains("assertion-free-test src/test/VoidTest.kt › voidsFive"),
        "{out}"
    );
    assert!(!out.contains("test_refund"), "{out}");
    assert!(!out.contains("refundsFive"), "{out}");
}

#[test]
fn audit_038_a_tests_own_name_and_comments_are_not_assertions() {
    let kt = "// spec: PAY-006\n@Test fun shouldRefundFive() { refund(5) }\n";
    let go = "// spec: PAY-007\nfunc TestRefund(t *testing.T) {\n\trefund(5)\n\t// TODO: assert the result\n}\n";
    let out = audit_adding(&[("src/test/RefundTest.kt", kt), ("pay/refund_test.go", go)]);
    assert!(
        out.contains("assertion-free-test src/test/RefundTest.kt › shouldRefundFive"),
        "{out}"
    );
    assert!(
        out.contains("assertion-free-test pay/refund_test.go › TestRefund"),
        "{out}"
    );
}

#[test]
fn audit_039_a_swift_expect_counts_as_an_assertion() {
    let swift = "// spec: PAY-001\nfunc refundsFive() {\n    #expect(refund(5) == 5)\n}\n";
    let (out, code) = audit_adding_status(&[("Tests/RefundTests.swift", swift)]);
    assert!(out.contains("audit: clean"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    // Control: an unchecked Swift sibling is reported, so the clean result above comes from
    // counting `#expect`, not from the Swift file going unread.
    let control = "// spec: PAY-002\nfunc voidsFive() {\n    void(5)\n}\n";
    let out = audit_adding(&[
        ("Tests/RefundTests.swift", swift),
        ("Tests/VoidTests.swift", control),
    ]);
    assert!(
        out.contains("assertion-free-test Tests/VoidTests.swift › voidsFive"),
        "{out}"
    );
    assert!(!out.contains("refundsFive"), "{out}");
}

#[test]
fn audit_040_a_tests_own_name_is_not_a_rewritten_expectation() {
    // Control: `refundsFive` has its expected value rewritten in the same change, so the missing
    // finding for `shouldRefund` is not for want of reading the file or the source change.
    let kt = |n: u8| {
        format!(
            "// spec: PAY-001\n@Test fun shouldRefund() {{ refund({n}) }}\n\
             // spec: PAY-002\n@Test fun refundsFive() {{ assertEquals({n}, refund(x)) }}\n"
        )
    };
    let (out, _) = audit_changing(
        &[
            ("src/test/RefundTest.kt", &kt(5)),
            ("src/main/Refund.kt", "fun refund(n: Int) = n\n"),
        ],
        &[
            ("src/test/RefundTest.kt", &kt(6)),
            ("src/main/Refund.kt", "fun refund(n: Int) = n + 0\n"),
        ],
    );
    assert!(
        out.contains("rewritten-expectation src/test/RefundTest.kt › refundsFive: 5 → 6"),
        "{out}"
    );
    assert!(!out.contains("shouldRefund"), "{out}");
}

#[test]
fn audit_041_a_same_file_helper_counts_in_a_go_test() {
    let go = "// spec: PAY-001\nfunc TestRefund(t *testing.T) { checkRefund(t, 5) }\n\n\
              func checkRefund(t *testing.T, n int) {\n\tif refund(n) != n {\n\t\tt.Errorf(\"refund(%d)\", n)\n\t}\n}\n";
    // Control: a test whose same-file helper does not assert is still reported, so the missing
    // finding for `TestRefund` comes from following its helper, not from the file going unread.
    let control = "// spec: PAY-002\nfunc TestVoid(t *testing.T) { runVoid(t, 5) }\n\n\
                   func runVoid(t *testing.T, n int) {\n\tvoid(n)\n}\n";
    let out = audit_adding(&[("pay/refund_test.go", go), ("pay/void_test.go", control)]);
    assert!(
        out.contains("assertion-free-test pay/void_test.go › TestVoid"),
        "{out}"
    );
    assert!(!out.contains("TestRefund"), "{out}");
}

#[test]
fn audit_042_a_same_file_helper_on_the_line_after_a_ruby_def_counts() {
    let rb = "# spec: PAY-001\ndef test_refund\n  check_refund(5)\nend\n\n\
              def check_refund(n)\n  assert_equal n, refund(n)\nend\n";
    // Control: a test whose same-file helper does not assert is still reported, so the missing
    // finding for `test_refund` comes from following its helper.
    let control = "# spec: PAY-002\ndef test_void\n  run_void(5)\nend\n\n\
                   def run_void(n)\n  void(n)\nend\n";
    let out = audit_adding(&[("spec/refund.rb", rb), ("spec/void.rb", control)]);
    assert!(
        out.contains("assertion-free-test spec/void.rb › test_void"),
        "{out}"
    );
    assert!(!out.contains("test_refund"), "{out}");
}

#[test]
fn audit_043_a_private_kotlin_helper_counts_and_its_body_is_not_the_test_above() {
    let kt = "// spec: PAY-001\n@Test fun refundsFive() { checkRefund(5) }\n\
              // spec: PAY-002\n@Test fun refundsQuietly() { refund(6) }\n\
              private fun checkRefund(n: Int) { assertEquals(n, refund(n)) }\n";
    let out = audit_adding(&[("src/test/kotlin/RefundTest.kt", kt)]);
    assert!(
        out.contains("assertion-free-test src/test/kotlin/RefundTest.kt › refundsQuietly"),
        "{out}"
    );
    assert!(!out.contains("refundsFive"), "{out}");
}

#[test]
fn audit_044_a_def_helper_counts_under_a_custom_test_pattern() {
    let config = CONFIG.replace(
        "command = ",
        r#"test_pattern = '^\s*it\s+"([^"]+)"'
command = "#,
    );
    let rb = "it \"PAY-001 refunds five\" do\ncheck_refund(5)\nend\n\
              it \"PAY-002 refunds six\" do\nrefund(6)\nend\n\
              def check_refund(n)\nassert_equal n, refund(n)\nend\n";
    let (out, _) = audit_changing(
        &[("specjutsu.toml", &config)],
        &[("spec/refund_spec.rb", rb)],
    );
    assert!(
        out.contains("assertion-free-test spec/refund_spec.rb › PAY-002 refunds six"),
        "{out}"
    );
    assert!(!out.contains("PAY-001 refunds five"), "{out}");
}

#[test]
fn audit_045_a_lua_local_function_helper_counts_and_its_body_is_not_the_test_above() {
    let lua = "-- spec: PAY-001\nfunction test_refund()\ncheck(5)\nend\n\
               -- spec: PAY-002\nfunction test_quiet()\nrefund(6)\nend\n\
               local function check(n)\nassert(refund(n) == n)\nend\n";
    let out = audit_adding(&[("test/refund.lua", lua)]);
    assert!(
        out.contains("assertion-free-test test/refund.lua › test_quiet"),
        "{out}"
    );
    assert!(!out.contains("test_refund"), "{out}");
}
