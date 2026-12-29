# commander_return_instance rebuilds the 903.9b instance only to compare it

Seen: 2026-12-29, c6 advisor2 review (Refactor 3), confirmed in this job
Where: `crates/rule-engine/__comprehensive_rules__/r614_1a_r614_5_r616_1_replacement_effects.rs:584` (`commander_return_instance`), used by `still_applies` at line 605
Why: `commander_return_instance` rebuilds the whole 903.9b replacement (effect, `may`, change) only so `still_applies` can compare it for equality with each candidate instance. The Record 2 fix (skip the instance when it is the last one in `applied`) may make the rebuild and the equality comparison unnecessary; until then the cost is a rebuilt effect per `choose` pass and a comparison whose meaning (source + change) is not visible at the call site.

Before: `commander_return_instance(answers, event)` rebuilds the instance; `still_applies` compares `commander_return == Some(instance)`.
After: whatever Record 2's fix leaves simplest — possibly no rebuild at all, possibly a named predicate "is the 903.9b instance for this event" that does not construct the outcome.
