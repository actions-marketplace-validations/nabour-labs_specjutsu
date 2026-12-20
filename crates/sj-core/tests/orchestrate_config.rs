//! CONF scenarios from specjutsu/changes/orchestrate-settings: the `[orchestrate]` table.

use sj_core::config::{self, Config};

fn load_text(text: &str) -> anyhow::Result<Config> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(config::FILE), text).unwrap();
    config::load(dir.path())
}

fn err_text(text: &str) -> String {
    format!("{:#}", load_text(text).unwrap_err())
}

const SCHEMA_ONLY: &str = "schema = 1\n";

// spec: CONF-075
#[test]
fn conf_075_usage_is_off_when_the_table_is_absent() {
    let c = load_text(SCHEMA_ONLY).unwrap();
    assert!(!c.orchestrate.usage);
    assert_eq!(c.orchestrate.token_budget, None);
    assert_eq!(c.orchestrate.backlog, None);
    assert_eq!(c.orchestrate.issue_label, None);
}

// spec: CONF-076
#[test]
fn conf_076_usage_must_be_true_or_false() {
    assert_eq!(
        err_text(&format!("{SCHEMA_ONLY}\n[orchestrate]\nusage = \"yes\"\n")),
        "specjutsu.toml: orchestrate.usage must be true or false, got \"yes\""
    );
}

// spec: CONF-077
#[test]
fn conf_077_a_token_budget_needs_usage() {
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\ntoken_budget = 2000000\n"
        )),
        "specjutsu.toml: orchestrate.token_budget needs usage = true"
    );
}

// spec: CONF-078
#[test]
fn conf_078_a_token_budget_is_a_positive_whole_number() {
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\nusage = true\ntoken_budget = 0\n"
        )),
        "specjutsu.toml: orchestrate.token_budget must be a whole number of at least 1, got 0"
    );
}

// spec: CONF-079
#[test]
fn conf_079_an_empty_issue_label_is_an_error() {
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\nissue_label = \"\"\n"
        )),
        "specjutsu.toml: orchestrate.issue_label must not be empty"
    );
}
