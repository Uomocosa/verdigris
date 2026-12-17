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
