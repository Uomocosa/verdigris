## 2026-12-24 (undaunted: undaunted reads as its rule)

### Agreed with the user

- Undaunted is written as its rule, `THIS.costs_less(cost![1] * count(player() & controlled_by(OPPONENT)))`, and the hand-built `RuleChange` is gone (refactor note `docs/refactors/undaunted-costs-less.md`, deleted with this change).
- Every instance counts (702.125c). Undaunted has no `redundant` mark, so each `#[keyword]` instance adds its own cost change.

### Changed

- `crates/vocabulary/src/keywords/r702_125a_undaunted.rs`: `#[keyword("702.125a/undaunted")]` with the one-line body; the CR text and `# Restates` are kept.
- `crates/rule-engine/__rules__/r601_2f_total_cost.rs`: `sublime_exhalation_costs_one_less_for_each_opponent` gains an inline card `Double Daunt` (undaunted twice, {6}{W}) cast with {2}{W} in pool and two opponents. Green at once: the "redundant" job had already made both instances count, so no production change was needed for the behaviour.
- `docs/refactors/undaunted-costs-less.md`: deleted.

### Touched outside the home area

- `crates/vocabulary/src/keywords/r702_125a_undaunted.rs` and `crates/rule-engine/__rules__/r601_2f_total_cost.rs` (test module only). Both are shared or other-branch paths; no type changed.

### Heads-up for other branches

- None. `undaunted()` keeps its signature.

## Round 2 (undaunted: count(OPPONENT))

### Changed

- `crates/vocabulary/src/terms/count.rs:22-25`: new `From<logic::Players> for Count`, delegating to `Filter::from(players)`. The `Count` data is the same `Matching(player() & controlled_by(players))` as before.
- `crates/vocabulary/src/keywords/r702_125a_undaunted.rs`, `r702_141a_encore.rs`, `r702_116a_myriad.rs`: `count(player() & controlled_by(OPPONENT))` → `count(OPPONENT)`; rustfmt reflowed encore and myriad.

### Touched outside the home area

- `crates/vocabulary/src/terms/count.rs`: additive `From` impl in the shared crate; no existing type changed.
- `crates/vocabulary/src/keywords/r702_141a_encore.rs`, `r702_116a_myriad.rs`: same `count(OPPONENT)` form, no behaviour change.
