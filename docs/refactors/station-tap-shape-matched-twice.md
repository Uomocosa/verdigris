# Station's tap shape is matched in both `mtds/cost/tap_others.rs` and `activation_parts_payable`

Seen: 2026-12-27, fix2 job (advisor review of milestone 2)
Where: crates/vocabulary/mtds/cost/tap_others.rs (`tap_others`); crates/vocabulary/mtds/cost/activation_parts_payable.rs (`activation_parts_payable`)
Why: both match the same station shape — a `TapOthers` part, or a `Tap { count: 1, minimum: 1, filter: another_creature() }` part reading as `TapOthers::OneOther` — so a change to what station's tap is must be made in two places, and the two can drift.

Before: `tap_others` maps `Tap { count: 1, minimum: 1, filter } if *filter == another_creature()` to `Some(TapOthers::OneOther)`, and `activation_parts_payable` carries the same match arm to count it as the one tap-others part.
After: one method on `CostPart` says which `TapOthers` a part is (`CostPart::tap_others()` returning `Option<TapOthers>`, covering both the `TapOthers` part and the spelled-out tap), and both `tap_others` and `activation_parts_payable` call it.
