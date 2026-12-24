# 2026-12-24 redundant (K2): copies of a keyword count by default

- `Keyword` (`crates/vocabulary/src/logic/keyword.rs`): `per_instance` (default false) is replaced by
  `redundant` (default false). `.redundant()` marks a keyword whose CR text says multiple instances are
  redundant; `is_redundant()` replaces `counts_instances()`.
- Dedup sites now drop a second equal copy only when `is_redundant()`:
  `mtds/characteristics/with_ability.rs:19`, `mtds/characteristics/with_layered.rs:14`,
  `__rules__/r613_1_r613_4c_layers.rs` (`with_merged_components`).
- `#[keyword("CR id", redundant)]` in `crates/vocabulary-macros/src/keyword_expansion.rs` writes `.redundant()`
  on the generated constructor; unit test `test_usage_redundant_mark`.
- `.per_instance()` removed from 31 keyword files; `.redundant()` added to the 32 keyword files whose CR rule
  says "redundant" (702.2f ... 702.155c), hexproof marks both constructors.
- Tests (`mtds/characteristics/with_layered.rs`): `gaining_unmarked_keyword_twice_keeps_both_copies` (red before
  the change: vanishing gave 1, expected 2) and `gaining_redundant_keyword_twice_keeps_one`.
- The layers note in `r613_1_r613_4c_layers.rs` is rewritten for the new default.
