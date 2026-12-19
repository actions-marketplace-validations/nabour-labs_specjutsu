## ADDED Requirements

### Requirement: A renumber carries a test's records to the new ID
When `sj ids rebase` renumbers a scenario, it SHALL append one `renumbered` record to the ledger
naming the old ID, the new ID and the paths of the tests it moved. `sj ledger` SHALL count every
earlier record of those tests under the old ID as a record of the new ID. Records of other
tests SHALL keep the old ID. The ledger SHALL stay append-only: no earlier record changes.

#### Scenario: LEDGER-025 Red before green survives a renumber
- **WHEN** the ledger holds a `failed` record for `MATH-002` from test `math_002_multiplies` on
  tree A and a later `passed` record on tree B, and `sj ids rebase` then renumbers `MATH-002`
  to `MATH-003` for that test
- **THEN** `sj ledger MATH-003` reports `MATH-003` as red-before-green proven, latest result
  passed
- **AND** the ledger's earlier records are byte-identical

#### Scenario: LEDGER-026 Other tests' records keep the old ID
- **WHEN** the ledger also holds, after the LEDGER-025 records, a `failed` record for `MATH-002`
  from test `math_002_subtracts`, which the renumber did not move
- **THEN** `sj ledger MATH-002` reports `MATH-002` latest failed, and `sj ledger MATH-003` still
  reports `MATH-003` proven, latest passed

#### Scenario: LEDGER-027 A same-named test in another file keeps the old ID
- **WHEN** the ledger holds a `failed` record for `MATH-002` from `tests/test_mult.py::TestMath::test_by_one`
  and a later `failed` record for `MATH-002` from `tests/test_sub.py::TestMath::test_by_one`, and
  `sj ids rebase` renumbers `MATH-002` to `MATH-003` only for the first
- **THEN** `sj ledger MATH-002` still reports `MATH-002` latest failed from the second test's record,
  and the `renumbered` record names `tests/test_mult.py::TestMath::test_by_one` only
