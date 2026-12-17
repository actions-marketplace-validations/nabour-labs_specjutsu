## ADDED Requirements

### Requirement: A test keeps proving what it proved at its red commit
For each added or modified scenario that a commit between the merge base and head names in a
`test(<IDs>)` subject, the gate SHALL compare the scenario's tests at head with those at the
last such commit. When they differ, it SHALL run that commit's version of the tests against
head's code, and SHALL fail the scenario unless they pass. Files that changed only because
the base branch was merged in are not the branch's changes. Tests of a `red_on_base = "skip"`
suite, Rust tests inside source files, and changes with a `refactor` or `spike` exemption are
not checked.

#### Scenario: GATE-150 A test weakened in the green commit fails
- **WHEN** `test(TXT-002): red` asserts `slugify("  Hello,  World! ") == "hello-world"`, and `feat(TXT-002): green` changes the input to `"Hello World"` and adds `s.to_lowercase().replace(' ', "-")`
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002` naming the test, and a `fix:` line naming the red commit

#### Scenario: GATE-151 A test weakened in any other commit fails
- **WHEN** the same edit to the test is made in a later commit with the subject `chore: tidy`
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`

#### Scenario: GATE-152 [keep] A renamed or reformatted test passes
- **WHEN** the `feat(TXT-002)` commit renames the test function and reformats its body, and the red commit's version passes on head's code
- **THEN** `sj gate --base main` passes and prints no `test-weakened` or `test-changed` line

#### Scenario: GATE-153 [keep] A strengthened test passes
- **WHEN** the `feat(TXT-002)` commit adds a second assertion to the test, and the red commit's version passes on head's code
- **THEN** `sj gate --base main` passes

#### Scenario: GATE-154 A test that no longer compiles needs a test commit
- **WHEN** the `feat(TXT-002)` commit renames `slugify` to `slug` in the code and in the test, so the red commit's version doesn't compile on head's code
- **THEN** `sj gate --base main` exits 1 with `fail    test-changed TXT-002` and a `fix:` line that says to commit the updated test as `test(TXT-002): …`

#### Scenario: GATE-155 A helper weakened after red fails
- **WHEN** the red commit adds a test and the support file it asserts through, and a later `feat(TXT-002)` commit edits only the support file so its assertion always holds
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`

#### Scenario: GATE-156 [keep] An unchanged test is not run again
- **WHEN** no test or support file of TXT-002 changed since `test(TXT-002): red`
- **THEN** the gate makes no extra test run for TXT-002

#### Scenario: GATE-157 [keep] A branch without test commits is gated as before
- **WHEN** no commit between the merge base and head has a `test(…)` subject naming TXT-002, and its test is red on base and green at head
- **THEN** `sj gate --base main` passes

#### Scenario: GATE-160 [keep] The replay writes nothing outside its checkout
- **WHEN** head tracks `data.txt` as a symlink to a file outside the repository containing `precious`, `data.txt` is a regular file containing `local` in the working tree, and a test of TXT-002 changed since its red commit
- **THEN** after `sj gate --base main` the file outside the repository still contains `precious`

#### Scenario: GATE-161 A replay that cannot run stops the gate
- **WHEN** a test of TXT-002 changed since its `test(TXT-002)` commit and the suite writes no report when run on that commit's tests
- **THEN** `sj gate --base main` exits 2 with a message naming `test-drift` and `TXT-002`

### Requirement: Tests changed by a later test commit are shown
The gate SHALL compare against the last `test(<IDs>)` commit naming the scenario, so a test
can be corrected deliberately, and SHALL warn when such a
commit changed an existing test of the
scenario after a `feat` commit naming it.

#### Scenario: GATE-158 A correction in a test commit is allowed and listed
- **WHEN** after `feat(TXT-002): green`, a commit `test(TXT-002): accept underscores` changes the test's expected value, and the code is changed to match
- **THEN** `sj gate --base main` passes with `warn    test-edited TXT-002 after its code, in <short sha> test(TXT-002): accept underscores`

#### Scenario: GATE-159 [keep] A new test added by a later test commit is not listed
- **WHEN** after `feat(TXT-002): green`, a commit `test(TXT-002): red` adds a second test and leaves the first as it was
- **THEN** the gate prints no `test-edited TXT-002` line

#### Scenario: GATE-162 An empty test commit does not hide an earlier edit
- **WHEN** `feat(TXT-002): green` weakened the test of `test(TXT-002): red`, and a later commit `test(TXT-002): red` changes no files
- **THEN** `sj gate --base main` prints `warn    test-edited TXT-002 after its code, in <short sha>`, naming the `feat` commit that changed the test

#### Scenario: GATE-163 [keep] A fixture changed on the base branch is not a weakening
- **WHEN** a test of TXT-002 reads a fixture, and after `feat(TXT-002): green` main changes that fixture together with the code that uses it and is merged into the branch
- **THEN** `sj gate --base main` passes with no `test-weakened` or `test-changed` line

#### Scenario: GATE-164 A fixture rewritten by a test commit is listed
- **WHEN** after `feat(TXT-002): green`, a commit `test(TXT-002): refresh fixture` changes the expected output in a support file the test asserts against, and no test function
- **THEN** `sj gate --base main` prints `warn    test-edited TXT-002 after its code, in <short sha> test(TXT-002): refresh fixture`

#### Scenario: GATE-166 A value shared below another scenario's test is still checked
- **WHEN** TXT-002's test asserts against a variable written below TXT-003's test in the same file, and `feat(TXT-002): green` changes that variable together with lazy code
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`, even though TXT-003's test sits between them

#### Scenario: GATE-167 Every commit that edited the test is named
- **WHEN** `feat(TXT-002): green` is followed by `chore: unrelated fixture` (touching only a file TXT-002 doesn't use), then `feat(TXT-002): simplify`, which weakens TXT-002's test, then an empty `test(TXT-002): red`
- **THEN** `sj gate --base main` prints `warn    test-edited TXT-002 after its code, in <short sha>` naming the `simplify` commit

#### Scenario: GATE-168 [keep] Commits before the code are not listed as after it
- **WHEN** `test(TXT-002): red` is followed by `test(TXT-003): red` (which changes only a fixture of TXT-003), then `feat(TXT-002): green`, then `test(TXT-002): add a case` which only adds a test
- **THEN** `sj gate --base main` prints no `test-edited TXT-002` line
