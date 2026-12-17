# verdigris-datalog

## 2026-12-17

### Agreed with the user

- P15 (`plan-P15-cross-checks.md`): dissolve `__cross_checks__/` in steps; C2 moves the
  translation assert helper into `crate::testing::__queries__`. C1 stopped (no commit):
  vocabulary `src/terms|events|keywords|card_text` are LELE045 `no_tests`, so its placement
  needs a user decision; this job started from `0dbec86b`, not from a C1 commit.

### Changed

- `test(rule-engine): translation assert helpers live in testing::__queries__` (this commit):
  `__cross_checks__/assert_translation_matches.rs` deleted; its two fns now live in
  `src/testing/__queries__/assert_new_translation_matches_old.rs` and
  `assert_old_translation_matches_new.rs` (plus `mod.rs`), mounted from `src/testing/mod.rs`
  and re-exported `#[cfg(test)] pub(crate)` as `crate::testing::assert_*`. The 7
  `__restrictions__/r*.rs` callers (28 call sites) import `crate::testing` and call
  `testing::assert_*`; `__cross_checks__/mod.rs` lost its mount line. Deviations from a pure
  byte move, all lint-forced and behaviour-neutral: the split (LELECORE001, one pub item per
  file; the private verdicts helper and the `test_usage` moved with
  `assert_new_translation_matches_old`, the old-direction file ends with
  `// no test_usage necessary`), two call sites qualify
  `datalog::translate_restrictions::translate_restrictions(...)` (LELE016), and the
  `testing/mod.rs` re-export is `pub(crate)` — the helpers were effectively crate-only inside
  the private `cross_checks` module, and a truly `pub` re-export trips clippy pedantic
  `missing_panics_doc`, whose `# Panics` docs LELECORE015 bans in `src/`.

### Touched outside the home area

- `crates/rule-engine/src/testing/{mod.rs,__queries__/}` and
  `crates/rule-engine/__cross_checks__/{mod.rs,assert_translation_matches.rs}`: outside the
  datalog legality paths (`__restrictions__/`, `src/rule_interpreters/datalog/`,
  `mtds/solver/`), per the agreed P15 plan. No type another crate reads changed.

### Heads-up for other branches

- The helpers are now `crate::testing::assert_new_translation_matches_old` /
  `assert_old_translation_matches_new`, `#[cfg(test)]` and crate-internal
  (`pub(crate)` re-export): downstream crates cannot call them. All 28 call sites were inside
  this crate's `__restrictions__` tests. `__cross_checks__/` still exists for C3–C6.

## 2026-12-17

### Agreed with the user

- P15 step C1 (dissolve `__cross_checks__`): vocabulary-only tests move into
  vocabulary next to their subject. First pass stopped on LELE045: the
  destination folders were `no_tests`. User: "Lift no_tests" (remove
  `src/terms`, `src/events`, `src/keywords` from LELE045 in
  `crates/vocabulary/lele.toml`, keep `src/card_text`), import adaptation
  (qualified/`super::` paths) accepted with assertions unchanged, and the
  swampwalk test goes in `keywords/r702_14c_landwalk.rs`. Lifting it then
  activated LELECORE006 `test_usage` on 115 branching files there; user:
  "Exempt test_usage" for those three folders, like `src/definitions`.

### Changed

- `test(vocabulary): event, keyword and ArgId tests live next to their subject`
  (this commit): `__cross_checks__/{arg_id,keyword_abilities,event_args}_tests.rs`
  deleted (3 `pub mod` lines gone from `__cross_checks__/mod.rs`); their 58 tests
  now sit in `crates/vocabulary/src/terms/arg_id.rs` (2, incl. its `test_usage`),
  each keyword file in `src/keywords/` (15, one per file) and each event file in
  `src/events/` (41, `<event>_args_are_bound`). Bodies verbatim apart from import
  paths (`super::` subject, domain imports, `crate::keywords::flying::BLOCKERS` /
  `crate::keywords::reach()` cross-refs, `card_text::creature()`), plus three
  compiler-forced import trims (`events/cast.rs`, `events/play.rs`,
  `events/opening_hand_action.rs`) and the `Event` trait import in
  `keywords/r702_20a_vigilance.rs`. `crates/vocabulary/lele.toml`: LELE045
  `no_tests` folders now only `src/card_text`; three new `test_usage` exemptions
  for `src/terms`, `src/events`, `src/keywords`. Proof: `#[test]` count 1464 and
  assert-line count 4915 over rule-engine+vocabulary unchanged; `just tp vocabulary`
  on the moved tests green (41+14+1+2); `just fmt`, `just clippy`, `just lint`
  green; `just test` 2181 passed.

### Touched outside the home area

- `crates/vocabulary/` (shared bottom layer, no branch owns it): `lele.toml`,
  `src/terms/arg_id.rs`, 15 `src/keywords/*.rs`, 41 `src/events/*.rs` — tests and
  lint config only, no type another crate reads changed.
- `crates/rule-engine/__cross_checks__/{mod.rs,arg_id_tests.rs,keyword_abilities_tests.rs,event_args_tests.rs}`:
  outside the datalog legality paths, per the agreed P15 plan.

### Heads-up for other branches

- Vocabulary tests may now live in `src/terms`, `src/events` and `src/keywords`
  files (still banned in `src/card_text`); `test_usage` is exempt in those three
  folders like `src/definitions`, so a behaviour-named test there needs no
  `test_usage` sibling and no opt-out. The `lele.toml relaxes rules` banner now
  lists 7 exemptions for vocabulary (was 4).
- `__cross_checks__/` lost 3 more files; 6 remain for P15 C3–C6.

## 2026-12-17

### Agreed with the user

- P15 C3 first stopped (no commit): the brief's "`*_tests.rs` names are accepted
  (LELETEST002)" is false — LELECORE004 flags any `*_tests.rs` file with test items under
  `src/`. User then chose "Colocate" (no config change): tests inline into the `mtds` file
  of the fn they exercise; shared helpers move to `src/testing/__queries__` /
  `__fixtures__` following the C2 pattern.

### Changed

- `test(rule-engine): Datalog translation checks live next to the functions they test`
  (this commit): the 4 `__cross_checks__` files are deleted (mount lines gone);
  `src/rule_interpreters/cross_checks/` and the temporary `datalog/*_tests.rs` mounts are
  gone too. Condition tests sit in `mtds/solver/translate_condition.rs` (7), with the
  single-subject ones next to their fn: activate kinds + controller-is in
  `translate_activation_condition.rs`, arg-amount in `translate_arg_amount.rs`,
  `known_gaps` in `translate_holds.rs`, zone-is in `translate_zone_is.rs`, blocking in
  `translate_points_to_subject.rs`. The 7 keyword `*_translation_matches_the_rule` tests
  are in `mtds/solver/compile_card.rs`, `flying_translation_verdicts_…` in
  `mtds/solver/build_program.rs`; the 82 macro-generated keyword-compile tests live in
  `src/testing/__queries__/keyword_translation_compile.rs` because LELECORE009 forbids
  macro items in a method file (2 violations when placed in `compile_card.rs`) and
  LELETEST005 forbids the invocation inside `mod tests`. Interpreter-agreement tests are
  in `mtds/declarations/validate_attackers.rs` (2) and `push_assignment_whys.rs` (1) —
  outside both L1 boundary folder lists and already combining `Solver` legality with
  `rust::Evaluator` in production. Helpers: snapshots (+ structs) in
  `src/testing/__fixtures__/{snapshot_*.rs,__basic__/structs.rs}`,
  `datalog_derived`/`translate_holds_unbound`/`sample` (+ `EventKind`/`Sample`/row aliases
  in `__queries__/__basic__/`) in `src/testing/__queries__/`, re-exported `#[cfg(test)]`
  `pub(crate)` from `src/testing/mod.rs` like C2; the condition `test_usage` moved with
  `sample`. Proof: assert count 3946 unchanged, `just test` 2181 passed, `just lint`,
  `just clippy` and `just fmt` clean; test names unchanged.

### Touched outside the home area

- `crates/rule-engine/src/testing/{mod.rs,__queries__/,__fixtures__/}`: new helper files
  and mounts (snapshot structs and query types are `pub` under the `testing` feature,
  the fns `#[cfg(test)] pub(crate)`; no type another crate reads changed shape).
- `crates/rule-engine/mtds/declarations/{validate_attackers,push_assignment_whys}.rs`:
  test modules only — outside the datalog legality paths, per the agreed colocate choice
  (the L1 datalog boundary forbids `crate::rust` under `mtds/solver/` even in tests).

### Heads-up for other branches

- Helpers are now `crate::testing::{snapshot_a, snapshot_a_prime, snapshot_b, snapshot_c,
  snapshot_combat, datalog_derived, sample, translate_holds_unbound}` (`#[cfg(test)]`,
  crate-internal) plus `testing::{SnapshotA, …, EventKind, Sample, ConditionRow, …}`.
- `__cross_checks__/` is down to 2 files (`event_restriction_ids_tests.rs` for C4,
  `measure_legality_projection.rs` for C5). Test paths changed, e.g.
  `mtds::solver::translate_holds::tests::known_gaps`.

## 2026-12-17

### Agreed with the user

- P15 step C4 (`plan-P15-cross-checks.md`): `event_restriction_ids_tests` stays (VRDG003
  checks doc-comment CR quotes of `__restrictions__`, not these restriction-id constants),
  but moves next to the constants it checks in vocabulary.

### Changed

- `test(vocabulary): restriction-id rule-number checks live next to each event`
  (this commit): `crates/rule-engine/__cross_checks__/event_restriction_ids_tests.rs`
  deleted (mount line gone from `__cross_checks__/mod.rs`); its 7 tests now sit in the
  `#[cfg(test)]` module of the vocabulary event file defining the constants:
  `assign_combat_damage` (NOT_A_BLOCKER), `activate` (10 ids), `cast` (5), `deal_damage`
  (ZERO_DAMAGE), `opening_hand_action` (NOT_IN_OPENING_HAND) and `play` (8) get their
  `<event>_restriction_rule_numbers_occur_in_comprehensive_rules` test, and
  `declare_blocker_restriction_ids_are_unique_across_declare_rules` (declare_blocker +
  attack ids) lives in `declare_blocker.rs`. No existing test in those files checked the
  same thing (only `<event>_args_are_bound`), so nothing merged. Bodies/assertions
  byte-identical apart from the `include_str!` depth (`../../../` →
  `../../../../docs/MagicCompRules-20250919.txt`) and import paths (own-file constants via
  `use super::<CONST>;` bare, attack ids stay `events::attack::<CONST>` with
  `use crate::events;`). Proof: `#[test]` count 1454 and assert-pattern count 4820 over
  rule-engine+vocabulary unchanged; assert blocks identical as a multiset;
  `just tp vocabulary rule_numbers` (6) and `restriction_ids_are_unique` (1) green;
  `just test` green (see the commit's gate).

### Touched outside the home area

- `crates/vocabulary/src/events/{assign_combat_damage,activate,cast,deal_damage,declare_blocker,opening_hand_action,play}.rs`:
  test modules only — no type another crate reads changed.
- `crates/rule-engine/__cross_checks__/{mod.rs,event_restriction_ids_tests.rs}`: outside
  the datalog legality paths, per the agreed P15 plan.

### Heads-up for other branches

- The restriction-id rule-number checks now run as vocabulary crate tests
  (`vocabulary::events::<event>::tests::<event>_restriction_rule_numbers_…`), so a
  `just tp vocabulary …` run covers them; they are gone from verdigris-rule-engine.
- `__cross_checks__/` is down to 1 file (`measure_legality_projection.rs` for C5).

## 2026-12-17

### Agreed with the user

- P15 step C5 (`plan-P15-cross-checks.md`): the `measure_legality_projection` timing
  test becomes a Criterion bench run by hand (`just bench`, new surface approved:
  benches are never part of `just test` / `test-all` / the hooks). First pass stopped
  (no commit): nextest runs a `harness = false` bench as 72 smoke tests under
  `just test` (`--all-targets`), which contradicts "by hand only". User: Option A —
  exclude the bench binary in `.config/nextest.toml` (`and not binary(legality)` in
  `default-filter`). The `slow`/`previews` recipes use `--ignore-default-filter`, so
  the exclusion does not apply there; their tag expressions (`_slow(::|$)` at
  justfile:113, `_(png|scene|mp4)_preview` at justfile:125) cannot match a bench
  name (no bench id contains `_slow` or `_preview`; verified by listing both
  expressions over the rule-engine package: 0 bench entries).

### Changed

- `build(rule-engine): legality timings are a Criterion bench (just bench)`
  (this commit): `__cross_checks__/measure_legality_projection.rs` (671 lines, one
  ignored timing test, 7 hand clippy allows) deleted, mount line gone from
  `__cross_checks__/mod.rs` (folder now empty but for that mount; C6 removes both).
  `crates/rule-engine/benches/legality.rs` (new) times the same default/busy boards
  and the same phases (legal_actions total/full/needed/evaluate, pick programs +
  candidate facts, whole-board card cost changes, activation programs for
  play/cast/attack/declare-blocker/activate, proposal evaluate): 36 benches per
  board, 72 total, Criterion config sample_size 20 / warm-up 500 ms / measurement
  1 s. The pub(crate) phases are reached through a 5-fn facade in
  `src/testing/__queries__/` (`legality_all_program`, `legality_pick_program`,
  `legality_pick_candidate_facts`, `legality_card_cost_changes`,
  `legality_activation_program`, each its own file, `// no test_usage necessary`,
  re-exported as `crate::testing::legality_*` under the `testing` feature);
  already-public phases are called directly. `criterion = "=0.8.2"` (html_reports)
  added to root `[workspace.dependencies]`; rule-engine gets it as a
  dev-dependency plus `[[bench]] name = "legality"`, `harness = false`,
  `required-features = ["testing"]`. New `just bench` recipe:
  `cargo bench -p verdigris-rule-engine --features testing`. `.config/nextest.toml`:
  `default-filter` gains `and not binary(legality)`. Dropped numbers: the P11J3
  per-projector medians (would need a 6th facade fn past the cap) and its
  count-only prints (fallback-fact counts, activate_checks, pair-call counts);
  `proposal_declare_blocker/project_facts_for_program` (identical inputs to the
  declare-blocker one). Proof: source `#[test]` count −1 (the deleted test was
  `#[ignore]`d, so passed count is unchanged), `just test` 2181 passed (was 2253
  with bench smoke tests before the nextest exclusion), `just fmt`/`just clippy`/
  `just lint` green, `just bench` run once for the baseline —
  `default/legal_actions` 4.64 ms, `busy/legal_actions` 13.28 ms, full 72-row table
  in `.local-run/orchestrator/2026-12-12-datalog-line/report-P15-C5.md` (Gz compares
  against it).

### Touched outside the home area

- `Cargo.toml` (workspace dependency), `crates/rule-engine/Cargo.toml`
  (dev-dependency + `[[bench]]`), `crates/rule-engine/benches/` (new),
  `crates/rule-engine/src/testing/{mod.rs,__queries__/}` (facade + mounts),
  `crates/rule-engine/__cross_checks__/{mod.rs,measure_legality_projection.rs}`,
  `justfile` (the `bench` recipe), `.config/nextest.toml` (default-filter): outside
  the datalog legality paths (`__restrictions__/`, `src/rule_interpreters/datalog/`,
  `mtds/solver/`), per the agreed P15 plan (the nextest line approved after the
  first-pass stop). No existing type another crate reads changed shape; the facade
  fns are additive and exist only under the `testing` feature. (`Cargo.lock` is not
  tracked in this repo, so the new dependency adds no lock commit.)

### Heads-up for other branches

- Measure legality with `just bench` (by hand only; ~2 min for all 72 benches).
  The bench binary is excluded from `just test` by the nextest default filter, and
  the `slow`/`previews` tag patterns cannot match bench names, so no suite picks it
  up. If a bench ever fails to set up, its needed/evaluate pair silently vanishes
  from the bench list (setup is `if let Ok(..)`-guarded) — check the bench count.
- `__cross_checks__/` holds only its (now empty) `mod.rs` mount; C6 removes the
  folder and the `#[path]` mount in `lib.rs`.
- Baseline caveat for the speed jobs: both board groups run in one process in
  registration order (default first), so process-global caches can carry into the
  busy build numbers (e.g. `busy/build_all_program` 31.7 µs vs `default` 611 µs);
  compare like-for-like under the same bench.

## 2026-12-17 (P15-C6)

### Changed
- Removed the empty `crates/rule-engine/__cross_checks__/` folder and its `#[path]` mount in `src/lib.rs`: every former cross-check now lives next to what it tests (vocabulary events/keywords/terms, mtds solver/declarations test modules), helpers in `src/testing/__queries__` / `__fixtures__`, timings in `benches/legality.rs` (`just bench`).

### Heads-up for other branches
- `__cross_checks__/` is gone. Translation assert helpers: `crate::testing::assert_{new,old}_translation_matches_*`. Vocabulary `src/terms|events|keywords` may hold tests now (test_usage not required there).
