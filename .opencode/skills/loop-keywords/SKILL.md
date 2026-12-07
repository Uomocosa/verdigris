---
name: loop-keywords
description: verdigris keyword loop (CR 701/702 keywords in crates/vocabulary/src/keywords) — one proposer over /propose-next-keywords, rank, then implement the blocks and keywords one job at a time red-first with workers, gate, commit, push on the current branch, report. Follows loop-core. User-invoked only (/loop-keywords [--hours H] [--mode propose] [tier overrides] [notes]).
disable-model-invocation: true
---

# verdigris keyword loop

**First load the `loop-core` skill** (it loads `opencode-orchestrator`, `orchestrator-core` and
`model-roster`) and follow it. This file fills loop-core's slots for keywords.

Request: $ARGUMENTS

**Working directory.** The clone the session is in (`git rev-parse --show-toplevel`); it must
be a verdigris clone with `crates/vocabulary/src/keywords/`. Every shell call starts with
`cd "<that root>" &&`; workers are launched from it.

**Branch check.** Note `git branch --show-current` in plan.md and stay on it. Never switch.
Read `docs/WORKFLOW.md`: keyword files and `crates/vocabulary/` are shared paths; list every
file touched outside the branch's home area in the branch note's "Touched outside the home area".

Run on your own from start to report. You and the workers may commit and push as you see fit,
always on the current branch.

## GOAL

One more keyword working end to end (card syntax + engine + red-first MockGame test), or one
building block that the next keywords need, landed with its first keyword.

## PICKER

0. Reuse: if a `proposal.md` (or `PLAN.md`) from an earlier keyword run exists and its next
   steps are not done yet (`ls crates/vocabulary/src/keywords/`, `git log`), reuse its order and
   skip research. Say so in plan.md.
1. Research: one FREE_MODEL worker, `--agent plan`, prompt
   `/propose-next-keywords --out <work dir> <user notes>`. Save its final message as
   `<work dir>/proposal.md` if it could not write.
2. Check the proposal yourself before ranking: cited `file:line`s are real, the keyword has no
   file yet, the test card is real (real name, real Oracle text), the proposed red test extends
   an existing test. Drop or fix what fails.
3. Show the user nothing yet: rank into plan.md (block, keywords, decision IMPLEMENT / PARKED /
   DROPPED, reason). In `--mode propose` stop here and report the plan with its code previews.
4. Order: free keywords (no new block) first, then blocks by keywords unlocked per file
   touched. Re-rank after each job.

## Jobs

- One job = one block with its FIRST keyword, or one keyword on existing blocks. One brief
  (`brief-<id>.md`), one worker, one commit `feat(vocabulary): <keyword> <CR> [+ <block>]`.
- The brief gives the keyword's `abilities()` body from the proposal as **Design (decided)**
  and says: adjust only if the compiler or lints force it, and report the forced spelling.
- Every brief: read `worker-env.md` first; load `verdigris-vocabulary` and do its §3 step 1
  rules check (quote the CR with sub-rules in the keyword file's doc comment); file name per
  VRDG003 (no restated sub-rule ids); test card with real name and Oracle text.
- `worker-env.md` copies the last keyword run's env (PATH, gates, test-run cap 3, foreground
  runs, "You are the worker, never delegate", commit trailer, branch note, report file).

## ORACLE

- Fast: the extended test is red before and green after; `just fmt`, `just clippy`,
  `just lint` green.
- Full: `just test` by the worker before commit; the push hook is the full gate.

## STOPS (in addition to loop-core)

- A lint or clippy rule refuses the decided syntax: the worker uses the plainest fallback and
  reports it. Never edit `lele.toml` or `clippy.toml`; collect "allow X in clippy.toml" ideas
  for the user in the report.
- A block whose design is not in the proposal (an open design choice) → park it and ask the
  user at the end, keep going with the next item.
- New card syntax is allowed (memory: verdigris new card syntax OK); list every addition in
  the report for review.
- A known CR mismatch: done only once it is in the keyword file's `# Notes` (AGENTS rule 12).

## Report

Per job: hash, keyword + CR, block added, forced syntax deviations (decided vs landed
`abilities()` body side by side), worker model. Then: parked blocks with what they need, open
design questions, the next 3 items.

## Run length

loop-core default.
