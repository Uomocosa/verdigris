# "Not cast" for a reveal is written twice

Seen: 2026-12-28, advisor review of the follow-up refactor (report-advisor1.md, Refactor 1)
Where: crates/rule-engine/__comprehensive_rules__/r701_20a_reveal_top.rs:77 (`in_library`), crates/rule-engine/__comprehensive_rules__/r701_20a_reveal_top.rs:89 (`not_cast`, called at :151); crates/rule-engine/src/stack/__bevy_systems__/put_rest_after_cast.rs:51 (inline `not_cast`, Reveal arm at :59)
Why: the same "cards still in that player's library" test lives in two places, so a change to what counts as not cast must be made twice and can drift. The old code had it once.

Before: `in_library`/`not_cast` helpers in r701_20a, and an inline copy of the library check in `put_rest_after_cast`.
After: one method on `PendingTopCard` (e.g. `not_cast(..)`) used by both, also holding the exile case (cards still in exile), so kind decides in one place.
