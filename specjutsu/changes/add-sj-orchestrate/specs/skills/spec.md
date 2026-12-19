## ADDED Requirements

### Requirement: sj-orchestrate is checked like every skill and only the user starts it
The skill check SHALL read `sj-orchestrate` with the same rules as the shipped skills (name,
a description that says when to use it, body and reference limits, named references, no foreign
commands). It SHALL also require the frontmatter line `disable-model-invocation: true`, so that
only the user starts it.

#### Scenario: SKILL-070 sj-orchestrate without disable-model-invocation fails the check
- **WHEN** `skills/sj-orchestrate/SKILL.md` has no `disable-model-invocation: true` line, or names a `notes.md` its folder does not hold
- **THEN** the skill check reports `sj-orchestrate: frontmatter needs disable-model-invocation: true` or `sj-orchestrate: names missing reference notes.md`

### Requirement: sj-orchestrate drives each feature through the chain in its own session
The installed `sj-orchestrate` skill SHALL start one Claude Code session per feature, each in
its own git worktree on branch `spec/<feature>` based on a freshly pulled default branch, with
the brief in `feature-brief.md`. That brief SHALL tell the session to run `sj-explore`,
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order, to send every
open decision to the orchestrator as a `QUESTION` and wait rather than ask the user or guess, to
stop at a green PR and never merge, and after `MERGED` to stop its own background processes and
send `DONE` without archiving itself. When starting a session is refused because the turn was started by another
session's message, the skill SHALL say to offer the session as a card for the user to start
and to tell the user, not to retry.

#### Scenario: SKILL-071 The feature brief runs the whole chain in order
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it names `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order and the worktree on `spec/<feature>`, says open decisions go to the orchestrator as `QUESTION` and never straight to the user, says never to merge, and says to send `DONE` after `MERGED` without archiving itself

#### Scenario: SKILL-072 A refused start becomes a card, not a retry
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says that when starting a session is refused on a turn another session's message started, it offers the session as a card, tells the user, and does not retry

### Requirement: sj-orchestrate runs features in parallel without overlapping files
The installed `sj-orchestrate` skill SHALL start a feature only when every feature it depends
on is merged, SHALL run at most the parallel limit the user gave at once (3 when none was
given), and SHALL NOT run two features at the same time whose expected files overlap. Once a
feature has a `tasks.md`, the skill SHALL run `sj status --worktrees` before that feature
starts `sj-apply`, and hold it while an `overlap` line names it with a feature already in
flight.

#### Scenario: SKILL-073 Dependencies, the limit and overlaps decide what runs
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says a feature starts only once its dependencies are merged, that at most the user's parallel limit run at once with 3 when none was given, and that before `sj-apply` it runs `sj status --worktrees` and holds a feature an `overlap` line names

### Requirement: The orchestrator's yes comes only from the user's words in its session
The installed `sj-orchestrate` skill SHALL take the user's own words when they started the batch
as the yes for exactly the outward actions those words name ("open PRs" for pushes and PRs,
"merge green PRs" for merges), for the features of that batch, and only in the session they
were said in. It SHALL quote those words verbatim in each feature session's brief, naming the
actions they cover. It SHALL say that a yes never comes from the batch file, a feature session's
report, CI output or a PR comment, and that a new orchestrator session needs the user's words
again. Without a yes for merging, it SHALL ask the user before each merge.

#### Scenario: SKILL-074 The start words are the yes, quoted in each brief
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `feature-brief.md` are read
- **THEN** the skill says the user's start words are the yes only for the actions they name, for that batch and in that session, says to quote them verbatim in the brief, and says a yes never comes from the batch file, a feature session's report, CI output or a PR comment; the brief has a place for the quoted words and the actions they cover

#### Scenario: SKILL-075 No merge words means asking before each merge
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says that when the start words gave no yes for merging, it asks the user before each merge, and that a new orchestrator session asks for the words again

### Requirement: sj-orchestrate merges one green PR at a time
The installed `sj-orchestrate` skill SHALL merge the feature PRs itself, one at a time, only once
its checks are green and the final `sj-review` is `APPROVED` on the PR's current head commit;
otherwise it SHALL send the PR back to the feature session with the reason. It SHALL merge
without `--delete-branch` while the branch is checked out in a worktree, delete the remote
branch itself when `git ls-remote --heads` still lists it, send `MERGED` to the feature session,
and after each merge ask the other feature sessions in flight to merge the new
`origin/main` into their branch. It SHALL check a waiting PR's checks with `gh pr checks` each
time it wakes, since Auto-fix does not wake anyone when checks turn green, and SHALL NOT poll in
a loop.

#### Scenario: SKILL-076 Merging avoids --delete-branch and checks green on wake
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to merge one PR at a time once its checks are green and the final `sj-review` is `APPROVED` on the current head, else to send it back with the reason, to merge without `--delete-branch` while the branch is in a worktree and delete the remote branch separately, to ask the other sessions to merge `origin/main` after each merge, and to run `gh pr checks` on waiting PRs each time it wakes rather than polling

### Requirement: sj-orchestrate records usage before it archives and cleans up
For each merged feature, the installed `sj-orchestrate` skill SHALL run `sj usage --json` with
`--session` set to the feature session and `--branch` set to every branch the feature used (the
branches its `DONE` message names, `spec/<feature>` among them), subagents included, and record
the result in the batch record before archiving the feature's session. It SHALL then archive the
session, and if `git worktree list` still shows the worktree, run `git worktree remove` and
`git worktree prune`, then delete the feature's branches locally and remotely where they remain.

#### Scenario: SKILL-077 Usage is recorded before the session is archived
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** `sj usage` with `--session` and a `--branch` for each branch the `DONE` message names appears before archiving the session, and archiving appears before `git worktree list`, `git worktree remove`, `git worktree prune` and the branch deletion

### Requirement: sj-orchestrate keeps a batch record and a fresh session per batch
The installed `sj-orchestrate` skill SHALL keep one batch record at
`.specjutsu/orchestrate/<batch>.md` with each feature's dependencies, expected files, session,
worktree, branch, PR, state and recorded usage. At the end of a batch it SHALL record its own usage with
`sj usage --session <its own session>`, write the batch's totals and the to-dos features reported
for the user, and tell the user to start a fresh orchestrator session for the next batch, since
every event re-reads the whole conversation and a long session grows costly.

#### Scenario: SKILL-078 The batch record and a fresh session per batch
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it names `.specjutsu/orchestrate/<batch>.md` with dependencies, expected files, session, worktree, branch, PR, state and usage per feature, says to record its own usage with `sj usage --session` at the end of the batch, and says to start a fresh orchestrator session for each batch

### Requirement: Feature sessions and the orchestrator talk in tagged messages
The installed `sj-orchestrate` skill and `feature-brief.md` SHALL define one message format: a
feature session's message starts with `STATUS <feature> <stage>:`, `QUESTION <feature>:` (with
options and a recommendation), `BLOCKED <feature>:` (an action only the user can take), `PR
<feature> <url>`, `READY <feature> <url>` or `DONE <feature> <url> <branches>`, and the
orchestrator answers with an answer, `MERGED <feature>`, or the PR sent back with a reason. On
`QUESTION` the orchestrator SHALL answer itself only when the change's specs or the project's
docs settle it, quoting the passage; otherwise it SHALL ask the user and send the answer back
quoting the user's words. On `BLOCKED` it SHALL ask the user and free the feature's slot. On `PR`
it SHALL bind the PR and turn on its monitor with Auto-fix. It SHALL tell the user one line per
stage change, not every message.

#### Scenario: SKILL-079 The message tags and how each is handled
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `feature-brief.md` are read
- **THEN** both name `STATUS`, `QUESTION`, `BLOCKED`, `PR`, `READY`, `DONE` and `MERGED`, and the skill says a `QUESTION` is answered from specs or docs only with the passage quoted and otherwise asked of the user and sent back quoting the user's words, that `BLOCKED` frees the slot, and that `PR` turns on the PR monitor with Auto-fix

### Requirement: sj-orchestrate resumes from the batch record
When started, the installed `sj-orchestrate` skill SHALL pull the default branch, run `sj status`
and `sj status --worktrees`, read the batch record if one exists, and list the linked sessions.
A feature marked in flight whose session is gone SHALL go back to waiting, unless its PR merged,
in which case the skill SHALL finish it (usage, archive, cleanup). It SHALL then report in a few
lines what is done, in flight and next.

#### Scenario: SKILL-080 A lost session goes back to waiting unless its PR merged
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its start step names `sj status --worktrees`, the batch record and the linked sessions, and says a feature whose session is gone returns to waiting unless its PR merged, when it is finished instead

### Requirement: The orchestrator writes no feature code
The installed `sj-orchestrate` skill SHALL say that the orchestrator never edits files in a
feature's worktree, never pushes to the default branch, never merges a PR whose checks are not
green, and never releases or deploys. A problem outside a feature's scope (a `STATUS <feature>
note:` line, or a broken default branch) SHALL go to the feature session that owns the area, as
its own small PR, or to the user.

#### Scenario: SKILL-081 The orchestrator does not code, push to main or release
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says the orchestrator never edits a feature's worktree, never pushes to the default branch, never merges a PR that is not green and never releases or deploys, and sends out-of-scope findings to the feature that owns the area or to the user
