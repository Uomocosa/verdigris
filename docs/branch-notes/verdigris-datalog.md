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
