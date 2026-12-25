# `a & b` on effects silently drops `b`'s target, object and duration

Seen: 2026-12-25, advisor report 3 (Record 5), recorded by the m3fix job
Where: crates/vocabulary/src/logic/effect.rs:102 (`impl BitAnd for Effect`, starting `crates/vocabulary/src/logic/effect.rs:104` in the advisor report)
Why: `a & b` keeps only `a`'s kind, target, object and duration; `b` contributes only its kind, as a follow-up. A card with two targets written `a & b` compiles and silently loses the second target. A card with two targets must use `.then(..)`.

Before: `target(1, creature()).get(pt!(+1, +1)) & target(1, land()).destroy()` compiles; the land target is lost.
After: `&` carries `b`'s target, object and duration (or refuses the combination), so a second target cannot be lost without an error.
