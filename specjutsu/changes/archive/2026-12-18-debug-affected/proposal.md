## Why

`sj-debug` ends a fix with `sj test <package>` "to check nothing else broke". `sj test --affected`
now runs what the branch's changes could break, and the implementer prompts already use it. The
bug-fix path should check the same way. Reproducing a bug keeps `sj test <package>`: there may be
no changes yet to compute "affected" from.


Size: small

## What Changes

- `sj-debug` Phase 4 checks a fix with `sj test --affected`.

## Capabilities

### New Capabilities


### Modified Capabilities

- skills: the `sj-debug` check after a fix.

## Impact

`skills/sj-debug/SKILL.md` and its synced and installed copies; CHANGELOG.
