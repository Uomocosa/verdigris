# for_the_rest_of_the_game and until_end_of_game do the same thing

Seen: 2026-12-24, review of milestone m3 (report-review-m3.md, Refactor 2)
Where: crates/vocabulary/src/logic/lasting.rs:50 and :54
Why: both return `self.until(terms::Duration::UntilEndOfGame)`. A reader has to check they match.

Before: two methods with the same body; the second has the CR 611.2a doc.
After: keep one (the duration's own name, `until_end_of_game`), move the 611.2a doc onto it, and rename the callers of the other.
