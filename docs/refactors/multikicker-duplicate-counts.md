# Multikicker's was_kicked and times_kicked repeat kicker's

Seen: 2026-12-23, review of milestone m1 (report-review-m1.md, Refactor 1)
Where: crates/vocabulary/src/keywords/r702_33c_multikicker.rs:34-43, crates/vocabulary/src/testing/cards/lightkeeper_of_emeria.rs:11
Why: the two functions have the same bodies as kicker's (r702_33a_kicker.rs:60-68) and the same cost id, so a reader has to check they agree. Only Lightkeeper of Emeria calls the copy.

Before: `keywords::r702_33c_multikicker::times_kicked()` (its own `cost(keywords::r702_33a_kicker::ID).times_paid()`)
After: delete `was_kicked` and `times_kicked` from r702_33c; Lightkeeper calls `keywords::times_kicked()` (re-exported from kicker, keywords/mod.rs:263).
