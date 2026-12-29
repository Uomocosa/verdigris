# The general as-enters choices still name their first keyword (devour)

Seen: 2026-12-25, advisor report 2 (Refactor 3)
Seen: 2026-12-29, c6 test job — left whole for milestone 2 (the `replace` job in plan.md), because it changes behaviour
Where: crates/rule-engine/__comprehensive_rules__/r614_1a_r614_5_r616_1_replacement_effects.rs:22 (`DEVOUR_PICK`), :26 (`DEVOUR_CAUSE`), :136 (every `Sacrifice` choice gets `DEVOUR_PICK`), :239 (`amplify_candidates`, which ignores the filter it is given), :266-277 (the `filter == creature()` special case)
Why: the general as-enters machinery is keyed to devour, the first keyword that used it. Any other sacrifice choice is asked as "devour" and caused by "devour", amplify's reveal ignores its printed filter and re-derives subtypes, and a plain `creature()` sacrifice is special-cased to a hand-written candidate set instead of using its filter.

Before: `vocabulary::terms::EnteringChoice::Sacrifice(_) => Some(DEVOUR_PICK)` and `Sacrifice(cards) if cards.filter == effects::creature() => Some(devour_creature_candidates(..))`.
After: the pick id and cause come from the choice itself (one general sacrifice/reveal id), amplify uses the filter it is given, and the `creature()` case goes through the general `Matching` candidates.
