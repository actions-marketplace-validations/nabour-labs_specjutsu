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

// spec: CONF-081
#[test]
fn conf_081_the_orchestrators_and_the_features_model_and_effort_are_read() {
    let set = load_text(&format!(
        "{SCHEMA_ONLY}\n[orchestrate]\nmodel = \"claude-opus-5-5\"\neffort = \"medium\"\n\
         feature_model = \"claude-fable-5-2\"\nfeature_effort = \"high\"\n"
    ))
    .unwrap();
    assert_eq!(set.orchestrate.model.as_deref(), Some("claude-opus-5-5"));
    assert_eq!(set.orchestrate.effort.as_deref(), Some("medium"));
    assert_eq!(
        set.orchestrate.feature_model.as_deref(),
        Some("claude-fable-5-2")
    );
    assert_eq!(set.orchestrate.feature_effort.as_deref(), Some("high"));

    let absent = load_text(SCHEMA_ONLY).unwrap();
    assert_eq!(absent.orchestrate.model, None);
    assert_eq!(absent.orchestrate.effort, None);
    assert_eq!(absent.orchestrate.feature_model, None);
    assert_eq!(absent.orchestrate.feature_effort, None);
}

// spec: CONF-082
#[test]
fn conf_082_a_model_that_is_not_a_model_name_is_an_error() {
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\nmodel = \"opus 5\"\n"
        )),
        "specjutsu.toml: orchestrate.model must be a model name or alias, got \"opus 5\""
    );
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\nfeature_model = 5\n"
        )),
        "specjutsu.toml: orchestrate.feature_model must be a model name or alias, got 5"
    );
}

// spec: CONF-083
#[test]
fn conf_083_an_unknown_effort_is_an_error() {
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\neffort = \"extreme\"\n"
        )),
        "specjutsu.toml: orchestrate.effort must be low, medium, high, xhigh or max, got \"extreme\""
    );
    assert_eq!(
        err_text(&format!(
            "{SCHEMA_ONLY}\n[orchestrate]\nfeature_effort = \"extreme\"\n"
        )),
        "specjutsu.toml: orchestrate.feature_effort must be low, medium, high, xhigh or max, got \"extreme\""
    );
}
