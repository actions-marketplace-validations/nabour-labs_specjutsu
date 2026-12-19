//! The Claude-only `sj-orchestrate` skill (specjutsu/changes/add-sj-orchestrate).

use std::path::Path;

use sj_adapters::claude::{self, CLAUDE_REFERENCES, CLAUDE_SKILLS};

/// The embedded source of `file` in the Claude-only skill `skill`.
fn embedded(skill: &str, file: &str) -> &'static str {
    if file == "SKILL.md" {
        CLAUDE_SKILLS
            .iter()
            .find(|(s, _)| *s == skill)
            .map(|(_, src)| *src)
            .unwrap_or_else(|| panic!("{skill} is not in CLAUDE_SKILLS"))
    } else {
        CLAUDE_REFERENCES
            .iter()
            .find(|(s, f, _)| *s == skill && *f == file)
            .map(|(_, _, src)| *src)
            .unwrap_or_else(|| panic!("{skill}/{file} is not in CLAUDE_REFERENCES"))
    }
}

// spec: ADAPT-115
#[test]
fn adapt_115_the_claude_adapter_installs_sj_orchestrate() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n").unwrap();
    // The first run installs the adapter; the second is `sj update` on a Claude project.
    claude::install(root, false).unwrap();
    claude::install(root, false).unwrap();

    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/skills/sj-orchestrate");
    for file in ["SKILL.md", "feature-brief.md"] {
        let rel = format!(".claude/skills/sj-orchestrate/{file}");
        let path = root.join(&rel);
        assert!(path.is_file(), "{rel} was not installed");
        let installed = std::fs::read_to_string(&path).unwrap();
        let source = embedded("sj-orchestrate", file);
        // The embedded copy is the crate's asset file, byte for byte.
        let asset = std::fs::read_to_string(assets.join(file)).unwrap();
        assert_eq!(source, asset, "embedded {file} differs from its asset");
        // The installed file is that copy, byte for byte, with the generated-file marker.
        assert_eq!(claude::strip_generated(&installed), source, "{rel}");
        assert_eq!(installed, claude::generated(source), "{rel}");
    }
}
