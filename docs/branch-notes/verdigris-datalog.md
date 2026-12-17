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

## 2026-12-17

### Agreed with the user
- Agreed with the user (P14-X2, Decisions 4-6 as refined by X0): every event states its Datalog `candidate(E, X, Y[, Ab])` row in a `DatalogEvent` impl (`X`/`Y` explicit, kinds = today's body relations; `ABILITY` defaults to `None`, only Activate sets it; `extra_rules()` defaults empty), and `candidate_for` generates the candidate rules from those columns (object-or-player expands to two rules). BecomeTarget's hand file is deleted because the generator now emits its two rules; Discard's hand rule stays until X3. No behaviour change.

### Changed
- New trait + all 47 impls in `crates/rule-engine/src/rule_interpreters/datalog/__traits__/datalog_event.rs` (46 events + generic `Hooked<E: HookEvent>`), mounted as `datalog::traits` and never re-exported; `Column` (`datalog/column.rs`, `arg` + `kind`, const constructors `object`/`player`/`object_or_player`/`zone`/`ability_of`) and `ColumnKind` (`datalog/__basic__/enums.rs`, re-exported as `datalog::ColumnKind`/`datalog::Column`). BecomeTarget's CR 601.2c/115.1 quote is preserved as the assert message on its `X` kind in the trait file's `test_usage` (a `///` doc on the impl would trip LELECORE015 in `src/`, which permits docs only in `constants.rs` and `docs` folders — no config change made).
- `Solver::candidate_for::<E>()` now returns `Vec<Rule>` generated from `E::X`/`E::Y`/`E::ABILITY` kinds (plus `E::extra_rules()`, empty for every event today): `mtds/solver/candidate_for.rs`. Its extended `test_usage` snapshots all 47 events' generated rules against today's heads/bodies, BecomeTarget as {generic object/object, former hand player/object}, and asserts no `extra_rules()` output has a `violates`/`waived` head (Play's is asserted empty in the trait file's `test_usage`). `event_refs` (shell + `mtds/solver/event_refs.rs`) is deleted; callers use `(E::X.arg, E::Y.arg)`. Bounds become `E: DatalogEvent` for `candidate_for`/`build_program`/`compile_card`/`compare_rule_sets`/`extend_activation_program`/`activation_only_if_rules`/`pair_facts_for`/`pick_check_rules`/`registry_base`/`registry_rules`/`base_rules` and the `legality*` chain (shells and bodies); the keep-`E: Event` list (waivers, card restriction/waiver compilation, `translatable_restriction`, `event_reasons`, `holder_changes`, `Candidate::from_event`) is unchanged, as are the 7 `is_activation` branches and the 6-event whitelist.
- Deleted `crates/rule-engine/__restrictions__/r601_2c_become_target.rs`, its mount in `__restrictions__/mod.rs`, and the BecomeTarget arm in `registry_base.rs` (its `test_usage` now asserts `registry_base::<BecomeTarget>()` is empty — the two rules come from `candidate_for` via `base_rules`; program-level rules are the same set). Discard's arm and `r701_9a_discard.rs` are unchanged. `bind_event_arguments` keeps its 10-arm ID chain, with the inner `event_refs` calls swapped for `(E::X.arg, E::Y.arg)`.
- Test-only callers updated mechanically (`.head` -> first generated rule's head; generic helpers in `__cross_checks__/` gain the `DatalogEvent` bound). No testing-fake impls were needed (compiler cascade did not reach them). `just test`: 2176 passed both before (32.360s) and after (32.839s); test count unchanged (−2 deleted test_usages in `event_refs.rs`/`r601_2c_become_target.rs`, +2 in `column.rs`/`datalog_event.rs`).

### Touched outside the home area
- `crates/rule-engine/__cross_checks__/` (test-only callers: `assert_translation_matches.rs`, `condition_translation_tests.rs`, `interpreter_agreement_tests.rs`, `keyword_translation_tests.rs`) and `crates/rule-engine/__restrictions__/r{107_5_r107_6,117_1b,602_2,602_5b,602_5d}_*.rs` (Activate `.head` in their tests), `crates/rule-engine/README.md` (BecomeTarget bullet following the deleted hand file). `DATALOG.md` names neither `event_refs` nor `candidate_for`, so it needed no change.

### Heads-up for other branches
- `datalog::Solver::candidate_for` returns `Vec<frogmyr::Rule>` and `Solver::event_refs` no longer exists: use `(E::X.arg, E::Y.arg)` for the row args and the first generated rule's head where one head was needed. `Solver::build_program`/`legality*`/`compare_rule_sets` and `Ruleset::base_rules` now require `E: DatalogEvent` (every vocabulary event + `Hooked<E>` has an impl in `datalog/__traits__/datalog_event.rs`). `registry_base::<BecomeTarget>()` is now empty; BecomeTarget's candidate rules are in `base_rules` via the generator.

## 2026-12-17

### Agreed with the user
- Agreed with the user (P14-X3): Discard's Datalog row player is the cards' owner (CR 701.9a "To discard a card, move it from its owner's hand to that player's graveyard"), which may differ from the player who chooses (CR 701.9b). The last hand-written `candidate` rule is deleted; `candidate_for` generates Discard's `object(X), player(Y)` rule from `Discard::Y = Column::player(CARDS.owner())`.

### Changed
- `events::Discard` impl in `datalog_event.rs`: `Y` is now `Column::player(Self::CARDS.owner())` (was `object(CAUSE)`); the 701.9a quote is the assert message in that file's `test_usage`. Deleted `__restrictions__/r701_9a_discard.rs`, its mount in `__restrictions__/mod.rs`, and the Discard arm in `mtds/solver/registry_base.rs` (now empty for Discard; its `test_usage` asserts `base_rules::<Discard>()` has exactly one `candidate` rule with body `object(X), player(Y)` — red before the fix with two rules).
- Pick code uses the trait: `build_pick_program.rs` (Discard and BecomeTarget branches), `pick_candidate_facts.rs` (BecomeTarget refs, and for a Discard check the `pick_candidate` source value is now the candidate card's owner resolved through `Discard::Y.arg`, falling back to the context source), `pick_check_rules.rs` and `translate_controller_subject.rs` tests use `(E::X.arg, E::Y.arg)`. No `candidate` rule is hand-written anywhere now.
- `candidate_for.rs` test: Discard's generated shape is `object_player` (was `object_object`) — a one-line mechanical update outside the brief's file list, required by the `Y` kind change.

### Touched outside the home area
- `crates/rule-engine/__rules__/r701_9b_choose_discards.rs` (test only: extended `mind_rot_discards_nothing_when_the_target_cant_discard` with a chooser≠owner pick whose `spell_or_ability` is the opponent while the cards are the affected player's; green before the fix — the unconditional cant veto derives `violates(card, any player)`, so the lookup hit with the chooser as source too — and green after).

### Heads-up for other branches
- `registry_base::<Discard>()` is empty and `__restrictions__/r701_9a_discard.rs` no longer exists (the `__rules__/r701_9a_discard.rs` system is unchanged). Discard's candidate rule comes from `candidate_for` via `base_rules::<Discard>()`. In a Discard pick the source value written by `pick_candidate_facts` is the candidate's owner, not the pick context's `spell_or_ability`.

## 2026-12-17

### Agreed with the user
- Agreed with the user (2026-12-17): lint `__restrictions__/` like `__rules__/` with a new `[verdigris.lint] restrictions_dir` config field; the verdigris-lint logic change has the user's go.

### Changed
- `crates/verdigris-lint/src/rules/verdigris_config.rs`: `VerdigrisConfig` gains `restrictions_dir: Option<PathBuf>` (absent = `None` = nothing injected, existing configs unchanged); parsed and validated in `crates/verdigris-lint/mtds/verdigris_config/try_from_path.rs`.
- Injection renamed `include_rules_root` -> `include_rule_roots` (shell `crates/verdigris-lint/src/verdigris_linter.rs`, body `crates/verdigris-lint/mtds/verdigris_linter/include_rule_roots.rs`, caller `crates/verdigris-lint/src/main.rs`): the same walk/parse/extend now runs for `rules_dir` and for `restrictions_dir` when configured. Root `lele.toml` `[verdigris.lint]` gains `restrictions_dir = "crates/rule-engine/__restrictions__"`.
- `VRDG006` (`crates/verdigris-lint/mtds/rule_placement/rule_check.rs`) treats the configured `restrictions_dir` as a legitimate home for rule-named files (a logic fix, not a lele.toml exemption): restriction files are not Bevy systems, so VRDG001/002/003/004/005/007 do not scan them.
- New findings in `__restrictions__/` on first `just lint`: `LELECORE015` (doc quotes) and `LELECORE016` (free pub fn) ×16 files each — mirrored the `__rules__` exemptions in `crates/rule-engine/lele.toml` with restriction-specific reasons (no `replaced_by`: VRDG007/VRDG005 do not cover `__restrictions__/`); `LELE016` production glob `crate::rules::prelude::*` — added `[[glob_import]] module = "rules::prelude"` for `__restrictions__`, mirroring the card-fixtures entry in the same file. Exemptions whose rule did not fire (`flat_dir`, `helpers_are_methods`, `test_usage`, `bevy_folder`) were not copied.
- Pure-move fixes in `__restrictions__/`: `r103_6_opening_hand_action.rs` test now imports `crate::players` instead of writing `crate::players::PlayerId` in the body; in `r107_5_r107_6_permanent_symbols.rs`, `r602_2_activate_ability.rs`, `r602_5b_activate_ability.rs`, `r602_5d_activate_ability.rs` the shared test helpers (`translated_rules`, `violates`, `facts`, `CARD`/`PLAYER` consts) moved from `mod tests` to file-level `#[cfg(test)]` items (the folder's documented `expected()` pattern), with `Solver::` qualified as `datalog::Solver::` (LELE016 domain import). r602_2's MockGame-only imports stay in its test module. No behaviour change; `#[test]` count unchanged.

### Touched outside the home area
- `crates/verdigris-lint/` (the linter itself), root `lele.toml` (one line), and `crates/rule-engine/lele.toml` (two mirrored exemptions + one glob_import) are outside the datalog home area; all are the brief's leash for this job.

### Heads-up for other branches
- `[verdigris.lint] restrictions_dir` is optional: configs without it lint exactly as before. `__restrictions__/` files are now scanned by the LELE rules (comments and free fns exempted as in `__rules__/`); a wrong CR quote there is still not checked by VRDG003 (it scopes `__rules__/`/`__keywords__/` only) — that is a later job if wanted.

## 2026-12-17

### Agreed with the user
- Agreed with the user (2026-12-17): VRDG001 (rule file names) also covers `__restrictions__/` via the `restrictions_dir` config field added by the previous job; the verdigris-lint logic change has the user's go.

### Changed
- `crates/verdigris-lint/mtds/rule_file_name/rule_check.rs`: VRDG001 now also checks every `.rs` file directly inside the configured `restrictions_dir` (except `mod.rs`, non-`.rs` ignored, absent config = no check), reusing the `Option<PathBuf>` field, parsing and root `lele.toml` line from the previous job. New test `badly_named_restriction_files_are_violations` (bad name reported, valid `r117_4_priority.rs` clean), red before the change (`left: 0, right: 1`), green after.
- `crates/verdigris-lint/src/rules/rule_file_name.rs`: VRDG001 `summary`/`why` now name `__restrictions__/` alongside `__rules__/` and `__keywords__/`. Bad/good rule examples added under `crates/verdigris-lint/rule_examples/rule_file_name/{bad,good}/__restrictions__/`.
- The `just lint` `--check` gate required regenerating the `# VRDG001 …` comment line in root `lele.toml` and the 11 crate `lele.toml` files (comment only, no config change; no new `lele.toml relaxes rules` banner lines).
- `.opencode/skills/verdigris-linter-rules/SKILL.md`: VRDG001 entry now names the configured `__restrictions__/`.

### Touched outside the home area
- `crates/verdigris-lint/`, the generated `# VRDG001` comment lines in root and crate `lele.toml` files, and the linter-rules skill text are outside the datalog home area; all are this job's leash.

### Heads-up for other branches
- VRDG001 now scans `__restrictions__/` file names (the P14-E entry above said VRDG001 did not scan them; VRDG002/003/004/005/007 still do not). Every current `__restrictions__/` file already matches `r<id>(_r<id>)*_<slug>.rs`, so `just lint` stays clean. Configs without `restrictions_dir` are unchanged.

## 2026-12-17

### Agreed with the user
- Agreed with the user (2026-12-17, job P14-C): add `crates/rule-engine/__restrictions__` to `[verdigris.lint] quoted_dirs` in root `lele.toml` so VRDG003 checks its CR quotes; a file implementing two rules quotes both in file-name order, and VRDG003 accepts several quoted rules when the file name lists them.

### Changed
- Root `lele.toml`: `quoted_dirs` gains `crates/rule-engine/__restrictions__` (the one user-requested config line; trailer on the commit).
- VRDG003 multi-rule quoted docs: `crates/verdigris-lint/mtds/rule_doc_text/quoted_file_violations.rs` now derives the allowed ids from a parsed rule file stem (`RuleFileStem`) when the doc implements at least one rule, and checks it with `doc_problems(texts, &file_ids, &doc)`; other quoted files keep `quoted_doc_problems` (first paragraph's id). New tests `file_name_ids_allow_several_quoted_rules` (red before: 1 violation, green after) and `quoted_rule_not_in_file_name_is_a_violation` (a second quoted rule not in the stem still fails).
- Quote fixes in `__restrictions__/` copied verbatim from `docs/MagicCompRules-20250919.txt`: `r510_1c_assign_combat_damage.rs` (CR line 2386, no `.` after `510.1c`), `r701_21a_sacrifice.rs` (CR line 3432, curly ’ throughout), `r509_1a_declare_blockers.rs` (CR line 4018, full 702.17b see-rule list), `r602_5b_activate_ability.rs` (CR line 1945, `.` after `400.7`). `# Notes` sections untouched. Enforcement proved before the fixes: a deliberately wrong quote in `r305_3_own_turn.rs` was reported by VRDG003 (probe reverted), and the same run reported F1–F4 plus the 107.6 multi-rule finding.

### Touched outside the home area
- `crates/verdigris-lint/` (VRDG003 quoted-docs logic, in this job's leash) and root `lele.toml` (the one user-requested line) are outside the datalog home area.

### Heads-up for other branches
- VRDG003 now checks every `__restrictions__/` doc that starts with a CR rule number, exactly as it checks vocabulary quoted dirs. A rule-named quoted file may quote several implemented rules in sequence only when its file name lists each of them; vocabulary files keep the first-paragraph rule. Configs whose `quoted_dirs` do not include a rule-named dir are unchanged.

## 2026-12-17

### Agreed with the user
- Agreed with the user (2026-12-17, job P14-B2): `__restrictions__/` gets its own LELE033 boundary in `crates/rule-engine/lele.toml` — no interpreter/declaration/hook use in production, `crate::datalog` allowed only in tests (`allow_in_tests`), so the colocated review tests can still compare against the Datalog translation.

### Changed
- `crates/rule-engine/lele.toml` (after the "L0 rules" boundary, lines 24-30): new `[[boundary]] "restrictions are rule values"` over `folders = ["__restrictions__"]` with `cannot_use = ["crate::rule_interpreters", "crate::datalog", "crate::rust", "crate::declarations", "crate::hooks"]` and `allow_in_tests = ["crate::datalog"]`. This is the one user-requested lele.toml change (trailer on the commit); no other config line changed and no new "lele.toml relaxes rules" banner line.
- No code change needed: `just lint 2>&1` on the clean tree reported no LELE033 in `__restrictions__/` — every production use of a forbidden path was already gone, and the Datalog uses live in `#[cfg(test)]` modules (e.g. `r103_6_opening_hand_action.rs:19-20,25`).
- Negative check (not committed): temporarily adding `use crate::datalog;` at `crates/rule-engine/__restrictions__/r103_6_opening_hand_action.rs:1` made `just lint 2>&1` report `error[LELE033]: \`crate::datalog\` is not allowed in boundary "restrictions are rule values" (__restrictions__)` at that line (exit 1); reverted, proving the boundary scans `__restrictions__/` although it sits outside `src/`. Gate after revert: `just lint 2>&1` and `just test 2>&1` green (see report-P14-B2.md).

### Touched outside the home area
- None beyond the brief's leash: `crates/rule-engine/lele.toml` (the block above) only; the temporary negative-check line was reverted and no `r*.rs` file is in the commit.

### Heads-up for other branches
- Production code in `__restrictions__/` may not use `crate::rule_interpreters`, `crate::datalog`, `crate::rust`, `crate::declarations` or `crate::hooks` (LELE033); `crate::datalog` remains usable inside `#[cfg(test)]` review tests in those files. No API or behaviour change.

## 2026-12-17

### Agreed with the user
- Agreed with the user (job P14-X1, brief in `.local-run/orchestrator/2026-12-12-datalog-line/worker-env.md`): a `BecomeTarget` target is a vocabulary `ObjectOrPlayer` (CR 115.1), behaviour-preserving: every `ArgValue` match treats `ObjectOrPlayer(x)` exactly as it treated `Entity(x.entity())`, and `Event::affected()` keeps today's result (player targets were `Entity`, so still not included — noted as a possible later fix).

### Changed
- New `crates/vocabulary/src/terms/object_or_player.rs`: `ObjectOrPlayer::{Object(Entity), Player(PlayerId)}` with `entity()` (both cases) and `player()` accessors; re-exported in `terms/mod.rs` and the prelude. `ArgKind::ObjectOrPlayer`, `ArgValue::ObjectOrPlayer(..)` (+ `object_or_player()` accessor, `kind()` arm; `entity()` now also returns the underlying entity so `.entity()` callers see the same answer as before, `player()` unchanged); `BecomeTarget::target: terms::ObjectOrPlayer`; derive arm in `crates/event-derive/src/lib.rs` mirroring `PlayerId`.
- All 8 construction sites classify player vs object from facts they already have (see report-P14-X1.md): `r601_2c_targets.rs` / `r603_3d_trigger_targets.rs` gained a `Query<(), With<players::Player>>`; `is_legal_target.rs` reads the `Player` component through its existing `Targeting` (Rules) access — no signature change; the three pick paths use `players_in_game` / the `Player` component.
- Every exhaustive `ArgValue` match gained an `ObjectOrPlayer` arm mirroring the `Entity` arm (compiler-flagged list plus partial matches with an `Entity` arm found by audit: `eval_with_proposal`, `push_provided`, `defines`, `performs`, `eval_event_is`, `show_may`, `arg_entity`, `resolve_top_card_of_library`, `translate_pick_filter`, effect-context/effect-performer subject resolution). `resolve.rs` routes `ObjectOrPlayer` through the same entity lookup and Player-component check as `Entity` did. Five functions that my arms pushed over clippy's 100-line limit were compressed without `#[allow]` (combined `Entity|ObjectOrPlayer` arms via `entity()` in `legality_with_facts.rs`/`compare_rule_sets.rs`, accessor match in `replacements.rs`, one-line arm in `resolve.rs`, entities-check classification in `pick_candidate_facts.rs`).
- Tests extended only where a type changed: `__cross_checks__/event_args_tests.rs` BecomeTarget row, `arg_value.rs` test_usage, event-derive kind test, and `datalog_event.rs` test_usage now asserts `BecomeTarget::X.kind == ColumnKind::ObjectOrPlayer` matches `kinds()[0] == ArgKind::ObjectOrPlayer`. No new tests, no expectation changed beyond the type wrapper.

### Touched outside the home area
- `crates/vocabulary/` (new term, `ArgKind`/`ArgValue`/`BecomeTarget` types) and `crates/event-derive/` (derive arm) are outside the datalog home area; both are this job's leash. `crates/rule-engine/` edits are the X0 §6 sites, compiler-flagged matches, the 8 constructions, and the partial-match sites above. No `lele.toml` change.

### Heads-up for other branches
- `BecomeTarget::target` is now `terms::ObjectOrPlayer`, `ArgValue` has a seventh variant, and `ArgValue::entity()` is no longer `const` (it calls `ObjectOrPlayer::entity()`, which derefs `PlayerId`). Any exhaustive `ArgValue` match outside this branch needs the new arm; treat it exactly as `Entity(x.entity())`. `Event::affected()` still excludes player targets (they were `Entity` before) — fixing that is a separate, behaviour-changing job.
