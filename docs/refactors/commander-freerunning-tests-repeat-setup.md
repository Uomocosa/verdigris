# The three commander freerunning tests repeat one setup

Seen: 2026-12-25, advisor report 1 (Refactor, commander freerunning tests bullet)
Where: crates/rule-engine/__comprehensive_rules__/r601_2h_pay.rs:3891 (commander dealt combat damage), :3948 (that commander died), :4028 (opponent's commander); the "died" test hides two steps behind `if pending` at :3989 and :3992
Why: each test redoes cast-the-commander, advance a turn, attack, gain mana and cast Brotherhood Ambushers. A fix to that path must be made in three copies, and the `if pending` steps pass silently when no choice is asked, so a missing graveyard-order choice is never seen.

Before: three copies of the commander setup; the "died" test's sacrifice aftermath guarded by `if game.pending_choice().is_some() { game.play([p1.choose([])])?; }`.
After: one helper that deals the commander damage (and returns the game and cards), used by all three; the "died" steps played unconditionally.
