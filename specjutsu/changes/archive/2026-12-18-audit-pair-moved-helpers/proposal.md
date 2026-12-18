## Why

`sj audit` (and so `sj gate`) reports `weakened-test <file> › <helper>` when a same-file helper
loses assertions. A helper with no same-named helper in its own file at base is compared with the
most-asserting same-named helper in any other base file that no longer defines it at head. When a
change moves many files at once, every moved helper counts as "no longer defined" in all the
others, so a private `answer` with 1 assertion is measured against another file's `answer` with 2
and reported as weakened, though no body changed. Moving sj-cli's 107 test files into one test
binary raised 8 such false positives and needed 8 `Specjutsu-Allow` trailers to pass.

## What Changes

- A helper in a file that git reports as renamed from a base file is compared with the helper
  of its name in that base file, and only that one.
- A helper in any other file keeps today's comparison (a helper moved into another existing file
  is still compared by name, AUDIT-065).

## Capabilities

### Modified Capabilities

- `audit`: how a head helper without a same-file base counterpart is paired.

## Impact

- `crates/sj-core/src/git.rs`: a `renames` query (`git diff -M --name-status`).
- `crates/sj-core/src/audit.rs`: `check_helpers` takes the renames.
- Docs: README and manual describe the helper rule; checked and updated in the same change.
