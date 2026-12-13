//! TRACE-030, TRACE-031, TRACE-033..036 from specjutsu/changes/language-neutral-test-discovery:
//! `sj trace` reads tests in languages without a dedicated reader inside a `junit` suite.
//!
//! Fixture sources are built from single-line strings so no line of this file starts with a
//! `spec:` comment that specjutsu's own trace would read.

use std::path::Path;

use assert_cmd::Command;
use serde_json::Value;

const CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = []\n\n\
                      [[package.suite]]\nrunner = \"junit\"\n\
                      tests = [\"**/*_test.go\", \"spec/**/*.rb\", \"test/**/*.lua\", \"src/test/**/*.kt\"]\n\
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
