# Riot and unearth give haste through a detour, not on the object

Seen: 2026-12-23, review of milestone m1 (report-review-m1.md, Refactor 2)
Where: crates/vocabulary/src/keywords/r702_136a_riot.rs:29-35, crates/vocabulary/mtds/you/may_have.rs:31; the roles `MoveToZoneRoles` and `Created` have no `gain` method (grep `fn gain`)
Why: the card's words are "it gains haste". The detour `card_text::gain(haste()).object_from(entered)` hides the object the effect is about, so the code reads less like the card than it did before the m1 change.

Before: `card_text::gain(haste()).object_from(entered).until_end_of_game()`
After: `entered.gain(haste()).until_end_of_game()`, with `gain` added to `MoveToZoneRoles` and `Created`.
