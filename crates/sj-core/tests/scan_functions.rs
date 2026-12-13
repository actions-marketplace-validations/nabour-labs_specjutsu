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
