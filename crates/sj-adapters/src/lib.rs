//! Generators for agent adapters (Claude Code, Codex, Cursor, Copilot, Gemini CLI, Windsurf, Kiro, Antigravity).

pub mod agents;
pub mod agents_md;
pub mod antigravity;
pub mod claude;
pub mod codex;
pub mod copilot;
pub mod cursor;
pub mod enforcement;
pub mod gemini;
pub mod git;
pub mod global;
pub(crate) mod hook_file;
pub mod jsonedit;
pub mod kiro;
pub mod plan;
pub mod shared_skills;
pub mod skills;
pub mod stages;
pub mod superpowers;
pub mod windsurf;
