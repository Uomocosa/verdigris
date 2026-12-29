# r603_3b respawns queued triggers without the owner fallback r603_3 has

Seen: 2026-12-29, c6 triggers job comparing the two trigger-to-stack copies
Where: crates/rule-engine/__comprehensive_rules__/r603_3_triggers_on_stack.rs (controller, then Owner), crates/rule-engine/__comprehensive_rules__/r603_3b_apnap_trigger_order.rs (controller only, in the take_pending respawn loop after ordering)
Why: a trigger queued while triggers are being ordered whose source has no Controller (it functions outside the battlefield, 108.4a: use its owner) is dropped by the 603.3b loop instead of being spawned as a PendingTrigger.

Before: r603_3b resolves the controller with `controllers.get(trigger.source)` only.
After: the same controller-or-owner resolution as r603_3 (603.3a/108.4a), ideally one shared helper; add a red test first (a graveyard/exile-functioning trigger queued during ORDER_TRIGGERS ordering).
