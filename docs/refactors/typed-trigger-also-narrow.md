# TypedTrigger::also ignores the subject and any if_

Seen: 2026-12-23, review of milestone m1 (report-review-m1.md, Refactor 3)
Where: crates/vocabulary/src/logic/replacement.rs:114-119
Why: `TypedTrigger<DealDamage>::also` builds its hook from the trigger's `provided` definition only. It drops the subject and any `.if_(..)`. So `creature().provided(DEAL_DAMAGE).also(..)` would read as THIS and silently lose the filter. No card does this today.

Before: `creature().provided(DEAL_DAMAGE).also(|damage| ..)` compiles and means THIS
After: offer the closure `also` on THIS only, so any other subject is a compile error. Or carry the subject and the condition into the hook.
