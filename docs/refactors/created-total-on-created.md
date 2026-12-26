# `total()` sits on `Created`, so a create follow-up can read a life total that is always 0

Seen: 2026-12-26, milestone review (kr3 fix4)
Where: crates/vocabulary/src/logic/created.rs:17 (`Created::total`); the only intended use is the life-loss follow-up in crates/vocabulary/src/keywords/r702_101a_extort.rs:21
Why: `total()` returns `Amount::LifeLostByPreviousEffect` but lives on `Created`, the result of a `create(..)` effect. `create(..).then(|c| c.total())` therefore compiles and quietly means "gain 0 life" (no life was lost by the create), instead of not being expressible. The method's real owner is the follow-up of a life loss, not of a creation.

Before: `pub const fn total(&self) -> terms::Amount` on `Created`, next to `tokens()` — so `create(1, germ_token).then(|c| YOU.gain_life(c.total()))` typechecks and gains 0.
After: `total()` moves to the life-loss result (or a free `life_lost_this_way()` amount), so only a loss follow-up can name it.
