# verdigris-datalog

## 2026-12-17

### Agreed with the user
- P13 J1: move base restriction lists from the Datalog interpreter to `rules::Rules` as rule data (L0). Pure move, no behaviour change.

### Changed
- Moved `DatalogLegality::restrictions_for::<E>()` / `hook_restrictions_for::<E>()` bodies to `Rules::base_restrictions::<E>()` / `Rules::base_hook_restrictions::<E>()` (`mtds/rules/base_{,hook_}restrictions.rs`), removed the old `DatalogLegality` shells/modules, and updated callers to the new names.

### Touched outside the home area
- `src/rules/rules.rs`, `src/rules/rule_registry.rs`, `mtds/rules/*`, `mtds/holders/for_event.rs`, `mtds/rule_registry/engine_ids_and_lists.rs`, `src/testing/__fakes__/*` (caller updates to the renamed restriction lookup).

### Heads-up for other branches
- `legality::DatalogLegality::restrictions_for` / `hook_restrictions_for` are now `rules::Rules::base_restrictions` / `base_hook_restrictions`. No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J2: move the ordered activated-abilities list from the Datalog interpreter to `CardDefinition` as a question about the card definition. Pure move, no behaviour change.

### Changed
- Added `CardDefinition::ordered_activated_abilities(&self) -> Vec<terms::ActivatedAbility>` (shell in `crates/vocabulary/src/logic/card_definition.rs`, body in `crates/vocabulary/mtds/card_definition/ordered_activated_abilities.rs`, registered in `crates/vocabulary/mtds/card_definition/mod.rs`) with a `test_usage`.
- Removed `DatalogLegality::ordered_activated_abilities` from `crates/rule-engine/src/legality/datalog_legality.rs` and updated all callers to `definition.ordered_activated_abilities()`.

### Touched outside the home area
- `crates/vocabulary/src/logic/card_definition.rs` and `crates/vocabulary/mtds/card_definition/` (new method + body/mod registration). Outside the datalog home area (rule-engine); required by P13 J2 to place the card-definition question on `CardDefinition`.

### Heads-up for other branches
- `legality::DatalogLegality::ordered_activated_abilities(def)` is now `def.ordered_activated_abilities()` on `CardDefinition` (vocabulary). No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J3: rename `__legality_rules__/` to `__restrictions__/` (pure rename, no behaviour change). Folder keeps dunder; Rust module becomes `crate::restrictions`. Docs updated to describe it as CR restrictions as values, read by both the Datalog and the Rust interpreter.

### Changed
- `git mv crates/rule-engine/__legality_rules__ crates/rule-engine/__restrictions__` (file names kept). Updated `crates/rule-engine/src/lib.rs` mount to `#[path = "../__restrictions__/mod.rs"] mod restrictions;` and renamed all `crate::legality_rules` / `legality_rules::` references to `crate::restrictions` / `restrictions::` (inside the moved folder and in callers: `mtds/rules/base_restrictions.rs`, `mtds/rules/base_hook_restrictions.rs`, `mtds/datalog_legality/registry_base.rs`, `__rules__/r508_1a_declare_attackers.rs`, `__rules__/r509_1a_declare_blockers.rs`, `src/legality/assert_datalog.rs`). Renamed the local `restrictions` list in `mtds/rules/base_restrictions.rs` to `list` to avoid shadowing the `restrictions` module.
- Updated docs/ownership text: `docs/WORKFLOW.md`, `DATALOG.md`, `README.md`, `crates/rule-engine/README.md`, `crates/rule-engine/AGENTS.md`, `crates/rule-engine/__restrictions__/AGENTS.md`, `.opencode/skills/rule-engine-loop/SKILL.md`, `.local-run/orchestrator/2026-12-12-datalog-line/worker-env.md`.

### Touched outside the home area
- `docs/WORKFLOW.md`, `README.md`, `DATALOG.md`, `.opencode/skills/rule-engine-loop/SKILL.md` (shared/docs) to keep names and ownership description consistent with the rename.

### Heads-up for other branches
- Folder renamed: `crates/rule-engine/__legality_rules__/` -> `crates/rule-engine/__restrictions__/`; Rust path is now `crate::restrictions` (module `restrictions`, mounted from `__restrictions__`). No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J4: `legality` becomes `rule_interpreters::datalog`, `DatalogLegality` becomes `Solver` (pure rename/move, no behaviour change).

### Changed
- Moved `crates/rule-engine/src/legality/` to `crates/rule-engine/src/rule_interpreters/datalog/` and added `src/rule_interpreters/mod.rs` (`pub mod datalog;`). Updated `lib.rs` to export `pub mod rule_interpreters;` instead of `pub mod legality;`.
- Renamed type `DatalogLegality` -> `Solver` (`src/rule_interpreters/datalog/solver.rs`) and moved its bodies `mtds/datalog_legality/` -> `mtds/solver/` (mtds mod declarations updated). Updated call sites to `use crate::rule_interpreters;` / `rule_interpreters::datalog::Solver` (LELE016 domain import).
- Moved the restriction DSL prelude from `src/legality/prelude.rs` to `src/rules/prelude.rs` (`pub mod prelude;` in `rules/mod.rs`) and updated restriction/test users to `crate::rules::prelude::*`.
- Updated docs: `docs/WORKFLOW.md`, `crates/rule-engine/AGENTS.md`, `crates/rule-engine/README.md`, `crates/rule-engine/__restrictions__/AGENTS.md`, `DATALOG.md`, and the gitignored worker-env paths.

### Touched outside the home area
- `docs/WORKFLOW.md`, `DATALOG.md`, and rule/test call sites outside `src/rule_interpreters/datalog/` and `mtds/solver/` (import/path rename only).

### Heads-up for other branches
- `crate::legality` / `legality::DatalogLegality` moved/renamed: new paths `crate::rule_interpreters::datalog` (re-exported as `crate::datalog` from `lib.rs`; import `crate::datalog`), `datalog::Solver` (type `Solver`), and the restriction DSL prelude is now `crate::rules::prelude`. No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J5: `datalog::Answers` SystemParam carries the compiled rulesets; `rulesets` leaves `rules::Rules` (no behaviour change). The four declaration helpers (`validate_attackers`, `validate_blockers`, `can_block_something`, `push_assignment_whys`) temporarily take `&datalog::Answers` as an extra parameter until J7 moves them to `declarations`.

### Changed
- Added `datalog::Answers { rules: rules::Rules, rulesets: Query<&datalog::Ruleset> }` in `crates/rule-engine/src/rule_interpreters/datalog/__basic__/structs.rs` (re-exported as `crate::datalog::Answers`) and removed the `rulesets` field from `crates/rule-engine/src/rules/rules.rs`.
- Solver entry points that read `rulesets` or transitively call one now take `&datalog::Answers` (`build_program`, `build_all_program`, `project_source`, `project_facts*`, `legality*`, `legal_actions`, `pick_candidates`, `cost_changes`, `compare_rule_sets`, `push_activate_actions`, projector fns via `FactProjector.run`); L0-only Solver helpers keep `&rules::Rules` and callers pass `&answers.rules`. `compile_rules` takes `datalog::Answers`; `MockGame::read_rules` now yields `&datalog::Answers`.

### Touched outside the home area
- Callers of the Solver set in `__rules__/`, `src/actions/`, `src/testing/__app__/mock_game.rs` and `mtds/rules/` (the four helpers above) plus test closures using `read_rules`, changed to `datalog::Answers` / `answers.rules.*` as needed (import/path/signature only).

### Heads-up for other branches
- Systems that call the Solver now take `datalog::Answers` as their system param (use `answers.rules.<field>` for L0 board queries); the 4 declaration helpers (`Rules::validate_attackers`/`validate_blockers`/`can_block_something`/`push_assignment_whys`) additionally take `solver: &datalog::Answers` until J7 moves them to `declarations`. No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J6: the Rust rule interpreter becomes `rust::Evaluator` (pure move, no behaviour change). `legal`/`legal_with_proposal`/`illegal_reasons` leave `rules::Rules` for the L1 Rust interpreter; `waived`, `eval*`, `base_restrictions`, `holder_changes` stay L0 on `Rules`.

### Changed
- New `src/rule_interpreters/rust/` (`mod.rs` re-exports `Evaluator`; `evaluator.rs` is a unit type mirroring `Solver`): `#[atomic_delegates]` shell for `illegal_reasons(rules, event, proposal)` with the body moved verbatim (only the board parameter renamed `answers` -> `rules`) from `mtds/rules/illegal_reasons.rs` to `mtds/evaluator/illegal_reasons.rs` (plus `mtds/evaluator/mod.rs`, synced via `--sync-methods`), and inline one-liner `legal`/`legal_with_proposal` over it. `src/rule_interpreters/mod.rs` gains `pub mod rust;`; `src/lib.rs` re-exports `pub(crate) use rule_interpreters::{datalog, rust};`.
- Removed the three shells from `src/rules/rules.rs`; updated all callers (~22 sites in `__rules__/`, `src/testing/__app__/mock_game.rs`, `src/rules/__bevy_systems__/{hook_cards,answer_may}.rs`, `src/cards/__traits__/blocked_damage_ext.rs`, `mtds/targeting/is_legal_target.rs`, `mtds/combat_damage_choice/assigned_damage.rs`, `mtds/rules/validate_{attackers,blockers}.rs`) to `rust::Evaluator::*` with `use crate::rust;`, passing `&answers.rules` where the caller holds `datalog::Answers`.
- Moved the three Datalog cross-check tests (whole fns, same names/asserts) from `mtds/solver/{legality,legality_with_facts,translatable_restriction}.rs` to `__restrictions__/interpreter_agreement_tests.rs` (declared `#[cfg(test)]` in `__restrictions__/mod.rs`): `activate_602_5a_is_decided_by_the_cached_datalog_program`, `oracle_matches_for_a_move_that_cannot_enter_the_battlefield`, `assign_combat_damage_restrictions_translate`. Their only edits are the interpreter call names (`datalog::Solver::legality`/`translatable_restriction`, `rust::Evaluator::legal`). Pruned the imports those moves orphaned in the two smaller source files.
- Updated stale `Rules::legal` mentions in `crates/rule-engine/README.md` and the `r701_3_attach` doc comment.

### Touched outside the home area
- `__rules__/` (8 files), `src/testing/__app__/mock_game.rs`, `src/rules/__bevy_systems__/`, `src/cards/__traits__/blocked_damage_ext.rs`, and `mtds/{rules,targeting,combat_damage_choice}/` caller files (call/import updates only).

### Heads-up for other branches
- `rules.legal(x)` is now `rust::Evaluator::legal(&rules, x)`; import `crate::rust`. Same for `legal_with_proposal` and `illegal_reasons` (board is the first argument; pass `&answers.rules` when holding `datalog::Answers`). No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J7: new L2 domain `declarations` holds the four attack/block declaration checks (CR 508.1 / 509.1), which combine verdicts of both interpreters; they leave the L0 type `rules::Rules` (pure move, no behaviour change).

### Changed
- New `src/declarations/` (`declarations.rs`: unit struct `Declarations` with two `#[atomic_delegates]` blocks, pub then pub(crate), mirroring `datalog::Solver`; `mod.rs` re-exports it) and `pub mod declarations;` in `src/lib.rs`. Each of the four fns now takes ONE board argument, `answers: &datalog::Answers` (it carries `answers.rules`): L0 calls inside become `answers.rules.<x>(...)`, Datalog calls take `answers`, and the Rust interpreter is `rust::Evaluator::illegal_reasons(&answers.rules, ...)`.
- Moved the bodies `mtds/rules/{validate_attackers,validate_blockers,can_block_something,push_assignment_whys}.rs` to `mtds/declarations/` (indexes regenerated with `just sync-methods`: `mtds/declarations/mod.rs`, `mtds/mod.rs`, `mtds/rules/mod.rs`), deleted the four shells from `src/rules/rules.rs` (plus its now-unused `Game`/`actions`/`datalog` imports), and rewired the callers in `__rules__/r508_1a_declare_attackers.rs`, `__rules__/r509_1a_declare_blockers.rs` and `src/testing/__app__/mock_game.rs`. Body tests moved with the bodies, calling `declarations::Declarations::<fn>(&answers, ..)`.

### Touched outside the home area
- `__rules__/r508_1a_declare_attackers.rs`, `__rules__/r509_1a_declare_blockers.rs`, `src/testing/__app__/mock_game.rs`, `src/lib.rs`, `src/rules/rules.rs` (caller/shell updates only). Remaining `crate::datalog` use under `src/rules/` + `mtds/rules/`: only `src/rules/prelude.rs:29-33` (`#[cfg(test)]` re-exports of the Datalog test helpers for the restriction tests) — left for J9.

### Heads-up for other branches
- `answers.validate_attackers(..)` is `declarations::Declarations::validate_attackers(&answers, ..)`; same for `validate_blockers`, and `push_assignment_whys` / `can_block_something` (now `pub(crate)` assoc fns on `Declarations`, one `&datalog::Answers` argument). No behaviour change.

## 2026-12-17

### Agreed with the user
- P13 J8 (Q6): new domain `hooks` holds the two generic engine systems `hook_cards` and `answer_may`; they call the Rust interpreter (L1), so they cannot stay inside the L0 `rules` folder (pure move, no behaviour change). The three Datalog test helpers (`assert_datalog`, `relations::*`, `translate_restrictions`) also leave `rules::prelude`, so `src/rules/` imports no `crate::datalog` at all, tests included.

### Changed
- `git mv src/rules/__bevy_systems__/{hook_cards,answer_may}.rs` to the new `src/hooks/__bevy_systems__/` (bodies verbatim, 0-line diff; new `src/hooks/mod.rs` mounts `#[path = "__bevy_systems__/mod.rs"] pub mod bevy_systems;` and its `mod.rs` declares the two systems). `pub mod hooks;` in `src/lib.rs`; the two lines deleted from `src/rules/__bevy_systems__/mod.rs`; registrations in `mtds/rules_plugin/add_turn_systems.rs` now read `hooks::bevy_systems::hook_cards::hook_cards::<events::OpeningHandAction>` / `hooks::bevy_systems::answer_may::answer_may::<rules::Hooked<...>>` (still 8 systems in `RuleSet::Turn`).
- Deleted the three `#[cfg(test)]` re-exports from `src/rules/prelude.rs`. Their users now import directly from `crate::datalog`: the 12 `__restrictions__` test modules that use `assert_datalog!` / the relation fns (`r103_6`, `r120_8`, `r305_1`, `r305_2`, `r305_3`, `r508_1a`, `r509_1a`, `r510_1c`, `r601_2a`, `r602_5a`, `r701_21a`, `keyword_translation_tests`) add `use crate::datalog::assert_datalog::assert_datalog;` + `use crate::datalog::relations::*;` to their test module; `__restrictions__/assert_translation_matches.rs` and `mtds/solver/compare_rule_sets.rs` (test) import `crate::datalog::translate_restrictions::translate_restrictions`; `src/rule_interpreters/datalog/assert_datalog.rs` (test) imports `crate::datalog::relations::*`. `grep -rln "crate::rust\|crate::datalog\|crate::declarations" crates/rule-engine/src/rules crates/rule-engine/mtds/rules` is now empty, so J9's L0 boundary has nothing left to move.

### Touched outside the home area
- `__restrictions__/` (13 files: the 12 test modules above plus `assert_translation_matches.rs`), `mtds/solver/compare_rule_sets.rs` (test import only), and `src/rule_interpreters/datalog/assert_datalog.rs` (test import only). No `lele.toml` change; `just lint` passes with no new relaxations.

### Heads-up for other branches
- `rules::bevy_systems::{hook_cards,answer_may}` is now `hooks::bevy_systems::{hook_cards,answer_may}` (import `crate::hooks`). Test code that used `assert_datalog` / the Datalog relation fns / `translate_restrictions` via `crate::rules::prelude` must import them from `crate::datalog` instead. No behaviour change.

## 2026-12-17 (P13-J9)
### Changed
- crates/rule-engine/lele.toml: three LELE033 boundaries enforce the layering — L0 `rules` (+ its types' mtds) cannot use
  rule_interpreters/datalog/rust/declarations; the Datalog and Rust interpreters cannot use each other or declarations.
### Heads-up for other branches
- `src/rules/` and `mtds/rules/` may no longer import `crate::datalog`, `crate::rust` or `crate::declarations`
  (lint error LELE033). Call those from `__rules__/`, `declarations/`, `hooks/` or other caller domains.
