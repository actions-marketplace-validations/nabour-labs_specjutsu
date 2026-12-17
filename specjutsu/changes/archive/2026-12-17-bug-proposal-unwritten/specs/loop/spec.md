## ADDED Requirements

### Requirement: sj instructions asks for the proposal of a fresh bug scaffold
With no `<artifact>`, `sj instructions <change>` SHALL treat a `proposal.md` that is identical to the scaffold written by `sj spec new --bug` as unwritten, and one that differs from both that scaffold and the resolved template as written.

#### Scenario: LOOP-147 A fresh bug scaffold is asked for its proposal
- **WHEN** `sj instructions d` runs right after `sj spec new d --bug`
- **THEN** it prints `artifact proposal`

#### Scenario: LOOP-148 [keep] An edited bug proposal counts as written
- **WHEN** a line is added to the `proposal.md` of `sj spec new d --bug`, then `sj instructions d` runs
- **THEN** it prints `artifact specs`
