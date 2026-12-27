# The `DayNight::Neither` arm of `as_it_becomes` has no caller

Seen: 2026-12-27, kr6 fix1 (advisor milestone 1 review, Refactor)
Where: `crates/vocabulary/src/card_text/effects/as_it_becomes.rs:38` (the `Neither` arm); `crates/vocabulary/src/terms/day_night.rs:15` (the `Neither` variant)
Why: the only callers pass `Day` (nightbound, `r702_145e_r702_145g_nightbound.rs:34`) or `Night` (daybound, `r702_145b_r702_145d_daybound.rs:52`), so the `Neither` arm — a `BecomesDay` hook gated on `!Condition::True`, i.e. one that can never fire — is dead code that lost its only test when the keyword unit tests were deleted; a reader must still work out whether "as it becomes neither" means anything.

Before: `terms::DayNight::Neither => (Target::event::<events::BecomesDay>(), self.when & !logic::Condition::True)` in the `do_` match.
After: remove the arm if the type allows it — e.g. `as_it_becomes` takes only the day/night designations it can announce, while `DayNight::Neither` stays as the state the game starts in (`terms/day_night.rs:26`).
