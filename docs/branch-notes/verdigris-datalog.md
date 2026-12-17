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
