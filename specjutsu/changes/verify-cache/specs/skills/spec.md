## ADDED Requirements

### Requirement: sj-verify is short and leaves fixes to the output
The installed `sj-verify` skill SHALL be at most 500 words, frontmatter included. It SHALL NOT
have a table of problem lines; it SHALL say to follow the `fix:` line printed under a problem
line, and how to handle a line that has none. It SHALL keep the rule that only `verify: ok` means done, the `[keep]` rule for a
scenario whose behaviour did not change, and the rule that a subagent's report is not evidence.

#### Scenario: SKILL-037 sj-verify has no problem-line table and fits 500 words
- **WHEN** the installed `sj-verify/SKILL.md` is read
- **THEN** it has at most 500 words, no line starting `| Line |`, and it names `fix:`, `verify: ok`, `[keep]` and `cached`

## REMOVED Requirements

### Requirement: The sj-verify skill names non_source as a fix for unspecified changes
**Reason**: `sj verify` prints the same three fixes, `non_source` included, in the `fix:` line
under every `unspecified change` problem, so the skill no longer repeats them. The skill keeps
the rule that an exemption or a `non_source` entry needs the user's OK.
**Migration**: None; follow the `fix:` line.
