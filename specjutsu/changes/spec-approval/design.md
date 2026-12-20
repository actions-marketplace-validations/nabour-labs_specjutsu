## Context

The user agrees to a change at the end of sj-propose or sj-clarify (`sj-propose` SKILL.md ends
with "show the user the proposal and scenario list"), and nothing records it. The gate already
knows how to tell added, modified and removed scenarios apart: `spec::fingerprints` normalises
each scenario (heading name plus step lines, whitespace-collapsed) and `gate::classify` compares
two fingerprint lists. Approval needs the same comparison, with the approved state as one side.

`mode` (advisory, guided, strict) so far changes only the edit hook and `sj task done`; this is
the first check in `sj verify` and `sj gate` whose severity follows it.

## Goals / Non-Goals

**Goals:**

- A scenario added, edited or removed after the user's yes is reported by ID in `sj verify`,
  the gate, `sj status` and `sj next`, with one command to approve it again.
- The approval is a tracked file, so CI sees it and the PR diff shows every re-approval.
- Existing open changes and the cheap paths (`--small`, `--bug`) are not slowed down.

**Non-Goals:**

- Proving that a human, not the agent, ran `sj spec approve`. specjutsu never calls an LLM and
  cannot tell who typed a command; the skills say to approve only on the user's yes, and the
  PR diff and the gate's `re-approved` line make every approval visible to the reviewer.
- Covering tasks.md, design.md or proposal.md. Task checkboxes are ticked during apply, and the
  plan and design may be refined then without changing what the user agreed the system does.
- Refusing `sj spec archive` on a changed spec: `sj verify` runs before archive in sj-finish, and
  the gate checks archived changes.

## Decisions

### A per-scenario approval file, not one hash and not a commit

`changes/<change>/approval` holds one `<ID> <hash>` line per scenario. Checking builds
`Fingerprint { id, text: hash }` for both sides (the approval's lines, and the hashed
fingerprints of the delta specs now) and calls `gate::classify`, so the report names each
added, modified and removed ID with no new diffing code. REMOVED requirements have no scenario,
so they are `removed <capability>: <name>` lines compared as a set.

Rejected: a single hash of all delta specs (says *that* something changed, never *which*); a
`spec(<change>): approved` commit diffed with `git show` (needs the specs committed before
approval, breaks on uncommitted edits, and the history gate would need a second commit kind).

### FNV-1a 64 over the fingerprint text

The hash only has to detect an accidental or agent edit, not resist an attacker who can
rewrite the file anyway. FNV-1a 64 is ten lines, needs no dependency, and is defined on bytes,
so it is the same on Windows, macOS and Linux; `std`'s `DefaultHasher` is not stable across
releases. Hashing the normalised fingerprint text means CRLF, extra spaces and blank lines don't
count as edits (SPEC-112), and a `[keep]` marker change does, exactly as in the gate.

Rejected: SHA-256 (a new dependency for no gain here); storing the full scenario text (doubles
the change folder and invites hand edits).

### Severity follows `mode`

| state       | advisory | guided  | strict  |
|-------------|----------|---------|---------|
| spec-changed| warning  | problem | problem |
| unapproved  | —        | —       | problem |

A changed spec is the failure this change exists for, so it fails in the default mode. A missing
approval is not reported in `guided` or `advisory` (clarified: stay silent), so the open changes
on `main` and on other branches today keep passing without noise; `sj status` still shows
`approval: unapproved`, and projects that want approval required set `strict`.

Rejected: always a problem (every open change in every repo fails on upgrade); warnings only
(CI could never stop an edited spec).

### Small and bug changes are skipped

A change whose proposal has `Size: small` or `Kind: bug` is never checked, approved or not. Both
markers already exist (`authoring::is_small`, the `Kind: bug` line) and are the cheap paths
sj-debug and one-scenario fixes take. `sj spec approve` still works on them if run.

### The gate checks changes archived on the branch

sj-finish archives before the PR is merged, so at CI head the change can be in
`changes/archive/<date>-<change>/`. The archived folder keeps `specs/` and the approval, so the
gate checks every change in the archive at head that is not at base, the same way as an open one.

### The edit hook warns on spec edits and holds source edits

The hook already decides on every edit. Two cheap additions catch the edit when it happens
rather than at verify: a warning on editing an approved change's delta spec (the agent is told
re-approval is needed before it is too late), and a hold on source edits while the active
change differs from its approval, with the same mode rule as the red-run block. They stay in this change rather than a follow-up
(clarified): without them the edit is only caught at verify or in CI.

### Skills and blocks

sj-propose's and sj-apply's SKILL.md bodies are close to the 6,000-byte limit (`BODY_LIMIT`), so
the new text replaces the current "show the user the proposal" sentence in sj-propose and
shortens an existing paragraph in sj-apply. The CLAUDE.md block is 1,197 of 1,200 bytes: adding
`→ approve` and the approve line means shortening another line of it. The AGENTS.md block has
about 80 bytes free.

## Risks / Trade-offs

- [The agent approves its own edit] → the skills forbid it, `sj spec approve` lists what it
  re-approves, the approval file changes in the PR diff, and the gate prints `re-approved`.
- [Merge of `main` changes a scenario the branch carries] → only delta specs of the branch's own
  changes are approved; `specs/` is not, so merges don't trip the check.
- [`sj ids rebase` renumbers an approved scenario] → it renames the scenario's approval line to
  the new ID with the same hash (IDS-061): the user approved the text, not the number.
- [Byte limits] → the skill and block tests already fail on an oversized file.
