# `resolve_amount.rs` and `monstrosity.rs` still spell `KeywordAmount`

Seen: 2026-12-27, b10fix job (brief item 5)
Where: crates/rule-engine/mtds/effect_performer/resolve_amount.rs:139-145 (test: `Amount::Times(terms::KeywordAmount(2), ..)`); crates/vocabulary/src/card_text/effects/monstrosity.rs:9 (`terms::KeywordAmount(n) * PLUS_ONE_PLUS_ONE`)
Why: the keyword-review batches retired the hand-spelled `KeywordAmount` wrapper from card text (plain numbers and `Mul` impls read as the printed words instead). These two spellings remain: a reader of `monstrosity(2)` sees engine terms (`KeywordAmount`) where the other count effects now just write the number, and the `resolve_amount` test builds the amount the long way.

Before: `terms::KeywordAmount(n) * PLUS_ONE_PLUS_ONE`; `terms::Amount::Times(terms::KeywordAmount(2), Box::new(terms::Amount::Fixed(3)))`
After: `n * PLUS_ONE_PLUS_ONE` in `monstrosity` (as the other `enters_with` counts write it); `2 * terms::Amount::Fixed(3)` (or the `From<i32>` amount) in the test.
