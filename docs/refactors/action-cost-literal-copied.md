# The full `ActionCost` literal is copied

Seen: 2026-12-27, kr5 fix1 (advisor milestone review 1)
Where: `crates/vocabulary/mtds/may_cast_from/by.rs:11` and its test `:53`; `crates/vocabulary/mtds/rather_than/build.rs:5` and its tests `:42`, `:66`; `crates/vocabulary/mtds/additional/build.rs:5`; `crates/rule-engine/__comprehensive_rules__/r601_2a_cast.rs:315`; escape test `crates/vocabulary/src/keywords/r702_138a_escape.rs:69`; harmonize test `crates/vocabulary/src/keywords/r702_180a_harmonize.rs:59`
Why: each copy writes all 14 fields to say two or three of them, so adding a field to `ActionCost` means editing every copy, and the copies state the defaults (`instance: 0`, `listed: None`, `to_graveyard_if_not_cast: false`, …) a reader must decode each time.

Before: `terms::ActionCost { form: Alternative, id: …, instance: 0, mana: …, parts: …, condition: None, from: Some(…), listed: None, turn_up_cost: None, target: None, to_graveyard_if_not_cast: false, rather_than: Some(MANA_COST), when: Announced, repeatable: false }`
After: start from the constructor that already says the shape and override what differs: `terms::ActionCost { parts: …, ..terms::ActionCost::mana_only(id, mana, from) }` (and `..ActionCost::optional(id, mana)` for the paid-on-top copy in `additional/build.rs`), as the prototype and more-than-meets-the-eye tests already do (`r702_160a_prototype.rs:92`, `r702_162a_more_than_meets_the_eye.rs:62`).
