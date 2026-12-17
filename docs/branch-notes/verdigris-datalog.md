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
