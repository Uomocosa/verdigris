# The hybrid pair order is written twice

Seen: 2026-12-23, review of milestone m2 (report-review-m2.md, Refactor 4)
Where: crates/rule-engine/__rules__/r601_2f_total_cost.rs:311-322 (`HYBRID_PAIRS`), crates/vocabulary/src/logic/hybrid_index.rs:8 (`hybrid_index`, whose doc lists the same order)
Why: the ten pairs are kept in two places in the same order. They agree today; nothing checks it.

Before: `HYBRID_PAIRS` is a hand table indexed by `slot` in r601_2f_total_cost.rs:361.
After: a reverse lookup `hybrid_pair(index) -> (Color, Color)` beside `hybrid_index`, used by r601_2f's loop; `HYBRID_PAIRS` removed.
