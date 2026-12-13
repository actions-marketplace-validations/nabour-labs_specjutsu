//! `testscan::functions`: function definitions with their extents.

use std::path::Path;

use sj_core::testscan::{functions, FnDef};

fn rust(src: &str) -> Vec<FnDef> {
    functions(Path::new("tests/a.rs"), src)
}

#[test]
fn a_body_less_fn_ends_at_its_semicolon() {
    let src = "trait Checker {\n    fn check(&self, x: [u8; 4]);\n}\n\nfn verify() {\n    assert!(true);\n}\n";
    let fns = rust(src);
    let check = fns.iter().find(|f| f.name == "check").unwrap();
    assert_eq!((check.line, check.end_line), (2, 2));
    let verify = fns.iter().find(|f| f.name == "verify").unwrap();
    assert_eq!((verify.line, verify.end_line), (5, 7));
}

#[test]
fn const_and_extern_fns_are_listed() {
    let src = "const fn a() -> u8 { 1 }\nextern \"C\" fn b() {}\npub const unsafe extern \"C\" fn c() {}\n";
    let names: Vec<String> = rust(src).into_iter().map(|f| f.name).collect();
    assert_eq!(names, ["a", "b", "c"]);
}

#[test]
fn name_end_is_just_past_the_declared_name() {
    let src = "async fn a() { assert!(true); }\n";
    let f = &rust(src)[0];
    assert_eq!(&src[f.name_end..f.name_end + 2], "()");
}

fn extent(fns: &[FnDef], name: &str) -> (usize, usize) {
    let f = fns
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("no function {name} in {fns:?}"));
    (f.line, f.end_line)
}

#[test]
fn python_methods_nested_defs_and_triple_quoted_strings_have_their_extents() {
    let src = "class Checks:\n    def check(self, got):\n        assert got\n\n    async def run(self):\n        def inner(x):\n            return x\n        data = \"\"\"\nnot code\n\"\"\"\n        self.check(inner(data))\n\ndef after():\n    pass\n";
    let fns = functions(Path::new("tests/test_a.py"), src);
    assert_eq!(extent(&fns, "check"), (2, 3));
    assert_eq!(extent(&fns, "run"), (5, 11));
    assert_eq!(extent(&fns, "inner"), (6, 7));
    assert_eq!(extent(&fns, "after"), (13, 14));
    let check = fns.iter().find(|f| f.name == "check").unwrap();
    assert_eq!(
        &src.lines().nth(1).unwrap()[check.name_end..],
        "(self, got):"
    );
}

#[test]
fn js_function_declarations_arrows_and_function_expressions_have_their_extents() {
    let src = "async function check(got, want) {\n  expect(got).toBe(want)\n}\n\nconst same = (a, b) => {\n  expect(a).toEqual(b)\n}\n\nlet near = (a, b) =>\n  expect(Math.abs(a - b) < 1).toBe(true)\n\nvar eq = function (a, b) {\n  assert.equal(a, b)\n}\n\nit(\"x\", () => { check(1, 1) })\n";
    let fns = functions(Path::new("src/a.test.ts"), src);
    assert_eq!(extent(&fns, "check"), (1, 3));
    assert_eq!(extent(&fns, "same"), (5, 7));
    assert_eq!(extent(&fns, "near"), (9, 10));
    assert_eq!(extent(&fns, "eq"), (12, 14));
    let same = fns.iter().find(|f| f.name == "same").unwrap();
    assert_eq!(
        &src.lines().nth(4).unwrap()[same.name_end..],
        " = (a, b) => {"
    );
}

#[test]
fn a_pytest_test_with_a_multi_line_signature_keeps_its_body() {
    let src = "def test_total(\n    cart,\n    tax,\n):\n    assert cart.total() == tax\n\n\ndef test_other():\n    assert True\n";
    let tests = sj_core::testscan::scan_python(Path::new("tests/test_cart.py"), src);
    assert_eq!((tests[0].line, tests[0].end_line), (1, 5));
    assert_eq!((tests[1].line, tests[1].end_line), (8, 9));
}

#[test]
fn a_bodiless_js_declaration_ends_on_its_own_line() {
    let src = "declare function setup(x: number): void\n\nit(\"a\", () => { expect(1).toBe(1) })\n";
    let fns = functions(Path::new("src/a.test.ts"), src);
    assert_eq!(extent(&fns, "setup"), (1, 1));
}

#[test]
fn an_unbalanced_pytest_signature_does_not_run_to_the_end_of_the_file() {
    let src = "def test_a(x=\"\"\"(\n\"\"\"):\n    pass\n\ndef test_b():\n    assert True\n";
    let tests = sj_core::testscan::scan_python(Path::new("tests/test_cart.py"), src);
    assert_eq!(tests[0].name, "test_a");
    assert_eq!((tests[0].line, tests[0].end_line), (1, 1));
}

#[test]
fn an_uninitialised_typed_let_is_not_bound_to_the_next_statement() {
    let src = "let setup: () => void\nbeforeEach(() => { setup = () => {} })\nconst verify = () => { expect(1).toBe(1) }\nit(\"b\", () => { setup() })\n";
    let names: Vec<String> = functions(Path::new("src/a.test.ts"), src)
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(names, ["verify"]);
}
