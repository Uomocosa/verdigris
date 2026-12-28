# Station's tap shape is still matched in `activation_parts_payable` after the builder stopped making it

Seen: 2026-12-27, fix2 job (advisor review of milestone 2); updated 2026-12-28, kr6 fix3 job (advisor3 Refactor 2)
Where: `crates/vocabulary/mtds/cost/activation_parts_payable.rs:17-25` (the spelled-out `Tap` arm); `crates/vocabulary/src/card_text/effects/tap.rs:25-31` (the `tap` builder); `crates/vocabulary/mtds/cost/tap_others.rs` (`tap_others`, updated by the report job)
Why: after the report job the `tap` builder never makes that `Tap` part for station's cost — `tap(one(another_creature() & controlled_by(YOU)))` becomes a `CostPart::TapOthers(TapOthers::OneOther)` part (`tap.rs:31`), and `tap_others` now matches only that part. `activation_parts_payable` still carries the spelled-out `Tap { count: 1, minimum: 1, filter }` arm reading as the same one tap-others part, so one shape is still spelled in two vocabularies and a hand-written `Tap` part (never made by a builder) is still counted as station's tap.

Before: `activation_parts_payable` counts both a `TapOthers` part and a spelled-out `Tap { count: 1, minimum: 1, filter: another_creature() }` part as the one tap-others part.
After: delete the spelled-out `Tap` arm (and the matching asserts in its `test_usage` that build the cost from `tap(one(another_creature()))`, which now make a `TapOthers` part anyway); both readers then agree that station's tap is exactly `CostPart::TapOthers(_)`.
