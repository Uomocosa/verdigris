# `FollowUp::perform_with_context` and `perform_counting_casts_with_context` never read `self`

Seen: 2026-12-29, c6 advisor milestone 1 review (`report-advisor1.md`, Refactor 4)
Where: `crates/rule-engine/src/rules/follow_up.rs:55,66`
Why: both methods ignore the `FollowUp` they are called on and only forward to `EffectPerformer`; they belong on `EffectPerformer`, so a reader does not look for follow-up state that is never read.

Before: `follow_up.perform_with_context(effect, context, commands)`
After: `EffectPerformer.perform_with_context(effect, context, commands)` (and the counting twin alike)
