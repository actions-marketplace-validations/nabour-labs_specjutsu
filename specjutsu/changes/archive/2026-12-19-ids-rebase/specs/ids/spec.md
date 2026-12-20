## ADDED Requirements

### Requirement: sj ids rebase renumbers the branch's clashing IDs
`sj ids rebase --base <ref>` SHALL find the scenario IDs that clash with `<ref>` by the gate's
rules: an ID the branch adds that the tip of `<ref>` uses for a scenario with other text
(`id-taken`), and an ID defined twice at head (`duplicate-id`). A scenario with the same text on
both sides SHALL NOT be a clash. For each clash it SHALL renumber the branch's scenario, the one
whose text the tip of `<ref>` doesn't have, and never the other one. A MODIFIED copy, a
scenario under `## MODIFIED Requirements` whose requirement and scenario name match a scenario
in `specs/` at head or at the tip of `<ref>`, SHALL keep its original's ID; every other scenario of an open
change, under `## ADDED Requirements` or new under a MODIFIED requirement, is the branch's own. For a duplicate,
the copy whose text the tip of `<ref>` doesn't have SHALL be renumbered, whichever the gate
names first; when both copies are the branch's, only the second one, as the gate names them. The new ID SHALL be the
next free one, counted as the gate counts it (GATE-103), and several clashes SHALL get distinct
numbers, in the order of their old IDs. It SHALL write the new ID in the scenario's heading in
its open change's delta spec, in that change's `tasks.md`, and in the tests linked to the
branch's scenario. It SHALL print one line per renumber,
`renumbered <OLD> to <NEW> (<scenario name>)`, followed by an indented line per changed file,
and exit 0. A linked test whose link it can't rewrite, or whose link is a line that a test the tip
of `<ref>` links to the old ID also reads, SHALL be left unchanged and named on an indented
`not renumbered: <file>:<line> <test>` line. With no clash it SHALL print `0 clashes`, change no file and exit 0.

#### Scenario: IDS-029 An ID the base branch took after the fork is renumbered
- **WHEN** `main` and branch `feature` fork with `MATH-001` in `specs/math/spec.md`, `main` then
  adds `MATH-002 Subtracts`, `feature` adds `MATH-002 Multiplies` in open change `mult`, and
  `sj ids rebase --base main` runs on `feature`
- **THEN** the heading in `changes/mult/specs/math/spec.md` reads
  `#### Scenario: MATH-003 Multiplies`, it prints `renumbered MATH-002 to MATH-003 (Multiplies)`
  and exits 0
- **AND** `sj gate --base main` then reports no `id-taken` failure

#### Scenario: IDS-030 Task lines follow the new ID
- **WHEN** the IDS-029 change's `tasks.md` holds `- [ ] 1.1 Multiply (MATH-002)` and
  `- [ ] 1.2 Edge cases (MATH-002..004)`, where `MATH-003` and `MATH-004` are the change's own
  and do not clash, and the rebase gives `MATH-002` the number `MATH-005`
- **THEN** the lines read `- [ ] 1.1 Multiply (MATH-005)` and
  `- [ ] 1.2 Edge cases (MATH-005, MATH-003..004)`, and no other byte of `tasks.md` changes

#### Scenario: IDS-031 Tests linked to the branch's scenario follow the new ID
- **WHEN** after the IDS-029 setup `feature` has `fn math_002_multiplies()` and a test under
  `// spec: MATH-002`, `main` has `fn math_002_subtracts()`, `feature` has merged `main`, and
  `sj ids rebase --base main` runs
- **THEN** `feature`'s tests read `fn math_003_multiplies()` and `// spec: MATH-003`, and
  `fn math_002_subtracts()` is unchanged

#### Scenario: IDS-040 A test linked through its group follows the new ID
- **WHEN** after the IDS-029 setup `feature` has `tests/mult.test.ts` with
  `describe("MATH-002 Multiplies", () => { it("by one", ...) })` and `tests/test_mult.py` with
  `@pytest.mark.spec("MATH-002")` on `class TestMult` holding `def test_by_one(self)`, and
  `sj ids rebase --base main` runs
- **THEN** the title reads `describe("MATH-003 Multiplies"`, the marker reads
  `@pytest.mark.spec("MATH-003")`, and no other byte of either file changes

#### Scenario: IDS-041 A spec comment above a doc block follows the new ID
- **WHEN** after the IDS-029 setup `feature` has `tests/mult.test.ts` with `// spec: MATH-002`, then
  `/** Multiplies by one. */`, then `it("multiplies", ...)`, and `sj ids rebase --base main` runs
- **THEN** the comment reads `// spec: MATH-003`, and no other byte of the file changes

#### Scenario: IDS-042 A link shared with the base's test is left and named
- **WHEN** `main` has `tests/math.test.ts` with `describe("MATH-002", () => { it("subtracts", ...) })`
  after the fork, `feature` merges `main`, adds `it("multiplies", ...)` inside that `describe`
  for its own `MATH-002 Multiplies`, and `sj ids rebase --base main` runs
- **THEN** `tests/math.test.ts` is byte-identical, and under
  `renumbered MATH-002 to MATH-003 (Multiplies)` it prints the indented line
  `not renumbered: tests/math.test.ts:<line> MATH-002 > multiplies`, and exits 0

#### Scenario: IDS-032 A duplicate after merging the base renumbers the change's copy
- **WHEN** `feature` adds `MATH-002 Multiplies` in open change `mult`, merges `main`, which has
  `MATH-002 Subtracts` in `specs/math/spec.md`, and `sj ids rebase --base main` runs
- **THEN** `changes/mult/specs/math/spec.md` reads `MATH-003 Multiplies`, and
  `specs/math/spec.md` is byte-identical

#### Scenario: IDS-045 A duplicate with a base open change renumbers the branch's copy
- **WHEN** `main` adds open change `sub` with `MATH-002 Subtracts` after the fork, `feature` adds
  open change `mult` with `MATH-002 Multiplies`, `feature` merges `main`, and
  `sj ids rebase --base main` runs
- **THEN** `changes/mult/specs/math/spec.md` reads `MATH-003 Multiplies`, `changes/sub/specs/math/spec.md`
  is byte-identical, and `sj gate --base main` then reports no `duplicate-id` failure

#### Scenario: IDS-033 Several clashes get distinct numbers
- **WHEN** `main` has `MATH-001` to `MATH-003` after the fork, `feature` adds `MATH-002 Multiplies`
  and `MATH-003 Divides` with other text, and `sj ids rebase --base main` runs
- **THEN** it prints `renumbered MATH-002 to MATH-004 (Multiplies)` then
  `renumbered MATH-003 to MATH-005 (Divides)`

#### Scenario: IDS-034 The same scenario on both sides is left alone
- **WHEN** `feature` adds `MATH-002 Subtracts` with the same steps that `main` added after the
  fork, and `sj ids rebase --base main` runs
- **THEN** it prints `0 clashes`, exits 0 and no file changes

#### Scenario: IDS-038 A duplicate inside the branch renumbers only the second copy
- **WHEN** the base tip has no `MATH-005`, open changes `add` and `mult` on `feature` both ADD a
  `MATH-005` scenario with other text, and `sj ids rebase --base main` runs
- **THEN** only the copy that `sj gate`'s `duplicate-id MATH-005` line names second is renumbered,
  to `MATH-006`, and the other copy keeps `MATH-005`

#### Scenario: IDS-039 A MODIFIED copy is never renumbered
- **WHEN** an open change on `feature` has a MODIFIED copy of `MATH-002 Subtracts` with reworded
  steps, so the base tip has `MATH-002` with other text, and `sj ids rebase --base main` runs
- **THEN** it prints `0 clashes`, and the MODIFIED copy still reads `MATH-002`

#### Scenario: IDS-043 A new scenario under a MODIFIED requirement is renumbered
- **WHEN** an open change on `feature` has `## MODIFIED Requirements` › `### Requirement: Math`
  holding a copy of `MATH-001 Adds` and a new `MATH-002 Multiplies`, `main` added `MATH-002
  Subtracts` after the fork, and `sj ids rebase --base main` runs
- **THEN** it prints `renumbered MATH-002 to MATH-003 (Multiplies)`, and the copy still reads
  `MATH-001 Adds`

### Requirement: sj ids rebase --dry-run writes nothing
With `--dry-run`, `sj ids rebase` SHALL print the same lines with `would renumber` in place of
`renumbered`, change no file and write nothing to the ledger, and SHALL exit 1 when there is a
clash and 0 when there is none.

#### Scenario: IDS-035 A dry run lists the renumbers
- **WHEN** `sj ids rebase --base main --dry-run` runs in the IDS-029 setup
- **THEN** it prints `would renumber MATH-002 to MATH-003 (Multiplies)`, exits 1, and no file
  under the project or `.specjutsu/ledger/` changes

### Requirement: sj ids rebase refuses what it can't renumber safely
`sj ids rebase` SHALL exit 2 and change no file when `<ref>` names no commit, when a git
merge, rebase or cherry-pick is in progress (its scenarios would look like the branch's own), or when the
branch's side of a clash is not in an open change, such as a scenario already archived into
`specs/`. The message SHALL name the ID and its file, and say to renumber it by hand.

#### Scenario: IDS-036 An unknown base is refused
- **WHEN** `sj ids rebase --base no-such-branch` runs
- **THEN** it exits 2 naming `no-such-branch`, and no file changes

#### Scenario: IDS-037 A clash outside an open change is refused
- **WHEN** `feature` has archived its change, so `MATH-002 Multiplies` is in
  `specs/math/spec.md`, `main` has `MATH-002 Subtracts`, and `sj ids rebase --base main` runs
- **THEN** it exits 2 naming `MATH-002` and `specs/math/spec.md` and saying to renumber it by
  hand, and no file changes

#### Scenario: IDS-044 A merge in progress is refused
- **WHEN** `feature` runs `git merge main` and stops on a conflict, so the merge is not committed,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a merge is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-046 A rebase in progress is refused
- **WHEN** `feature` runs `git rebase main` and stops on a conflict, and `sj ids rebase --base main`
  runs
- **THEN** it exits 2 saying a rebase is in progress and to commit or abort it first, and no file
  changes
