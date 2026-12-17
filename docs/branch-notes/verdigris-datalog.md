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

## 2026-12-17

### Agreed with the user
- Agreed with the user: P14-B1 option C — the 10 cross-interpreter test files leave `__restrictions__/` for a new crate-root `__cross_checks__/` (sibling of `__restrictions__/` and `__rules__/`), mounted plain (`#[path = "../__cross_checks__/mod.rs"] mod cross_checks;`, no `#[cfg(test)]` on the mount — that tripped LELETEST004 in plain-data `src/lib.rs`); every item inside stays `#[cfg(test)]`-gated as before. Pure move, no behaviour change, no `lele.toml` change.

### Changed
- `git mv` from `crates/rule-engine/__restrictions__/` to `crates/rule-engine/__cross_checks__/`: `arg_id_tests.rs`, `assert_translation_matches.rs`, `condition_translation_tests.rs`, `event_args_tests.rs`, `event_restriction_ids_tests.rs`, `interpreter_agreement_tests.rs`, `keyword_abilities_tests.rs`, `keyword_translation_compile_tests.rs`, `keyword_translation_tests.rs`, `measure_legality_projection.rs` (contents unchanged; `git diff --stat` shows 0-line renames). New `__cross_checks__/mod.rs` carries their 10 mount lines; `__restrictions__/mod.rs` now mounts only the 18 r*.rs rule files, so `__restrictions__/` holds only `mod.rs`, `AGENTS.md`/`CLAUDE.md` and r*.rs.
- Mount in `crates/rule-engine/src/lib.rs`: `#[path = "../__cross_checks__/mod.rs"] mod cross_checks;` (after `pub mod counters;`). `#[cfg(test)]`-audit of the moved files: all 25 top-level `pub` items (and all 82 top-level items) in the 10 content files sit under `#[cfg(test)]` (whole-file `#[cfg(test)] mod tests`, or per-item gates in `assert_translation_matches.rs`/`condition_translation_tests.rs`); the only unconditional lines are the 9 `pub mod` declarations in `__cross_checks__/mod.rs` itself. Production build confirms it: `cargo build -p verdigris-rule-engine` warns about nothing in `__cross_checks__/` (its modules compile empty without `cfg(test)`).
- Call sites repointed `restrictions::assert_translation_matches::…` → `cross_checks::assert_translation_matches::…` (28 calls + 7 imports, inside `#[cfg(test)] mod tests`): `r103_6_opening_hand_action.rs`, `r305_1_play.rs`, `r508_1a_declare_attackers.rs`, `r509_1a_declare_blockers.rs`, `r510_1c_assign_combat_damage.rs`, `r601_2a_cast.rs`, `r701_21a_sacrifice.rs` (all in `__restrictions__/`). No `include_str!` change: `__cross_checks__/` is the same depth as `__restrictions__/`, so `event_restriction_ids_tests.rs` keeps `../../../docs/MagicCompRules-20250919.txt`. No behaviour change; `#[test]` count in `crates/rule-engine` unchanged (1229). Gate: `just fmt`, `just lint`, `just test` (2176 passed, 36 skipped) all green.

### Touched outside the home area
- `crates/rule-engine/src/lib.rs` (one mount, outside the datalog home area) and the new `crates/rule-engine/__cross_checks__/` folder (the destination itself).

### Heads-up for other branches
- Cross-interpreter tests are now `crate::cross_checks::<file>::…` (e.g. `cross_checks::assert_translation_matches::assert_new_translation_matches_old`); `__restrictions__/` contains only CR rule files. The mount is unconditional but every item inside is `#[cfg(test)]`-gated, so production builds see empty modules.

## 2026-12-17

### Agreed with the user
- Agreed with the user: P14-V — the two positions of the Datalog `candidate(E, X, Y)` row are renamed to neutral `X`/`Y` because they are not always a card and a player (BecomeTarget: first position may be a player, second is the spell; MoveToZone: second is a zone). Pure rename, no behaviour change.

### Changed
- `crates/vocabulary/src/datalog/constants.rs:11-12`: `CARD_VAR = "C"` -> `X_VAR = "X"`, `PLAYER_VAR = "P"` -> `Y_VAR = "Y"`; mirrors at `crates/rule-engine/src/rule_interpreters/datalog/solver.rs:633-634` renamed the same way, and every use of the consts (183 `CARD_VAR` + 105 `PLAYER_VAR` occurrences across `crates/rule-engine` and `crates/vocabulary`).
- Every `Term::Var("C")`/`Term::Var("P")` literal (94 + 51) and the `C`/`P` variables inside 28 `rules![...]` blocks (head and body, consistently) became `X`/`Y`; in `__restrictions__/r601_2c_become_target.rs:40` and `__restrictions__/r701_9a_discard.rs:18` the candidate row's second position `S` became `Y` too (`candidate(..., X, Y)`). Docs showing the vars followed: the prolog example in `crates/rule-engine/README.md:62-64` and the `owner(C, P)`/`controller(C, P)` shorthands in the `# Notes` of `r305_1_play.rs`, `r601_2a_cast.rs` and `r602_2_activate_ability.rs`.
- `crates/vocabulary` no longer calls `Scope::subject()`/`Scope::player()` (26 + 12 calls in `mtds/condition/*`, `mtds/statement/to_datalog.rs`, `src/logic/keyword_rule_change.rs`): those frogmyr defaults still emit `"C"`/`"P"` (`crates/frogmyr/src/scope.rs:55,57`) and frogmyr is outside this job's leash, so the calls became `Term::Var("X")`/`Term::Var("Y")` directly (plus the two `Term` imports that needed: production in `mtds/condition/to_datalog.rs`, test in `mtds/condition/count_to_datalog.rs`).
- Supporting literal switches for the same variables: the pick subject name `"C"` -> `"X"` in `mtds/solver/translate_pick_filter.rs:72,107`, and the count-branch renamer inputs in `mtds/solver/cost_change_count_branches.rs:60,64` (`"X" => "K"`, `"Y" => "KP"`; the fresh output names `K`/`KP` are unchanged). No collision found before renaming: `crates/rule-engine` and `crates/vocabulary` had no `Var("X")`/`Var("Y")`, no `X`/`Y` variables in `rules![...]`, and no `"X"`/`"Y"` strings at all.
- `#[test]` count in `crates/rule-engine` + `crates/vocabulary` unchanged (1465). `crates/frogmyr` untouched.

### Touched outside the home area
- `crates/vocabulary` (shared bottom layer, no branch owns it): the `X_VAR`/`Y_VAR` const rename/value change in `src/datalog/constants.rs` (a public name every crate reads) and the `Scope::subject()`/`Scope::player()` -> `Term::Var("X"/"Y")` replacements in `mtds/condition/{to_datalog,not_to_datalog,to_datalog_as,to_datalog_holds,count_to_datalog,supported,supported_points_to_controller_of,supported_active_player_of_controller}.rs`, `mtds/statement/to_datalog.rs` and `src/logic/keyword_rule_change.rs` (test expectations there followed the production rename).
- Outside the datalog home area in `crates/rule-engine`: `__cross_checks__/` (expected `rules![...]` blocks and const uses), `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs` (one `matching` wildcard), `src/rule_interpreters/datalog/bind_event_arguments.rs` (test-only helper), `src/testing/__fixtures__/candidates/` (const uses in expected candidate atoms), and `crates/rule-engine/README.md` (prolog example).

### Heads-up for other branches
- `vocabulary::datalog::constants::CARD_VAR`/`PLAYER_VAR` are now `X_VAR`/`Y_VAR` with values `"X"`/`"Y"` (and `datalog::Solver::X_VAR`/`Y_VAR` in the rule engine); any branch building or expecting Datalog rules with `Term::Var("C")`/`Term::Var("P")` or `candidate(..., C, P)` must switch to `X`/`Y`. Archived branch notes under `docs/branch-notes/archive/` keep the old names as history and were not edited.
- `frogmyr::Scope::subject()`/`player()` still return `Term::Var("C")`/`Term::Var("P")` (frogmyr untouched): verdigris vocabulary no longer uses them, so do not mix `scope.subject()`/`scope.player()` into a rule whose other atoms use `X`/`Y` — spell the vars as `Term::Var("X")`/`Term::Var("Y")` (or the consts) instead.
- Deliberately not renamed: `S` everywhere except the two candidate rules above (step variables in `translate_condition.rs`, sequence variables in `happened_*`/`history_facts.rs`, and the `pick_candidate` source variable in `build_pick_program.rs:28`/`pick_candidates.rs:31`/`pick_candidate_facts.rs:168`), plus `Ab`/`ABILITY_VAR`, `Z`, `I`, `A`, `CH`, `H`, `W`, `T`, `N` and the fresh count names `K`/`KT`/`KW`/`KN`/`KP`.

## 2026-12-17

### Agreed with the user
- Agreed with the user (orchestrator review of P14-V): fix the `X`/`Y` row variables at the source in frogmyr `Scope` instead of scattering `Term::Var("X")`/`Term::Var("Y")` literals through vocabulary; restore the `scope.subject()`/`scope.player()` calls; use the `X_VAR`/`Y_VAR` constants everywhere else a literal was introduced.

### Changed
- `crates/frogmyr/src/scope.rs:55,57`: `Scope::subject()` now returns `Term::Var("X")` and `Scope::player()` returns `Term::Var("Y")` (was `"C"`/`"P"`); its `test_usage` assertions at `scope.rs:86,88` updated to match. No other frogmyr file changed (the generic `"C"` example variables in frogmyr's own tests, e.g. `scope.rs:94-96`, are unrelated example names and stay).
- Restored all 38 `scope.subject()`/`scope.player()` call sites in `crates/vocabulary` (`mtds/condition/*`, `mtds/statement/to_datalog.rs`, `src/logic/keyword_rule_change.rs`) exactly as before P14-V, and removed the two `Term` imports P14-V had added for the literal spellings (`mtds/condition/to_datalog.rs` production, `mtds/condition/count_to_datalog.rs` test).
- Every other `Term::Var("X")`/`Term::Var("Y")` literal introduced by P14-V in `crates/vocabulary` and `crates/rule-engine` now uses the constant: `datalog::constants::X_VAR`/`Y_VAR` in vocabulary (57 sites), `datalog::Solver::X_VAR`/`Y_VAR` in the rule engine (88 sites, incl. the pick subject atoms in `translate_pick_filter.rs`/`translate_pick_characteristic.rs`/`translate_pick_controlled_by.rs`). Seven test modules gained `use crate::datalog;` for the constant (`not_to_datalog`, `to_datalog_as`, `to_datalog_holds`, `keyword_rule_change/to_datalog`, `statement/to_datalog` in vocabulary; `pick_candidate_facts`, `bind_event_arguments` in the rule engine). No `Term::Var("X")`/`Term::Var("Y")` literals remain in `crates/rule-engine` or `crates/vocabulary` — the only `"X"`/`"Y"` strings left there are the `X_VAR`/`Y_VAR` definitions themselves, the two subject-name arguments in `translate_pick_filter.rs` (string parameters, not `Term::Var` literals; spelling them with the constant pushed that function over clippy's 100-line limit), and the count-branch match arms in `cost_change_count_branches.rs`. In `translate_pick_filter.rs`'s test the expected subject term is now one `const SUBJECT` in the test module, which also keeps `test_usage` under the line limit. Pure rename/restore, no behaviour change; `#[test]` count unchanged.

### Touched outside the home area
- `crates/frogmyr/src/scope.rs` only (the two `Scope` row-variable defaults and their two assertions) — frogmyr is in this job's leash for this fix.
- The heads-up bullet in the P14-V entry above ("frogmyr untouched / vocabulary no longer uses them") is superseded by this entry: `Scope::subject()`/`player()` now return `X`/`Y` and vocabulary uses them again.

### Heads-up for other branches
- `frogmyr::Scope::subject()` returns `Term::Var("X")` and `frogmyr::Scope::player()` returns `Term::Var("Y")`: any branch expecting `"C"`/`"P"` from those two fns must update. Other frogmyr tests still use `"C"`/`"P"` purely as example variable names (e.g. in `compiled_rule`/`program` tests) — those are not the Scope defaults and were not changed.
