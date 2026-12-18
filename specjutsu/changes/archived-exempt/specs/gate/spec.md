## ADDED Requirements

### Requirement: An exemption survives archiving the change
The gate SHALL count the `Exempt:` line of a change's `proposal.md` after `sj spec archive` moves
the folder to `changes/archive/`, when the branch touched that archived folder, and SHALL NOT count
the `Exempt:` line of an archived proposal that the branch did not touch.

#### Scenario: GATE-176 An archived proposal's exemption still counts
- **WHEN** a branch changes `src/lib.rs` with no scenario and adds `changes/archive/2026-12-18-slug/proposal.md` containing `Exempt: refactor — pure`, and `sj gate --base main` runs
- **THEN** it exits 0 with `gate: pass` and an `exempt  refactor` line

#### Scenario: GATE-177 [keep] An archived proposal already on the base exempts nothing
- **WHEN** `main` already holds `changes/archive/2026-01-01-old/proposal.md` containing `Exempt: refactor — pure`, a branch changes `src/lib.rs` with no scenario and no exemption of its own, and `sj gate --base main` runs
- **THEN** it exits 1 with `unspecified change: src/lib.rs`

#### Scenario: GATE-178 [keep] An open change's proposal still exempts it
- **WHEN** a branch changes `src/lib.rs` with no scenario and adds `changes/slug/proposal.md` containing `Exempt: refactor — pure`, and `sj gate --base main` runs
- **THEN** it exits 0 with `gate: pass` and an `exempt  refactor` line
