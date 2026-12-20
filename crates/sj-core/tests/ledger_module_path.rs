//! LEDGER-031: the module path is derived from a test's file
//! (specjutsu/changes/ids-rebase-followups).

use std::path::Path;

use sj_core::ledger::module_path;

#[test]
fn ledger_031_a_module_path_is_derived_from_the_tests_file() {
    let derived: Vec<Option<String>> = [
        "tests/it/mult.rs",
        "crates/core/src/a/b.rs",
        "src/a/mod.rs",
        "src/lib.rs",
        "tests/it/main.rs",
        "scripts/check.rs",
    ]
    .iter()
    .map(|f| module_path(Path::new(f)))
    .collect();

    assert_eq!(
        derived,
        vec![
            Some("mult".to_string()),
            Some("a::b".to_string()),
            Some("a".to_string()),
            None,
            None,
            None,
        ]
    );
}
