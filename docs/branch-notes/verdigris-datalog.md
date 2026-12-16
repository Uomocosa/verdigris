# verdigris-datalog

## 2026-12-14
### Agreed with the user
- P10-L: lint fixes only after lele-lint LELECORE006 update; no config changes.
### Changed
- This commit: delete stray `// no test_usage necessary` from alias-only `test_result.rs`; `just lint` and `just test` pass.
### Touched outside the home area — None.
### Heads-up for other branches — None.

## 2026-12-14 (P10-0)
### Agreed with the user
- Design 1: Datalog = legality + costs; Rust = per-event queries. Drop the Datalog trigger-matching trial; Rust `push_provided` stays live (603.2).
### Changed
- This commit: delete Datalog cast/attack trigger matcher, parity helpers, trigger cache/types, and `measure_trigger_matching.rs` (numbers in report-P9-4.md); PROJECTORS/`project_facts_for` kept for legality. `just test`: 2152 passed, 35 skipped.
### Touched outside the home area
- `__rules__/r601_2i_cast_triggers.rs`, `__rules__/r506_5_…_attack_triggers.rs`: removed only `assert_*_trigger_parity` calls (brief-mandated).
### Heads-up for other branches — `DatalogLegality::match_*_triggers`, `TriggerMatch`/`TriggerBinding`, `MockGame::assert_*_trigger_parity` are gone; trigger matching is Rust-only.

## 2026-12-14 (P10-1-J1)
### Agreed with the user
- Design 1 / P10-1: one shared Condition translation test proves Rust `eval` and Datalog `translate_holds` agree per kind; a disagreement is an ignored row with evidence, not a fix in this job.
### Changed
- This commit: new `__legality_rules__/condition_translation_tests.rs` — `datalog_derived` harness, exhaustive 47-arm `sample()` drift guard, Snapshot A (`snapshot_a()`), 22 Play-event agree rows (49 subject/holder pairs). Subtype sample is Forest (the Llanowar Elves fixture has no Elf subtype); the InZoneOf(You) row is an ignored disagreement. Details: report-P10-1-J1.md.
### Touched outside the home area — None.
### Heads-up for other branches — J2/J3 extend `condition_translation_tests.rs` (`snapshot_a()`, `sample()`); 9 deferred agree kinds and 15 known gaps await their rows there.

## 2026-12-14 (P10-1-J2)
### Agreed with the user
- Design 1 / P10-1 J2: extend the shared Condition translation test with snapshots A′/B/C; a disagreement is an ignored row with evidence, not a fix in this job.
### Changed
- This commit: `condition_translation_tests.rs` gains `snapshot_a_prime`/`snapshot_b`/`snapshot_c` and agree tests for StepIs/main_phase false rows at upkeep, StackEmpty/Happened(Cast, Ever+ThisTurn) with Bolt on the stack, and the Activate kinds (Activation*, ControllerIs, ArgAmount on PERMANENT_SYMBOLS); ControllerIs/ArgAmount on ability-less Grizzly Bears are ignored disagreements (Datalog candidate joins `ACTIVATED_ABILITY`). Details: report-P10-1-J2.md.
### Touched outside the home area — None.
### Heads-up for other branches — J3 reuses `snapshot_b`/`snapshot_c` alongside `snapshot_a()`; the two bears Activate disagreements and the deferred ZoneIs/gap kinds await their rows there.

## 2026-12-14 (P10-1-J3)
### Agreed with the user
- P10-1 J3: every `sample()` gap asserts `Err(Untranslatable)` from `translate_holds` plus a Rust pin; disagreements stay ignored rows, no production fix in this job.
### Changed
- This commit: `condition_translation_tests.rs` gains `known_gaps` (15 gaps), ZoneIs/Blocking agree pins, the EachAssigned proposal pin, and flashback `PaidAlternativeCost` / renowned `HasDesignation` Rust pins; `snapshot_combat()` reuses the Typhoid Rats recipe. Details: report-P10-1-J3.md.
### Touched outside the home area — None.
### Heads-up for other branches — `Count` is a gap only before `bind`: `datalog_derived` binds `Count`/`ArgAmount` against the event (True/!True), so `known_gaps` asserts on unbound `translate_holds`.

## 2026-12-14 (P10-2a)
### Agreed with the user
- P10-2a: measure only — which projectors each legality caller needs; no caller switched.
### Changed
- This commit: `__legality_rules__/measure_legality_projection.rs` ignored perf test (n=200, release): pick check=None and cost_changes need ~no projection (busy board 25.6ms → ~20µs); legal_actions/legality/pick-with-check need pair_facts and save ~0. Details: report-P10-2a.md. `just test`: 2163 passed, 39 skipped.
### Touched outside the home area — None.
### Heads-up for other branches — `project_facts_for` still has no production caller; a switch must project (body∪heads)∩produced, not `base_relations` alone (frogmyr `evaluate` seeds head variables from input facts).

## 2026-12-14 (P10-2b)
### Agreed with the user
- P10-2b: `cost_changes` and `pick_candidates` project only (body∪heads)∩produced; other callers unchanged.
### Changed
- This commit: frogmyr `Program::input_relations()` + `DatalogLegality::project_facts_for_program`; busy-board release measure cost_changes 25539→21.1µs, pick check=None 26163→23.3µs. Details: report-P10-2b.md. `just test`: 2165 passed, 39 skipped.
### Touched outside the home area — None (frogmyr is datalog-owned; the two mtds `mod.rs` registrations are the new delegates' index lines).
### Heads-up for other branches — new `Program::input_relations()` / `project_facts_for_program`; `project_facts_for` and its `verdigris::datalog::projection` trace unchanged.

## 2026-12-16 (F-verdigris-datalog)
### Agreed with the user
- lele-lint review plan 2026-12-15: migrate verdigris-datalog to the merged lele-lint rules (this clone only; the user merges into main and the other clones afterwards).
### Changed
- Commit 1 `cd938333`: verdigris-lint's 9 VRDG rules use `#[lele_rule(...)]` (namespace "verdigris"); `--rule-list` and `--explain VRDG0xx` byte-identical before/after; `just test`: 2165 passed, 39 skipped.
- Commit 2 (this commit): the 12 `lele.toml` files migrated to the merged rules (`mtds`, `clippy_config`, `constructors`, `errors`, `no_stutter`, `imports`, `no_tests_in_plain_data`; `method_file_co_location` removed); every `lint:` recipe line exits 0 with no `renamed:`/`removed:` notes.
### Touched outside the home area — None.
### Heads-up for other branches — other verdigris clones keep working via lele-lint's old-rule-name aliases until /merge brings these lele.toml files over; verdigris-lint's rules now need lele-rust-linter at or after the `#[lele_rule]` commit.
