## Context

`drift::build_map` hashes the work tree, compares it with the hash stored in the map, and then
writes the new map into that same tree. The gate's built-in rule and the tree hash already leave
out `.specjutsu/ledger/` (GATE-095, LEDGER-023), but not the map next to it.

## Goals / Non-Goals

**Goals:** the map never changes the tree hash and is never an unspecified change.

**Non-Goals:** changing where the map is written or what `sj adopt` adds to `.gitignore`.

## Decisions

- **One list of the files specjutsu writes for itself**, the ledger folder and the map, in
  `config.rs`. The tree hash and the gate's built-in rule both read it, so a file can't be
  known to one and not the other, which is how this bug was left over.
- Alternatives considered:
  - *Have `sj adopt` ignore the map as well*: does nothing for repositories already adopted,
    and CI restores the map whatever `.gitignore` says.
  - *Leave out all of `.specjutsu/`*: wider than what specjutsu writes, so anything else put
    there would skip the gate unseen.

## Risks / Trade-offs

- [A map built before the fix holds a hash that included an older map] -> it is rebuilt once.
