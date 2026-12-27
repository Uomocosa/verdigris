# `was_entwined` has no caller now that its keyword unit test is gone

Seen: 2026-12-27, kr6 fix1 (advisor milestone 1 review, Refactor)
Where: `crates/vocabulary/src/keywords/r702_42a_entwine.rs:43` (definition); `crates/vocabulary/src/keywords/mod.rs:287` (re-export)
Why: `grep -rn "was_entwined()" crates/ --include="*.rs"` finds only the definition, so the helper is dead public syntax a reader must still check for users; plan C8 already retires it in favour of `cost(ID).was_paid()`.

Before: `pub fn was_entwined() -> logic::Condition` beside the entwine keyword, re-exported and never called.
After: delete `was_entwined` with C8 (or, until C8 lands, delete it alone); a card that prints "entwined" writes `cost(ID).was_paid()`.
