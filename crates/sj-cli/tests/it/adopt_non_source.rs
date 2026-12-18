//! CONF-051..057 from specjutsu/changes/adopt-suggest-non-source: `sj adopt` declares
//! infrastructure and build tooling as `non_source`.

use std::path::Path;

use assert_cmd::Command;
use sj_core::config::Config;
use sj_core::gate::Classifier;

const CARGO_TOML: &str = "[package]\nname = \"x\"\nversion = \"0.1.0\"\n";
const VITEST_PKG: &str = r#"{"name":"x","devDependencies":{"vitest":"^3.0.0"}}"#;

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// `sj adopt --dry-run`'s stdout (the config) and stderr.
fn dry_run(root: &Path) -> (String, String) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["adopt", "--dry-run", "--root"])
        .arg(root)
        .assert()
        .success()
        .get_output()
        .clone();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The `non_source` list of a printed config, or `None` when it has no such key.
fn non_source(text: &str) -> Option<Vec<String>> {
    let doc: toml::Table = toml::from_str(text).unwrap();
    doc.get("non_source").map(|v| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|g| g.as_str().unwrap().to_string())
            .collect()
    })
}

fn classifier(text: &str) -> Classifier {
    let config = Config::parse(text).unwrap();
    Classifier::new(&config, &config.spec_root).unwrap()
}

#[test]
fn conf_051_sst_config_and_its_generated_types_become_non_source() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "package.json", VITEST_PKG);
    write(r, "sst.config.ts", "export default $config({});\n");
    write(r, "packages/web/sst-env.d.ts", "/* generated */\n");
    let (config, _) = dry_run(r);
    assert_eq!(
        non_source(&config),
        Some(vec!["**/sst.config.ts".into(), "**/sst-env.d.ts".into()]),
        "{config}"
    );
    let c = classifier(&config);
    assert!(!c.is_impl("sst.config.ts"));
    assert!(!c.is_impl("packages/web/sst-env.d.ts"));
    // Without non_source the root package's `**` sources would count both as implementation.
    let mut bare = Config::parse(&config).unwrap();
    bare.non_source.clear();
    let c = Classifier::new(&bare, &bare.spec_root).unwrap();
    assert!(c.is_impl("sst.config.ts"));
    assert!(c.is_impl("packages/web/sst-env.d.ts"));
}

#[test]
fn conf_052_terraform_files_become_non_source() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "Cargo.toml", CARGO_TOML);
    write(r, "infra/main.tf", "terraform {}\n");
    let (config, _) = dry_run(r);
    assert_eq!(
        non_source(&config),
        Some(vec!["**/*.tf".into(), "**/.terraform.lock.hcl".into()]),
        "{config}"
    );
}

#[test]
fn conf_053_cdk_config_is_non_source_and_its_app_stays_source() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "package.json", VITEST_PKG);
    write(r, "infra/cdk.json", r#"{"app":"npx ts-node bin/app.ts"}"#);
    write(r, "infra/bin/app.ts", "new App();\n");
    write(r, "infra/lib/api-stack.ts", "export class ApiStack {}\n");
    let (config, stderr) = dry_run(r);
    assert_eq!(
        non_source(&config),
        Some(vec!["**/cdk.json".into(), "**/cdk.context.json".into()]),
        "{config}"
    );
    assert!(classifier(&config).is_impl("infra/lib/api-stack.ts"));
    assert!(
        stderr.lines().any(|l| l
            == "note    non_source: CDK app code in infra stays source; add its folders to non_source if it will have no scenarios"),
        "{stderr}"
    );
}

/// The seven Docker globs, in the order adopt writes them.
const DOCKER_GLOBS: [&str; 7] = [
    "**/Dockerfile",
    "**/Dockerfile.*",
    "**/.dockerignore",
    "**/docker-compose*.yml",
    "**/docker-compose*.yaml",
    "**/compose.yml",
    "**/compose.yaml",
];

#[test]
fn conf_054_docker_files_become_non_source() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "Cargo.toml", CARGO_TOML);
    write(r, "Dockerfile", "FROM scratch\n");
    write(r, "services/api/docker-compose.dev.yml", "services: {}\n");
    let (config, _) = dry_run(r);
    assert_eq!(
        non_source(&config),
        Some(DOCKER_GLOBS.iter().map(|g| g.to_string()).collect()),
        "{config}"
    );
}

#[test]
fn conf_055_several_tools_combine_in_a_fixed_order_and_none_means_no_key() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "Cargo.toml", CARGO_TOML);
    write(r, "compose.yaml", "services: {}\n");
    write(r, "infra/b/main.tf", "terraform {}\n");
    write(r, "infra/a/main.tf", "terraform {}\n");
    write(r, "sst.config.ts", "export default $config({});\n");
    let (config, _) = dry_run(r);
    let mut expected: Vec<String> = [
        "**/sst.config.ts",
        "**/sst-env.d.ts",
        "**/*.tf",
        "**/.terraform.lock.hcl",
    ]
    .iter()
    .map(|g| g.to_string())
    .collect();
    expected.extend(DOCKER_GLOBS.iter().map(|g| g.to_string()));
    assert_eq!(non_source(&config), Some(expected), "{config}");

    let bare = tempfile::tempdir().unwrap();
    write(bare.path(), "Cargo.toml", CARGO_TOML);
    let (config, _) = dry_run(bare.path());
    assert_eq!(non_source(&config), None, "{config}");
}

#[test]
fn conf_057_ignored_vendored_and_tool_output_folders_do_not_trigger_detection() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    // A git repository, so the walker honours `.gitignore` as `sj adopt` does in one.
    let git = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(r)
        .status()
        .unwrap();
    assert!(git.success());
    write(r, "Cargo.toml", CARGO_TOML);
    write(r, ".gitignore", "build/\n");
    write(r, "build/Dockerfile", "FROM scratch\n");
    write(
        r,
        "node_modules/pkg/sst.config.ts",
        "export default $config({});\n",
    );
    write(r, ".terraform/modules/vpc/main.tf", "terraform {}\n");
    write(r, "cdk.out/asset.abc123/Dockerfile", "FROM scratch\n");
    write(r, "infra/main.tf", "terraform {}\n");
    let (config, _) = dry_run(r);
    assert_eq!(
        non_source(&config),
        Some(vec!["**/*.tf".into(), "**/.terraform.lock.hcl".into()]),
        "{config}"
    );
}

#[test]
fn conf_056_adopt_names_each_tools_globs_in_a_note() {
    let dir = tempfile::tempdir().unwrap();
    let r = dir.path();
    write(r, "Cargo.toml", CARGO_TOML);
    write(r, "infra/main.tf", "terraform {}\n");
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["adopt", "--root"])
        .arg(r)
        .assert()
        .success()
        .get_output()
        .clone();
    let written = std::fs::read_to_string(r.join("specjutsu.toml")).unwrap();
    assert_eq!(
        non_source(&written),
        Some(vec!["**/*.tf".into(), "**/.terraform.lock.hcl".into()]),
        "{written}"
    );
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.lines().any(|l| l
            == "note    non_source: Terraform detected: **/*.tf, **/.terraform.lock.hcl (need no scenario; remove any you want specified)"),
        "{stderr}"
    );
}
