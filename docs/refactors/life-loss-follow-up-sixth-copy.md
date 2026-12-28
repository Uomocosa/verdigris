# A sixth follow-up copy remains in the life-loss rule

Seen: 2026-12-28, advisor review of the follow-up refactor (report-advisor1.md, Refactor 4)
Where: crates/rule-engine/__comprehensive_rules__/r119_3_life_loss.rs:110 (builds the context with `EffectContext::for_event`), :115 (`life_lost_by_previous_effect`), :122 (`perform_and_write`)
Why: r119_3 builds the same follow-up context and performs the follow-up by hand, plus carries `life_lost_by_previous_effect`; it was not in the approved five-copy list, so the follow-up shape still has a copy outside `FollowUp` that a change to the shared helper would miss.

Before: r119_3 sets source/controller/cause on a `for_event` context, adds `life_lost_by_previous_effect`, and calls `EffectPerformer::perform_and_write`.
After: r119_3 goes through `rules::FollowUp` (with a way to carry the life lost by the previous effect), so every follow-up is applied in one place.
