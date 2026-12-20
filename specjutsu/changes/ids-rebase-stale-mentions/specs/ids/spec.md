## ADDED Requirements

### Requirement: sj ids rebase names the mentions it leaves
For each renumber, `sj ids rebase` SHALL print an indented line `still names <OLD>: <file>:<line>`
for every line that names the old ID as a whole word once its edits are made, in the project's UTF-8
text files that git tracks or would track (untracked and not ignored), ordered by file, then line. It
SHALL NOT list a line that the same file holds at the tip of `<ref>`, which is the base's own
mention, nor any line of specjutsu's own files, `.specjutsu/ledger/` and the coverage map, which
name old IDs by design. It SHALL leave the listed lines unchanged, and they SHALL NOT change the
exit code.

#### Scenario: IDS-061 A source comment that still names the old ID is listed
- **WHEN** after the IDS-029 setup `main` has `src/sub.rs` whose line 1 is `// Subtracts (MATH-002).`,
  `feature` has merged `main` and has `src/mult.rs` whose line 1 is `// Multiplies (MATH-002).` and
  line 2 is `// Not MATH-0021.`, git doesn't ignore `.specjutsu/ledger/old.jsonl`, whose line 1 names
  `MATH-002`, and `sj ids rebase --base main` runs
- **THEN** under `renumbered MATH-002 to MATH-003 (Multiplies)` it prints the indented line
  `still names MATH-002: src/mult.rs:1`, prints no other `still names` line, leaves all three
  files byte-identical and exits 0
