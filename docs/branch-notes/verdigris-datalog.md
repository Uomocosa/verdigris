# verdigris-datalog

## 2026-12-17

### Agreed with the user
- Agreed with the user: P14 A1 renames — leftover "legality" names are candidates fixtures and `rule_change_holders`; pure renames, no behaviour change. Functions named `legality*` returning `rules::Legality` keep their names; `LegalityFailure` is not renamed in this job.

### Changed
- Renamed `crates/rule-engine/src/testing/__fixtures__/legality/` to `.../__fixtures__/candidates/` (git mv, contents unchanged) and its mount in `crates/rule-engine/src/testing/__fixtures__/mod.rs` (`mod candidates;` / `pub use self::candidates::{attack_candidate, block_candidate, play_candidate}`; fixture fn names unchanged).
- Renamed `legality_change_holders` -> `rule_change_holders`: git mv `crates/rule-engine/mtds/solver/legality_change_holders.rs` -> `rule_change_holders.rs`, shell in `crates/rule-engine/src/rule_interpreters/datalog/solver.rs:373`, `mtds/solver/mod.rs` mount/re-export (moved to alphabetical position), callers in `mtds/solver/pair_facts.rs`, `project_pair_facts.rs`, `project_declare_blocker_pair_facts.rs`, and the moved file's test.
- Fixed the stale doc in `crates/rule-engine/__rules__/r601_2f_total_cost.rs:59-61`: an origin-zone pattern (`cast().from(..)`, 601.2a) is now answered through the `cast_from` fact instead of being `Untranslatable`. Verified: `entity_facts.rs:71-72` emits `CAST_FROM`, `compile_cost_change_entry.rs:77-79,141-150` compiles the origin to a `cast_from` literal, and `solver.rs:654,850-876,898-907` defines `CAST_FROM` / `cast_origin_literals` / `cast_from_zone_name`.

### Touched outside the home area
- `crates/rule-engine/__rules__/r601_2f_total_cost.rs` (doc sentences only) and `crates/rule-engine/src/testing/__fixtures__/` (folder + mount rename only), both outside the datalog home area (`src/rule_interpreters/datalog/`, `mtds/solver/`, `__restrictions__/`).

### Heads-up for other branches
- Fixture folder is now `__fixtures__/candidates/`; `legality_change_holders` is now `rule_change_holders` (`datalog::Solver::rule_change_holders`). `LegalityFailure` rename is a later job. No behaviour change; `#[test]` count in `crates/rule-engine` unchanged (1229).

## 2026-12-17

### Agreed with the user
- Agreed with the user: P14-A2 — `datalog::LegalityFailure` records Datalog translation failures, not legality, so rename it to `datalog::TranslationFailures` and rename its bindings from `failure` to `failures`; pure rename, no behaviour change.

### Changed
- Renamed the resource at `crates/rule-engine/src/rule_interpreters/datalog/__basic__/resources.rs:7` (`pub struct TranslationFailures(pub Vec<datalog::TranslationError>);`), its re-export at `crates/rule-engine/src/rule_interpreters/datalog/mod.rs:20`, and its registration/assertion at `crates/rule-engine/mtds/rules_plugin/register_messages_and_resources.rs:74,107`.
- Renamed every `failure` binding/param of `datalog::TranslationFailures` to `failures` (ResMut systems, `&mut` shells in `datalog/solver.rs:144,151` and `src/declarations/declarations.rs:39,49`, `mtds/` bodies and their tests, and the `?failure` tracing shorthand in `__rules__/r601_2a_cast.rs:69,78`).
- Doc/README mentions follow: `crates/rule-engine/__rules__/r601_2f_total_cost.rs:50` and `crates/rule-engine/README.md:138`. No behaviour change; `#[test]` count in `crates/rule-engine` unchanged (1229).

### Touched outside the home area
- `__rules__/` is outside the datalog home area: `r602_2_activate_ability.rs`, `r601_2a_cast.rs`, `r305_1_r305_2_r305_3_play_land.rs`, `r507_1_choose_defending_player.rs`, `r603_3d_trigger_targets.rs`, `r601_2f_total_cost.rs`, `r605_3a_mana_abilities.rs`, `r601_2c_targets.rs` (binding/type rename only).
- Also outside the narrow home area (`src/rule_interpreters/datalog/`, `mtds/solver/`, `__restrictions__/`): `src/actions/__bevy_systems__/refresh_legal_actions.rs`, `src/declarations/declarations.rs`, `mtds/declarations/{push_assignment_whys,can_block_something,validate_attackers,validate_blockers}.rs`, `mtds/rules_plugin/register_messages_and_resources.rs`, `crates/rule-engine/README.md` (rename only).

### Heads-up for other branches
- `datalog::LegalityFailure` is now `datalog::TranslationFailures` (bindings: `failures`); any branch referencing the old name must update. Archived branch notes under `docs/branch-notes/archive/` keep the old name as history and were not edited.
