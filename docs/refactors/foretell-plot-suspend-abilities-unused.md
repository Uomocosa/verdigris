# `foretell_abilities`, `plot_abilities` and `suspend_abilities` have no production caller

Seen: 2026-12-29, c6 advisor milestone 1 review (`report-advisor1.md`, Refactor 2)
Where: `crates/vocabulary/src/logic/card_definition.rs:224,228,232`
Why: only their own tests call these three readers now that the push lists use `special_action_for`; three words on `CardDefinition` that nothing in the engine reads.

Before: `pub fn foretell_abilities(&self) -> Vec<terms::ForetellAbility> {}` (and the plot/suspend twins)
After: delete the three readers, with the doc lines naming them.
