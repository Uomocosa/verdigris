# "Is this attack-cost entry settled" and "release the declaration" repeated

Seen: 2026-12-29, c6 advisor2 review (Refactor 1), confirmed in this job
Seen: 2026-12-30, c6 small3 — `give_fresh_priority_when_declaration_settles` now uses `!pending.is_empty() && pending.iter().all(..)` (was `any`), and the discard-legality check lives in `payer_can_discard` (called from payment and from `settle_discard_attack_costs`); the settled expression below still repeats at the other payment steps, and releasing the declaration still repeats
Where: `crates/rule-engine/__comprehensive_rules__/r508_1g_r508_1h_r508_1i_r508_1j_attack_costs.rs` (the settled expression at lines 308, 449, 515, 537 and the pending-discards half at 496), and the same question in `r508_1k_becomes_attacking.rs`
Why: whether an entry has settled (no costs left, no locked mana, no pending discards) is written out five times, and releasing the declaration (re-emitting `Resolve<Attack>` once every entry settled) three times. A change to what "settled" means — Record 1's illegality check is such a change — has to be made in every copy, and a missed copy is exactly the two-attackers hang.

Before: `entry.costs.is_empty() && entry.locked_mana.is_none() && entry.pending_discards == 0` repeated at each payment step.
After: one `settled` method on `PendingAttackCost` and one helper for releasing the declaration when every entry has settled.
