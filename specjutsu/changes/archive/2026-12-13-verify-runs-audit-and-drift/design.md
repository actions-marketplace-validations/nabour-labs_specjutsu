## Context

`sj gate` (`gate::run`, gate.rs ~1576) evaluates its rules, then calls `audit::run` with
`registry: false` and `merge_audit`, then `drift::run` and `merge_drift`. `sj verify`
(`agent_loop/verify.rs`) reuses `gate::prepare`, the baseline rules, the exemption rules and
`gate::unspecified`, but never the audit or drift. So the audit's failures, and drift under
`[drift] fail = true`, reach the agent only from CI.

## Goals / Non-Goals

**Goals:**

- Every audit or drift finding that fails the gate on a tree also fails `sj verify` on it,
  with the same line and the same fix.
- No new false positives relative to CI: same functions, same range, same allow trailers.

**Non-Goals:**

- Changing what the audit or drift find (helper-following assertion counting is a separate
  change).
- Registry lookups in verify.

## Decisions

1. **Call `audit::run` and `drift::run` from verify, as the gate does.** The gate already
   builds both from `root` and `base`; verify passes its resolved base (the default branch,
   or `HEAD` under LOOP-067). Rejected: reimplementing the checks inside verify, which would
   drift from the gate.
2. **Audit the whole branch, not the change's scenario tests.** The gate does, so any
   narrower scope breaks parity again. The audit is static: a git diff and a regex scan, 3.4 s
   for 10 commits and 6.5 s for 40 commits (309 files) on this repository with a debug build.
   That is small next to the test runs verify already does. Rejected: auditing only tests
   linked to added or modified scenarios (an added `#[ignore]` on an unrelated test, the case
   the audit exists for, would pass verify).
3. **Failures are problems, warnings are warnings.** A failure becomes a `Problem` with kind
   `audit` or `drift`, the finding's line as its message and the gate's fix as its hint.
   `Problem` gains the allow trailer next to its hint, which the CLI prints under `fix:` as
   the gate does. Audit warnings (`rewritten-expectation`) and drift warnings go to a
   new `gate_warnings` list, printed on stdout as `warn    <line>` before the `verify:` line,
   as the gate prints them and as verify already prints `assumed` and `slow` (LOOP-055).
   verify's own `warnings` (ledger write errors, baseline adoption) stay on stderr. Allowed findings and drift `info` lines are left out, as they never fail the
   gate. Rejected: warnings only (verify could still say ok while CI fails).
4. **Registry checks stay off.** The gate never runs them (AUDIT-013), and verify must work
   offline.

## Risks / Trade-offs

- [Verify gets slower on long branches] → It is a few seconds of git reads. If it matters,
  the audit can share the merge-base and changed-file list `gate::prepare` already computed.
- [Teams with noisy audit findings now see them before CI] → They saw them in CI anyway. The
  fix hint and allow trailer say how to resolve each one.
- [Conflict with `prove-red-against-base-source`, which also edits verify.rs near the
  unspecified-change check] → Base the implementation on main after that PR merges.

## Scenarios that already held on base

Before this change verify ran no audit, so "an allowed finding doesn't fail verify" and "verify
makes no registry lookups" were true on main. A test of either alone can't fail on base, and the
gate would fail it as `green-on-base`. LOOP-102 and LOOP-103 therefore each pair the guarded
behaviour with an audit failure that only this change reports, so their tests fail on base.

## Skill size

The sj-verify skill body has a 6000-byte limit (SKILL-002). To fit the new table row, its
Report section drops "If you edited anything after the run, run it again.", which repeats
"after the last edit" in the sentence before it and the gate's "Did it run after my last edit"
question.
