# The gift helpers `a_food`, `an_octopus` and `an_extra_turn` have no caller

Seen: 2026-12-27, kr6 fix1 (advisor milestone 1 review, Refactor)
Where: `crates/vocabulary/src/keywords/r702_174a_gift.rs:99` (`a_food`), `:113` (`an_extra_turn`), `:120` (`an_octopus`); re-exported at `crates/vocabulary/src/keywords/mod.rs:574` and `crates/vocabulary/src/card_text/keywords.rs:10`
Why: no card calls them (`a_card` and `a_tapped_fish` beside them have callers), so three gift-token helpers sit as dead public syntax a reader must still check for users; the user's call on the rest of this bullet is still open (advisor report).

Before: `pub fn a_food()`, `pub fn an_extra_turn()` and `pub fn an_octopus()` in the gift keyword file, re-exported and never called by a card.
After: delete the three helpers and their re-exports; the first card that prints "Gift a Food" / "Gift an Octopus" / "Gift an extra turn" adds its helper back with its game test.
