# "Does this event carry the follow-up?" is written twice, with different lists

Seen: 2026-12-26, milestone review (kr3 fix4)
Where: crates/rule-engine/mtds/effect_performer/perform_and_write.rs:21-41 (seven event kinds) and crates/rule-engine/__comprehensive_rules__/r608_2_r608_2c_resolve.rs:526-535 (`carries_then`, three event kinds)
Why: both places answer "does this output event already carry the effect's `then`, so the follow-up must not also be written/rooted separately?", but the lists differ — `perform_and_write` checks MoveToZone, LoseLife, Search, LookAtTop, ExileFromTop, RevealTop and RequestChoose, while `carries_then` checks only MoveToZone, RequestChoose and LoseLife. A new event kind with a `then` field must be added in both places by hand, and the two copies have already drifted.

Before: the match on `AnyEvent` written out in `perform_and_write.rs` and again as `carries_then` in `r608_2_r608_2c_resolve.rs`, with different arms.
After: one `carries_then(output)` beside `AnyEvent` (or on `EffectOutput`), used by both, so the list of events that can carry a follow-up exists once.
