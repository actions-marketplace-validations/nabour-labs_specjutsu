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
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order, to ask
the user, in the feature session, the `sj-clarify` questions, and to report its state at the end
of each turn. When starting a session is refused because the turn was started by another
session's message, the skill SHALL say to offer the session as a card for the user to start
and to tell the user, not to retry.

#### Scenario: SKILL-071 The feature brief runs the whole chain in order
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it names `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order, the worktree on `spec/<feature>`, and says the `sj-clarify` questions go to the user in that session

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
its checks are green. It SHALL merge without `--delete-branch` while the branch is checked out
in a worktree, and after each merge ask the other feature sessions in flight to merge the new
`origin/main` into their branch. It SHALL check a waiting PR's checks with `gh pr checks` each
time it wakes, since Auto-fix does not wake anyone when checks turn green, and SHALL NOT poll in
a loop.

#### Scenario: SKILL-076 Merging avoids --delete-branch and checks green on wake
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to merge one PR at a time once its checks are green, without `--delete-branch` while the branch is in a worktree, to ask the other sessions to merge `origin/main` after each merge, and to run `gh pr checks` on waiting PRs each time it wakes rather than polling

### Requirement: sj-orchestrate records usage before it archives and cleans up
For each merged feature, the installed `sj-orchestrate` skill SHALL run
`sj usage --branch spec/<feature> --json` and record the result in the batch file before
archiving the feature's session, then archive the session, remove its worktree with
`git worktree remove`, delete the local branch and the remote branch if the merge did not, and
check `git worktree list` for leftovers.

#### Scenario: SKILL-077 Usage is recorded before the session is archived
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** `sj usage --branch spec/<feature>` appears before archiving the session, and archiving appears before `git worktree remove`, the branch deletion and `git worktree list`

### Requirement: sj-orchestrate keeps a batch record and a fresh session per batch
The installed `sj-orchestrate` skill SHALL keep one batch record at
`.specjutsu/orchestrate/<batch>.md` with each feature's dependencies, expected files, session,
worktree, branch, PR, state and recorded usage. At the end of a batch it SHALL write the batch's
totals there and tell the user to start a fresh orchestrator session for the next batch, since a
long session grows costly.

#### Scenario: SKILL-078 The batch record and a fresh session per batch
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it names `.specjutsu/orchestrate/<batch>.md` with dependencies, expected files, session, worktree, branch, PR, state and usage per feature, and says to start a fresh orchestrator session for each batch
