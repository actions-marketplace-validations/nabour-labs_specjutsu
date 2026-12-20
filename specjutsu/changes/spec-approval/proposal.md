## Why

The user agrees to a change's scenarios at the end of sj-propose or sj-clarify, and from then on
nothing records what they agreed to. An agent that edits a scenario during sj-apply (weakens a
THEN step so a test passes, drops a scenario that turned out hard, adds one nobody asked for)
is not caught: the red-before-green hook checks that each scenario has a failing test first,
not that the scenario is the one the user approved, and the gate compares the branch against
`main`, where the whole change is new. The user only finds out by rereading the delta specs in
the PR, if at all.

Recording the approval as data lets `sj verify`, the gate, `sj status` and `sj next` report a
scenario that changed after the user's yes, by ID, with the way to approve it again.

## What Changes

- New `sj spec approve <change>`: writes `changes/<change>/approval`, one line per delta-spec
  scenario (`<ID> <hash of its text>`, the text the gate compares) and one per REMOVED
  requirement. It refuses a change that fails `sj spec validate` or still has open questions.
  Run again, it first lists what changed since the last approval.
- `sj verify` and `sj gate` report `spec-changed <change>: modified AUTH-006, added AUTH-007`
  when a change's scenarios no longer match its approval, with the fix line
  `ask the user to approve the new text, then run sj spec approve <change>`. The gate checks
  the changes open at head and those the branch archived, and notes a re-approval on the
  branch of a change the base had already approved.
- Severity follows `mode`: a changed spec is a problem in `guided` and `strict` and a warning in
  `advisory`; a change with no approval is a problem in `strict` and not reported in `guided` or
  `advisory`. Existing open changes keep passing, silently, in the default mode.
- Changes marked `Size: small` (`sj spec new --small`) or `Kind: bug` (`sj spec new --bug`,
  used by sj-debug) skip the check.
- `sj status` shows a change's approval state; `sj next` warns at the top when the active
  change's specs changed since approval.
- The edit hook warns when the agent edits an approved change's delta spec, and holds source
  edits while the active change's specs differ from their approval.
- `sj ids rebase` renames a renumbered scenario's line in the approval, so a renumber alone
  needs no re-approval.
- sj-propose and sj-clarify ask the user to approve once `sj spec check` is clean and run
  `sj spec approve` only on their yes; sj-apply stops before the first task when the change's specs
  changed since approval (or, in strict mode, it is unapproved) and asks the user. The CLAUDE.md and AGENTS.md blocks name
  `sj spec approve` in the lifecycle.
- README, `site/manual.html` and CHANGELOG describe the command, the check and the lifecycle step.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authoring`: `sj spec approve` and the approval file.
- `loop`: the approval check in `sj verify`, `sj status` and `sj next`.
- `gate`: the approval check in CI.
- `adapters`: the edit hook's approval warning and hold.
- `ids`: `sj ids rebase` carries the approval over a renumber.
- `skills`: sj-propose, sj-clarify and sj-apply ask for and respect approval; the agent blocks.

## Impact

- `crates/sj-core`: a new `authoring/approval.rs` (write, read, compare), reusing
  `spec::fingerprints` and `gate::classify`; `agent_loop/verify.rs`, `status.rs`, `next.rs`;
  `gate.rs`; `hook.rs`; `ids/` (rebase).
- `crates/sj-cli`: `sj spec approve`.
- `crates/sj-adapters/assets`: sj-propose, sj-clarify and sj-apply SKILL.md (within the
  6,000-byte body limit), the CLAUDE.md and AGENTS.md blocks; the generated copies under
  `skills/`, `.claude/`, `.agents/` and `adapters/`.
- No new dependency: the hash is a fixed FNV-1a 64, the same on every platform.

## Clarifications

- Where is approval recorded? → A tracked `approval` file in the change folder, one
  `<ID> <hash>` line per scenario; not an approval commit.
- How strict is the check? → It follows `mode`: spec-changed is a problem in guided and strict,
  a warning in advisory; unapproved is a problem only in strict.
- Should guided mode stay silent about unapproved changes, and only report specs edited after
  approval? → Stay silent (unapproved is reported only in strict; advisory is silent too).
- Should `sj-apply` stop on an unapproved change only in strict mode? → Only in strict
  (it stops on `approval: changed` in every mode, and on `approval: unapproved` in strict).
- What does approval cover? → Delta-spec scenarios and REMOVED requirements only; not tasks,
  design or proposal.
- Which paths skip it, and may the agent run `sj spec approve`? → `Size: small` and `Kind: bug`
  changes skip it; the agent runs it, but only after the user says yes.
- Keep the edit-hook part (ADAPT-122/123) here or split it? → Keep it in this change.
- Should `sj ids rebase` rewrite an approved scenario's ID in the approval? → Yes: the user
  approved the text, not the number (IDS-060).
