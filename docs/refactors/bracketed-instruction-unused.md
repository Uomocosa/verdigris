# `bracketed_instruction` has no caller now that its keyword unit test is gone

Seen: 2026-12-27, kr6 fix1 (advisor milestone 1 review, Refactor)
Where: `crates/vocabulary/src/keywords/r702_148a_cleave.rs:59` (definition, named in the doc at `:22`); `crates/vocabulary/src/keywords/mod.rs:517` (re-export)
Why: `grep -rn "bracketed_instruction" crates/ --include="*.rs"` finds only the definition, its doc mention and the re-export, so the helper is dead public syntax a reader must still check for users.

Before: `pub fn bracketed_instruction(effect: logic::Effect) -> logic::Effect` in the cleave keyword file, re-exported and never called.
After: delete `bracketed_instruction` and its re-export; the first cleave card that prints a bracketed instruction adds the syntax back with its game test.
