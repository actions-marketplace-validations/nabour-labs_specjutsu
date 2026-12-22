//! The stages of a change and the model each runs on: `[models]`, `[review]` and `[apply]` in
//! `specjutsu.toml`. The adapters write them into generated skill and agent frontmatter, and
//! `sj next` prints the review settings for the `sj-apply` controller.

use std::collections::BTreeMap;

/// A stage of the skill chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// sj-explore, sj-propose and sj-clarify.
    Explore,
    /// The test-writer: failing tests and the red run.
    Tests,
    /// Plan review, per-task review, sj-review and sj-retro.
    Review,
    /// The implementer: makes red tests green.
    Implement,
    /// sj-verify, sj-finish and CI fixes.
    Finish,
}

impl Stage {
    pub const ALL: [Stage; 5] = [
        Stage::Explore,
        Stage::Tests,
        Stage::Review,
        Stage::Implement,
        Stage::Finish,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Stage::Explore => "explore",
            Stage::Tests => "tests",
            Stage::Review => "review",
            Stage::Implement => "implement",
            Stage::Finish => "finish",
        }
    }

    /// The skills whose Claude Code copy carries this stage's model.
    pub fn skills(self) -> &'static [&'static str] {
        match self {
            Stage::Explore => &["sj-explore", "sj-propose", "sj-clarify"],
            Stage::Review => &["sj-review", "sj-retro"],
            Stage::Finish => &["sj-verify", "sj-finish"],
            Stage::Tests | Stage::Implement => &[],
        }
    }

    /// The balanced default `(model, effort)` for this stage, used when `[models]` leaves it
    /// out and written commented out by `sj init` and `sj adopt`.
    pub fn recommended(self) -> (&'static str, &'static str) {
        match self {
            Stage::Explore => ("claude-opus-5-6", "high"),
            Stage::Tests => ("claude-sonnet-5-6", "high"),
            Stage::Review => ("claude-opus-5-6", "medium"),
            Stage::Implement => ("claude-sonnet-5-6", "medium"),
            Stage::Finish => ("claude-sonnet-5-6", "low"),
        }
    }

    /// The stage whose model a skill carries, if any.
    pub fn of_skill(skill: &str) -> Option<Stage> {
        Stage::ALL.into_iter().find(|s| s.skills().contains(&skill))
    }
}

/// The recommended `[orchestrate]` model settings as `(key, value)`, which `sj init` and
/// `sj adopt` suggest commented out after `usage = true`.
pub const ORCHESTRATE_RECOMMENDED: [(&str, &str); 4] = [
    ("model", "claude-opus-5-6"),
    ("effort", "medium"),
    ("feature_model", "claude-fable-5-2"),
    ("feature_effort", "high"),
];

/// The efforts a stage may set.
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// One stage's settings; `None` leaves the field unset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StageModel {
    pub model: Option<String>,
    pub effort: Option<String>,
}

impl StageModel {
    /// The frontmatter lines for the set fields, each ending in a newline. A model of
    /// `inherit` writes no `model:` line: the skill runs on the session's model.
    pub fn lines(&self) -> String {
        let mut out = String::new();
        if let Some(m) = self.model.as_ref().filter(|m| *m != "inherit") {
            out.push_str(&format!("model: {m}\n"));
        }
        if let Some(e) = &self.effort {
            out.push_str(&format!("effort: {e}\n"));
        }
        out
    }
}

/// `[review]`: when changes are reviewed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// Review the plan before any test is written.
    pub plan: bool,
    /// A fresh reviewer after each task.
    pub per_task: bool,
    /// One sj-review over the whole diff when every task is done.
    pub final_review: bool,
    /// Most review rounds per task or finding set.
    pub max_rounds: u32,
}

/// The default `[review] max_rounds`.
pub const MAX_ROUNDS: u32 = 2;

impl Default for Review {
    fn default() -> Review {
        Review {
            plan: true,
            per_task: true,
            final_review: true,
            max_rounds: MAX_ROUNDS,
        }
    }
}

impl Review {
    /// The `sj next` line: `review: plan, per-task, final, 2 rounds`, with the parts that apply.
    pub fn line(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.plan {
            parts.push("plan".into());
        }
        if self.per_task {
            parts.push("per-task".into());
        }
        if self.final_review {
            parts.push("final".into());
        }
        parts.push(format!("{} rounds", self.max_rounds));
        format!("review: {}", parts.join(", "))
    }
}

/// `[apply] pairing`: how many subagents write a task's tests and code.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pairing {
    #[default]
    Split,
    Single,
    Auto,
}

impl Pairing {
    pub const ALL: [Pairing; 3] = [Pairing::Split, Pairing::Single, Pairing::Auto];

    pub fn as_str(self) -> &'static str {
        match self {
            Pairing::Split => "split",
            Pairing::Single => "single",
            Pairing::Auto => "auto",
        }
    }
}

/// `[models]`, `[review]` and `[apply]` together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stages {
    models: BTreeMap<Stage, StageModel>,
    pub review: Review,
    pub pairing: Pairing,
}

/// Whether `m` can be a model name or alias: letters, digits, `.`, `_`, `:`, `-`, `[` and `]`.
pub fn is_model_name(m: &str) -> bool {
    let mut chars = m.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || "._:-[]".contains(c))
}

fn string(v: &toml::Value, what: &str) -> Result<String, String> {
    v.as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("{what} must be a string, got {v}"))
}

fn flag(t: &toml::Table, key: &str, default: bool) -> Result<bool, String> {
    match t.get(key) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("review.{key} must be true or false, got {v}")),
    }
}

impl Stages {
    /// The settings of `stage`: what `[models]` lists for it, or the balanced default when
    /// it is left out.
    pub fn model(&self, stage: Stage) -> StageModel {
        self.models.get(&stage).cloned().unwrap_or_else(|| {
            let (model, effort) = stage.recommended();
            StageModel {
                model: Some(model.to_string()),
                effort: Some(effort.to_string()),
            }
        })
    }

    /// Set one stage's settings.
    pub fn set(&mut self, stage: Stage, model: StageModel) {
        self.models.insert(stage, model);
    }

    /// Parse the `[models]`, `[review]` and `[apply]` tables. The error has no file prefix.
    pub fn parse(
        models: Option<&toml::Value>,
        review: Option<&toml::Value>,
        apply: Option<&toml::Value>,
    ) -> Result<Stages, String> {
        let mut out = Stages::default();
        if let Some(a) = apply {
            let t = a
                .as_table()
                .ok_or_else(|| "apply must be a table".to_string())?;
            for (k, v) in t {
                if k != "pairing" {
                    return Err(format!("apply: unknown key `{k}` (known: pairing)"));
                }
                let p = string(v, "apply.pairing")?;
                out.pairing = Pairing::ALL
                    .into_iter()
                    .find(|x| x.as_str() == p)
                    .ok_or_else(|| {
                        format!(
                            "apply: unknown pairing `{p}` (known: {})",
                            Pairing::ALL.map(Pairing::as_str).join(", ")
                        )
                    })?;
            }
        }
        if let Some(m) = models {
            let table = m
                .as_table()
                .ok_or_else(|| "models must be a table".to_string())?;
            for (key, value) in table {
                let stage = Stage::ALL
                    .into_iter()
                    .find(|s| s.as_str() == key)
                    .ok_or_else(|| {
                        format!(
                            "models: unknown stage `{key}` (known: {})",
                            Stage::ALL.map(Stage::as_str).join(", ")
                        )
                    })?;
                let what = format!("models.{key}");
                let t = value.as_table().ok_or_else(|| {
                    format!("{what} must be a table such as {{ model = \"opus\" }}")
                })?;
                let mut sm = StageModel::default();
                for (k, v) in t {
                    match k.as_str() {
                        "model" => {
                            let m = string(v, &format!("{what}.model"))?;
                            if !is_model_name(&m) {
                                return Err(format!(
                                    "{what}: model `{m}` is not a model name or alias \
                                     (letters, digits, `.`, `_`, `:`, `-`, `[` and `]`)"
                                ));
                            }
                            sm.model = Some(m);
                        }
                        "effort" => {
                            let e = string(v, &format!("{what}.effort"))?;
                            if !EFFORTS.contains(&e.as_str()) {
                                return Err(format!(
                                    "{what}: unknown effort `{e}` (known: {})",
                                    EFFORTS.join(", ")
                                ));
                            }
                            sm.effort = Some(e);
                        }
                        other => {
                            return Err(format!(
                                "{what}: unknown key `{other}` (known: model, effort)"
                            ))
                        }
                    }
                }
                out.models.insert(stage, sm);
            }
        }
        if let Some(r) = review {
            let t = r
                .as_table()
                .ok_or_else(|| "review must be a table".to_string())?;
            for k in t.keys() {
                if !["plan", "per_task", "final", "max_rounds"].contains(&k.as_str()) {
                    return Err(format!(
                        "review: unknown key `{k}` (known: plan, per_task, final, max_rounds)"
                    ));
                }
            }
            let d = Review::default();
            let max_rounds = match t.get("max_rounds") {
                None => d.max_rounds,
                Some(v) => v
                    .as_integer()
                    .filter(|n| (1..=10).contains(n))
                    .map(|n| n as u32)
                    .ok_or_else(|| {
                        format!("review.max_rounds must be a whole number from 1 to 10, got {v}")
                    })?,
            };
            out.review = Review {
                plan: flag(t, "plan", d.plan)?,
                per_task: flag(t, "per_task", d.per_task)?,
                final_review: flag(t, "final", d.final_review)?,
                max_rounds,
            };
            if !out.review.per_task && !out.review.final_review {
                return Err(
                    "[review] per_task and final cannot both be false; some review must run".into(),
                );
            }
        }
        Ok(out)
    }
}

/// The stages of `<root>/specjutsu.toml`, parsed with [`Stages::parse`]; the defaults when the
/// file is missing. The rest of the file is `sj-core`'s to check.
pub fn load(root: &std::path::Path) -> anyhow::Result<Stages> {
    let path = root.join("specjutsu.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Stages::default()),
        Err(e) => {
            return Err(anyhow::anyhow!(
                "specjutsu.toml: cannot read {}: {e}",
                path.display()
            ))
        }
    };
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        anyhow::anyhow!("specjutsu.toml: {}", e.to_string().trim_end())
    })?;
    Stages::parse(table.get("models"), table.get("review"), table.get("apply"))
        .map_err(|e| anyhow::anyhow!("specjutsu.toml: {e}"))
}
