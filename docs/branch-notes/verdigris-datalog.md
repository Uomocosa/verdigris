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
