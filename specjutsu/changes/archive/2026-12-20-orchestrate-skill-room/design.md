## Context

`SKILL.md`'s body limit is 6,000 bytes and a reference file's is 8,000 (SKILL-010). The
orchestrator skill already keeps intake, usage and model steps in reference files. Its sections,
by size: start 1,139, starting a feature 1,193, merge gate 786, feature done 742, messages 736,
start words 672, rules 285, end of the batch 265.

## Goals / Non-Goals

- Goal: room for the next rules without trimming, about 750 bytes.
- Goal: the moved steps keep their exact words, so no rule is lost.
- Non-goal: changing what the orchestrator does, or the 6,000-byte limit.

## Decisions

- **Move "Feature done" and "End of the batch" together, into `finish.md`.** They run after a
  merge, in order, and only five tests read them. Rejected: moving "Starting a feature" (larger,
  but it is the core of the skill and many more tests read it), and moving "Rules" (they apply
  throughout and belong in view).
- **Keep both headings in `SKILL.md` with a pointer paragraph.** The orchestrator still sees where
  each step belongs. Rejected: one combined pointer line, which hides the end-of-batch step.
- **No new size target in a scenario.** A scenario with a tighter limit would recreate the same
  problem at a lower number. SKILL-010 keeps the 6,000-byte limit.

## Risks / Trade-offs

- The orchestrator has to open one more file when a feature merges. The pointer paragraph lists
  what is there, so it knows to.
