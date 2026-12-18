//! Claude Code transcripts: `<projects>/<encoded root>/<session>.jsonl` for the main conversation
//! and `<session>/subagents/agent-<id>.jsonl` with `agent-<id>.meta.json` for a subagent.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::Value;

use super::{Call, Loaded, Source, Tokens};

/// Claude Code's transcripts under one `projects` folder.
pub struct ClaudeCode {
    pub projects: PathBuf,
}

impl ClaudeCode {
    /// `$CLAUDE_CONFIG_DIR/projects`, else `<home>/.claude/projects`.
    pub fn from_env() -> Option<Self> {
        let config = std::env::var_os("CLAUDE_CONFIG_DIR")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| sj_adapters::global::home().map(|h| h.join(".claude")))?;
        Some(ClaudeCode {
            projects: config.join("projects"),
        })
    }
}

/// The folder name Claude Code gives a working directory: every char that is not an ASCII letter
/// or digit becomes `-`.
pub fn encode(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

impl Source for ClaudeCode {
    fn load(&self, root: &Path) -> Result<Loaded> {
        let root = std::fs::canonicalize(root)?;
        let dir = self.projects.join(encode(&root));
        let mut reader = Reader::default();
        let mut sessions: Vec<String> = sorted_files(&dir, "jsonl")
            .into_iter()
            .map(|(_, s)| s)
            .chain(subagent_sessions(&dir))
            .collect();
        sessions.sort();
        sessions.dedup();
        for session in sessions {
            reader.read_file(&dir.join(format!("{session}.jsonl")), &session, "main");
            let subagents = dir.join(&session).join("subagents");
            for (agent, name) in sorted_files(&subagents, "jsonl") {
                let stage = agent_type(&subagents.join(format!("{name}.meta.json")))
                    .unwrap_or_else(|| "subagent".to_string());
                reader.read_file(&agent, &session, &stage);
            }
        }
        Ok(reader.loaded)
    }
}

/// The files in `dir` with extension `ext`, sorted, with their stems.
fn sorted_files(dir: &Path, ext: &str) -> Vec<(PathBuf, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(PathBuf, String)> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == ext))
        .filter_map(|p| {
            let stem = p.file_stem()?.to_string_lossy().into_owned();
            Some((p, stem))
        })
        .collect();
    files.sort();
    files
}

/// The session folders that hold a `subagents` folder.
fn subagent_sessions(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("subagents").is_dir())
        .filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .collect()
}

fn agent_type(meta: &Path) -> Option<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(meta).ok()?).ok()?;
    v.get("agentType")?.as_str().map(String::from)
}

#[derive(Default)]
struct Reader {
    loaded: Loaded,
    seen: HashSet<String>,
}

impl Reader {
    fn read_file(&mut self, path: &Path, session: &str, stage: &str) {
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            match parse_line(line, session, stage) {
                Line::Call(call) => {
                    if let Some(id) = &call.message_id {
                        if !self.seen.insert(id.clone()) {
                            continue;
                        }
                    }
                    self.loaded.calls.push(call);
                }
                Line::Ignored => {}
                Line::Unreadable => self.loaded.skipped += 1,
            }
        }
    }
}

enum Line {
    Call(Call),
    Ignored,
    Unreadable,
}

fn parse_line(line: &str, session: &str, stage: &str) -> Line {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return Line::Unreadable;
    };
    if v.get("type").and_then(Value::as_str) != Some("assistant") {
        return Line::Ignored;
    }
    let Some(message) = v.get("message") else {
        return Line::Ignored;
    };
    let Some(usage) = message.get("usage").and_then(Value::as_object) else {
        return Line::Ignored;
    };
    let field = |k: &str| match usage.get(k) {
        None => Some(0),
        Some(n) => n.as_u64(),
    };
    let (Some(input), Some(output), Some(cache_write), Some(cache_read)) = (
        field("input_tokens"),
        field("output_tokens"),
        field("cache_creation_input_tokens"),
        field("cache_read_input_tokens"),
    ) else {
        return Line::Unreadable;
    };
    Line::Call(Call {
        session: session.to_string(),
        branch: v.get("gitBranch").and_then(Value::as_str).map(String::from),
        message_id: message.get("id").and_then(Value::as_str).map(String::from),
        stage: stage.to_string(),
        tokens: Tokens {
            input,
            output,
            cache_write,
            cache_read,
        },
    })
}
