## MODIFIED Requirements

### Requirement: The tree hash identifies the code that ran
The tree hash SHALL identify the working tree's contents, including uncommitted and untracked files that git does not ignore, and SHALL leave out the project's own `.specjutsu/ledger/` folder and `.specjutsu/coverage-map.json` whether or not git ignores them. Computing it SHALL NOT change the user's index, staged changes or working tree.

#### Scenario: LEDGER-004 [keep] Uncommitted edits change the tree hash
- **WHEN** `sj test` runs, a source file is edited without committing, and `sj test` runs again
- **THEN** the two runs record different tree hashes

#### Scenario: LEDGER-005 [keep] Recording leaves the index untouched
- **WHEN** `sj test` runs in a repository with some changes staged and some unstaged
- **THEN** after the run, `git status` shows exactly the same staged and unstaged changes as before

#### Scenario: LEDGER-023 [keep] Red then green without a code change is not proven when the ledger isn't ignored
- **WHEN** `.gitignore` doesn't cover `.specjutsu/`, `sj test` fails FOO-001 because of a file outside the repository, and `sj test` passes once that file is removed, with no edit in between
- **THEN** both runs record the same tree hash, and `sj ledger FOO-001` prints `open    FOO-001  latest passed`

#### Scenario: LEDGER-024 [keep] A committed ledger or a project in a subfolder doesn't change the hash
- **WHEN** `runs.jsonl` grows after it was committed, or belongs to a project in the subfolder `app/` of the git repository
- **THEN** the project's tree hash is the same before and after
