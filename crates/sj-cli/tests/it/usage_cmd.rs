//! LOOP-158, LOOP-159 and LOOP-171 from specjutsu/changes/sj-usage: `sj usage` reads Claude Code
//! transcripts and prints token totals per stage.
//!
//! Fixtures follow the real Claude Code layout under `$CLAUDE_CONFIG_DIR/projects/`: a folder named
//! after the repo root's path (every char that is not an ASCII letter or digit replaced by `-`),
//! holding `<session>.jsonl` for the main conversation and
//! `<session>/subagents/agent-<id>.jsonl` plus `agent-<id>.meta.json` for a subagent.

use crate::support;

use std::path::PathBuf;

use assert_cmd::Command;
use support::Repo;
use tempfile::TempDir;

/// A git repo on `main` with a specjutsu.toml, plus an empty Claude config dir beside it.
struct Fixture {
    repo: Repo,
    claude: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let repo = Repo {
            dir: tempfile::tempdir().unwrap(),
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.write("specjutsu.toml", "schema = 1\n");
        repo.write("openspec/specs/.gitkeep", "");
        repo.commit("base");
        Fixture {
            repo,
            claude: tempfile::tempdir().unwrap(),
        }
    }

    /// The repo root as Claude Code records it in `cwd` (canonical: /var → /private/var on macOS).
    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.repo.path()).unwrap()
    }

    /// The transcript folder Claude Code uses for this repo.
    fn project_dir(&self) -> PathBuf {
        let encoded: String = self
            .root()
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        self.claude.path().join("projects").join(encoded)
    }

    fn put(&self, rel: &str, content: &str) {
        let p = self.project_dir().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, content).unwrap();
    }

    fn main_session(&self, session: &str, lines: &[String]) {
        self.put(&format!("{session}.jsonl"), &(lines.join("\n") + "\n"));
    }

    fn subagent(&self, session: &str, agent: &str, agent_type: &str, lines: &[String]) {
        self.put(
            &format!("{session}/subagents/agent-{agent}.jsonl"),
            &(lines.join("\n") + "\n"),
        );
        self.put(
            &format!("{session}/subagents/agent-{agent}.meta.json"),
            &serde_json::json!({"agentType": agent_type, "description": "Red tests for task 1.1"})
                .to_string(),
        );
    }

    fn usage(&self, args: &[&str]) -> std::process::Output {
        Command::cargo_bin("sj")
            .unwrap()
            .arg("usage")
            .args(args)
            .arg("--root")
            .arg(self.repo.path())
            .env("CLAUDE_CONFIG_DIR", self.claude.path())
            .output()
            .unwrap()
    }

    /// An assistant line on `feat/x` with the four token counts.
    fn assistant(&self, session: &str, id: &str, t: [u64; 4]) -> String {
        serde_json::json!({
            "type": "assistant",
            "sessionId": session,
            "cwd": self.root().to_string_lossy(),
            "gitBranch": "feat/x",
            "timestamp": "2026-12-01T10:00:00.000Z",
            "message": {
                "id": id,
                "model": "claude-opus-5-5",
                "role": "assistant",
                "content": [{"type": "text", "text": "working"}],
                "usage": {
                    "input_tokens": t[0],
                    "output_tokens": t[1],
                    "cache_creation_input_tokens": t[2],
                    "cache_read_input_tokens": t[3],
                }
            }
        })
        .to_string()
    }

    /// A user line, which `sj usage` ignores (it is neither counted nor skipped).
    fn user(&self, session: &str, text: &str) -> String {
        serde_json::json!({
            "type": "user",
            "sessionId": session,
            "cwd": self.root().to_string_lossy(),
            "gitBranch": "feat/x",
            "timestamp": "2026-12-01T09:59:00.000Z",
            "message": {"role": "user", "content": text}
        })
        .to_string()
    }
}

/// The stage table's rows as whitespace-split fields: the lines after the `stage ...` header,
/// up to and including the `total` row.
fn stage_rows(stdout: &str) -> Vec<Vec<String>> {
    let mut lines = stdout.lines();
    let header = [
        "stage",
        "calls",
        "input",
        "output",
        "cache-write",
        "cache-read",
        "total",
    ];
    lines
        .by_ref()
        .find(|l| l.split_whitespace().eq(header.iter().copied()))
        .unwrap_or_else(|| panic!("no stage table header in:\n{stdout}"));
    let mut rows = Vec::new();
    for line in lines {
        let fields: Vec<String> = line.split_whitespace().map(String::from).collect();
        if fields.is_empty() {
            break;
        }
        let is_total = fields[0] == "total";
        rows.push(fields);
        if is_total {
            break;
        }
    }
    rows
}

fn row(fields: &[&str]) -> Vec<String> {
    fields.iter().map(|s| s.to_string()).collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn assert_header(stdout: &str) {
    assert!(
        stdout
            .lines()
            .next()
            .is_some_and(|l| l.starts_with("usage")),
        "first line is the `usage` header:\n{stdout}"
    );
}

#[test]
fn loop_158_totals_per_stage() {
    let f = Fixture::new();
    f.main_session(
        "s1",
        &[
            f.user("s1", "start task 1.1"),
            f.assistant("s1", "msg_a", [10, 100, 1000, 5000]),
            f.user("s1", "continue"),
            f.assistant("s1", "msg_b", [20, 200, 2000, 10000]),
        ],
    );
    f.subagent(
        "s1",
        "a1",
        "sj-tests",
        &[
            f.user("s1", "sj-usage, task 1.1"),
            f.assistant("s1", "msg_c", [5, 50, 500, 2500]),
        ],
    );

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_header(&stdout);
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "2", "30", "300", "3000", "15000", "18330"]),
            row(&["sj-tests", "1", "5", "50", "500", "2500", "3055"]),
            row(&["total", "3", "35", "350", "3500", "17500", "21385"]),
        ],
        "stdout:\n{stdout}"
    );
}

#[test]
fn loop_159_message_split_over_several_lines_counts_once() {
    let f = Fixture::new();
    let msg_1 = f.assistant("s1", "msg_1", [10, 100, 1000, 5000]);
    f.main_session(
        "s1",
        &[
            f.user("s1", "hello"),
            msg_1.clone(),
            msg_1.clone(),
            msg_1.clone(),
        ],
    );
    // A forked session repeats the same message line.
    f.main_session("s2", &[f.user("s2", "hello"), msg_1.clone()]);

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "1", "10", "100", "1000", "5000", "6110"]),
            row(&["total", "1", "10", "100", "1000", "5000", "6110"]),
        ],
        "stdout:\n{stdout}"
    );
}

#[test]
fn loop_171_unreadable_line_does_not_block_the_report() {
    let f = Fixture::new();
    let mut bad_usage: serde_json::Value =
        serde_json::from_str(&f.assistant("s1", "msg_bad", [1, 2, 3, 4])).unwrap();
    bad_usage["message"]["usage"]["output_tokens"] = serde_json::json!("lots");
    f.main_session(
        "s1",
        &[
            f.user("s1", "hello"),
            f.assistant("s1", "msg_a", [10, 100, 1000, 5000]),
            "{this is not json".to_string(),
            bad_usage.to_string(),
            f.assistant("s1", "msg_b", [20, 200, 2000, 10000]),
        ],
    );

    let out = f.usage(&["--branch", "feat/x"]);
    let stdout = text(&out.stdout);
    let stderr = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        stage_rows(&stdout),
        vec![
            row(&["main", "2", "30", "300", "3000", "15000", "18330"]),
            row(&["total", "2", "30", "300", "3000", "15000", "18330"]),
        ],
        "stdout:\n{stdout}"
    );
    assert!(
        stderr.contains("skipped 2 unreadable transcript lines"),
        "stderr:\n{stderr}"
    );
}
