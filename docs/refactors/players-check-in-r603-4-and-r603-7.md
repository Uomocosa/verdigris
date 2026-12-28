# The "which players" check for a step trigger is written in both r603_4 and r603_7

Seen: 2026-12-25, advisor report 1 (Refactor, last bullet, first half)
Where: crates/rule-engine/__comprehensive_rules__/r603_4_intervening_if.rs:59 (`who.resolve(Some(controller), &players).contains(&state.turn.active)`, again at :93 with the player list built at :82); crates/rule-engine/__comprehensive_rules__/r603_7_delayed_triggered_abilities.rs:85-86 (`who.resolve(Some(trigger.controller), &in_turn_order).contains(&state.turn.active)`)
Why: the same resolve-against-the-active-player check, with a player list built by hand in r603_4, lives in both files. A change to how `Players` (`YOU`/`ANY`/`OPPONENT`) picks the active player must be made in both places.

Before: `who.resolve(Some(controller), &players).contains(&state.turn.active)` in r603_4, and the same with `in_turn_order` in r603_7.
After: one check on `Players` (for example `names_active(controller, state)`) used by both, with the player list built once there.
