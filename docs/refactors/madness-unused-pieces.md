# Madness does not use the pieces made for it; BY_DISCARD has no user

Seen: 2026-12-23, review of milestone m2 (report-review-m2.md, Refactor 2)
Where: crates/vocabulary/src/keywords/r702_35a_madness.rs:37-58 (reads the move with `zone_is(..)` and `this_way()`); crates/vocabulary/src/card_text/by_discard.rs (`BY_DISCARD`, re-exported at card_text/mod.rs:32, no other user in crates)
Why: the report says madness "reads like the preview", but the piece built for it (`put_into`) is not used there, and `BY_DISCARD` is dead code. Check first whether the discard test in madness (`Condition::CausedBy(events::Discard::ID)`, line 39) is the same condition as `BY_DISCARD`.

Before: `zone_is(terms::ZoneName::Exile).of(events::MoveToZone::TO) & this_way()`
After: `put_into(terms::ZoneName::Exile) & this_way()`; the discard test becomes `BY_DISCARD` if they are the same; delete `BY_DISCARD` if nothing else needs it.
