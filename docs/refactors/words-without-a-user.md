# Words without a user, kept for wordings that were taken back

Seen: 2026-12-28, kr6 fix3 job (advisor3 Refactor 4)
Where: `crates/vocabulary/src/card_text/conditions.rs:324` (`during_your_turn()`); `crates/vocabulary/src/terms/this.rs:78` (`THIS.is_in(..)`), `crates/vocabulary/src/terms/this.rs:83` (`THIS.is_a(..)`); `crates/vocabulary/src/logic/cant_restriction.rs:66` (`CantRestriction::with`, a copy of `RestrictionFilter::with` at `crates/vocabulary/src/logic/restriction_filter.rs:52`)
Why: `grep -rn "during_your_turn()" crates/` finds only the free function (the living-metal user is the `.during_your_turn()` method on a continuous ability, a different word), and `THIS.is_in(..)` / `THIS.is_a(..)` have no production caller (only unit-test examples in `this.rs`). They were made for the wordings test3 took back (C2 `THIS` in cast permissions, C16 `controlled_by(OPPONENT)` in hexproof); a reader must still check whether they are part of the intended syntax or dead. `CantRestriction::with` duplicates `RestrictionFilter::with`'s body under a second name.

Before: the free `during_your_turn()`, `THIS.is_in(..)`, `THIS.is_a(..)` and `CantRestriction::with` exist with no production user.
After: delete them, or keep them only if Record 2 (teach the engine the two wordings test3 took back) is planned; if kept, say so on each item.
