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
