# verdigris-datalog — experiment branch

Status: Level 3 Ruleset cache (2026-11-29) — card text (`Restrict`/`Allow`/`AsThough`
changes) is compiled once per game into a cached `Ruleset` of source-bound Datalog
fragments instead of being translated on every legality query; the Play/Cast/Attack/
DeclareBlocker base restrictions live in
`crates/rule-engine/__restrictions__/` as CR restrictions as values, read by both the Datalog and the Rust interpreter. `DatalogLegality::legality` answers through
the cached program plus `project_facts`, and the Datalog tests pin literal CR-cited
answers (the Rust-vs-Datalog oracle is deleted). Player-facing permission
(play/cast, attack/block declarations, picks) is answered from Datalog; the public
`Rules::legality` is folded into the internal `Rules::legal` boolean probe, which
remains for effect/resolution probes and 608.2b last-known-information targets.
History (`GameHistory`, `did_cast`, `did_put_into_graveyard`, `was` last-known
zone) feeds `Condition::Happened`: Rule of Law counts casts this turn through the
compiled program, and Tragic Slip's morbid conditional resolves in the Rust evaluator.

## What this branch is for

Try "rules as data" (Datalog) for the verdigris rule engine and decide what to keep.

- Level 2: a Datalog layer answers legality only (can cast / play / attack / block, legal targets,
  restrictions, "as though", why-not), fed with facts from the ECS. Bevy systems still do everything.
- Level 3: card text and rules become Datalog rules loaded as data; the ECS is the fact store; possibly
  incremental evaluation. Probably the direction to aim for (open question).

## Reference

`../verdigris` (branch `refactor/keywords-as-abilities`) was the reference implementation. Most
Datalog tests now pin literal CR-cited answers; `MockGame::assert_legal_actions_agree` remains as a
consistency check (a handful of tests) that `LegalActions` play/cast verdicts match the cached
Datalog program. Card-text conditions the translator cannot express still fall back to the
Rust evaluator (`pair_facts_for`, `untranslated_waiver`), and activation timing, priority and tap state
are still checked in Rust (`__rules__/r602_2_activate_ability.rs`).

Keyword checklist: `.opencode/skills/propose-next-keywords/KEYWORDS.md` (generated, see that skill).

## Branch policy

The user keeps this branch up to date with the reference branch and decides what gets kept.
Work here never touches `../verdigris`.

## Where things live

- Loop / orchestration skill: `.opencode/skills/datalog-loop/SKILL.md` (placeholder)
- Datalog knowledge skill: `.opencode/skills/verdigris-datalog/SKILL.md` (placeholder)
- Work dirs: `.local-run/orchestrator/<date>-datalog-<topic>/` (gitignored)
