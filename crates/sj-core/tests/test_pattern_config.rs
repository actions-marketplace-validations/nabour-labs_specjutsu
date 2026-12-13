//! CONF-060 from specjutsu/changes/language-neutral-test-discovery: `test_pattern` is written
//! back unchanged.

use sj_core::config::Config;

#[test]
fn conf_060_test_pattern_round_trips_through_the_config_file() {
    let line = r#"test_pattern = '^\s*it\s+"([^"]+)"'"#;
    let text = format!(
        "schema = 1\n\n[[package]]\npath = \"ruby/app\"\nsources = []\n\n\
         [[package.suite]]\nrunner = \"junit\"\ntests = []\ncommand = \"rspec\"\n\
         report = \"report.xml\"\n{line}\n"
    );
    let written = Config::parse(&text).unwrap().to_toml();
    assert!(
        written.lines().any(|l| l == line),
        "no `{line}` in:\n{written}"
    );
}
