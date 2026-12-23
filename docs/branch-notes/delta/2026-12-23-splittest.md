# 2026-12-23 splittest

`test_usage` in `crates/rule-engine/mtds/solver/compile_card.rs` no longer loops over `ALL_CARDS`.
The loop body moved unchanged into `compile_card_pool_part(part)` in
`crates/rule-engine/src/testing/__fixtures__/compile_card_pool_part.rs`, next to the other shared test helpers.
It walks `ALL_CARDS.iter().skip(part).step_by(PARTS)` with `PARTS = 8` and calls
`datalog::Solver::compile_card` (the same delegate as before, now called by path).
Eight `#[test]` fns in `compile_card.rs` (`compiles_card_pool_part_0` to `_7`) run it, so nextest runs them side by side.
