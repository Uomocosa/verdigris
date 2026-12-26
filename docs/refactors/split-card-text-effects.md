# `card_text/effects.rs` holds 52 effect builders in one file that most jobs edit

Seen: 2026-12-26, advisor report 7 (refactors 2 and 3)
Where: crates/vocabulary/src/card_text/effects.rs (1051 lines, 52 `pub fn`; changed by 17 of the 72 commits from cddbf9f0 to b4780c0b)
Why: Delta's merge dropped one side's edits without a conflict at least 6 times in refactor 2, almost always in this file,
each costing a repair round. Refactor 3 therefore ran its batches one after another (0.8 workers busy of 3). Propose it
FIRST in the next refactor plan: it lets later batches run side by side.

Before: every effect builder (`sacrifice`, `create`, `exile`, ...) in `card_text/effects.rs`.
After: one builder per file under `card_text/effects/`, re-exported as today, so parallel jobs edit different files.
