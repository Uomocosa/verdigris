# The trigger-to-stack step is written twice in r603

Seen: 2026-12-23, review of milestone m2 (report-review-m2.md, Refactor 1)
Where: crates/rule-engine/__comprehensive_rules__/r603_3_triggers_on_stack.rs:134-171 (`put_on_stack`), crates/rule-engine/__comprehensive_rules__/r603_3b_apnap_trigger_order.rs:52-69
Why: both copy a `PendingTrigger` into an `AbilityOnStack` field by field. The copies drifted once already: this is where the m2 regression came from.

Before: each file writes `zones::InZone(stack)` and `stack::AbilityOnStack { pair, source, intervening_if, effect, event_args, looks_back, activation: None }` inline.
After: one constructor (for example `stack::AbilityOnStack::from_pending(trigger)` plus the zone insert), used by both files.
