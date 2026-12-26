# `card_text/effects.rs` holds 52 effect builders in one file that most jobs edit

Seen: 2026-12-26, advisor report 7 (refactors 2 and 3)
Where: crates/vocabulary/src/card_text/effects.rs (1051 lines, 52 `pub fn`; changed by 17 of the 72 commits from cddbf9f0 to b4780c0b)
Why: Delta's merge dropped one side's edits without a conflict at least 6 times in refactor 2, almost always in this file,
each costing a repair round. Refactor 3 therefore ran its batches one after another (0.8 workers busy of 3). Propose it
FIRST in the next refactor plan: it lets later batches run side by side.

Before: every effect builder (`sacrifice`, `create`, `exile`, ...) in `card_text/effects.rs`.
After: one builder per file under `card_text/effects/`, re-exported as today, so parallel jobs edit different files.

Same job, same cause: the test-card list in crates/rule-engine/src/testing/__fixtures__/mod.rs is one wrapped
`pub use cards::{..}` block of 375 names plus a second line of 4, so two jobs that each add a card rewrap the same lines.

Before: `pub use cards::{ACT_OF_TREASON, ADORNED_POUNCER, ..};`
After: `pub use cards::*;` for both, as crates/vocabulary/src/testing/mod.rs does. Tried 2026-12-26: `cargo check --all-targets` and
`just lint` pass with no config change; both lists hold the same 379 names.
Not checked: the token list in crates/vocabulary/src/testing/mod.rs. A glob there would also export `CANT_BLOCK` and
`SNAKE_TOKEN`, which are left out today.
