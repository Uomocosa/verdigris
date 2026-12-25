## 2026-12-24 (tapeffect: tap is an effect)

### Agreed with the user

- None. Job brief: `kr2/tapeffect` (plan J5). The "lands target player controls" part of Mistbind Clique is not solved here: see Heads-up.

### Changed

- `crates/vocabulary/src/terms/effect_kind.rs`: `EffectKind::Tap` beside `Untap`, quoting 701.26a.
- `crates/vocabulary/src/logic/target.rs`: `Target::tap(self)`, mirroring `Target::untap`.
- `crates/rule-engine/src/rules/any_event.rs`: `AnyEvent::Tap(events::Tap)`, announced as `Attempt`; the `GainControl` arm is one line (same write, for the 100-line limit).
- `crates/rule-engine/mtds/effect_performer/perform_status_effects.rs`: `EffectKind::Tap` arm beside `PhaseOut`/`PhaseIn` (a status change, 701.26a). Kept out of `perform_continuous_effects.rs`, which is at clippy's 100-line limit.
- `crates/rule-engine/mtds/rules_plugin/add_priority_action_systems.rs`: `Attempt<Tap>` resolver removed from the priority-action set.
- `crates/rule-engine/mtds/rules_plugin/resolution_actions_pipeline.rs`: the same resolver registered in the resolution actions set (nested with the 701.6a counter entry, since the top-level tuple is at Bevy's 20-item limit). Reason: a spell's tap was announced during resolution and never read by the priority-action set.
- `crates/rule-engine/mtds/rules_plugin/resolution_pipeline.rs`: `test_usage` system count 131 → 135 (the four resolver systems now counted here); `add_priority_action_systems.rs` `test_usage` 68 → 64 (the same four left that set).
- `crates/rule-engine/__rules__/r701_26a_tap.rs`: test `pressure_point_taps_the_target_creature_and_draws`.
- Card: `Pressure Point` (instant, {1}{W}, "Tap target creature. Draw a card.") in `crates/vocabulary/src/testing/cards/pressure_point.rs` and `crates/rule-engine/src/testing/__fixtures__/cards/pressure_point.rs`, with registry entries.

### Touched outside the home area

- `crates/rule-engine/src/rules/any_event.rs`, `mtds/rules_plugin/*`: rule-engine internals, one variant and one registration move.

### Heads-up for other branches

- `Target::tap` and `EffectKind::Tap` are new. `lasting_targets_for_created_objects` does not list `Tap` (no created-object tap yet).
- An `Attempt<Tap>` now resolves in the resolution actions set, not the priority-action set. Declare-attackers taps still pass (`r508` 40/40).
- "Lands target player controls" (Mistbind Clique) needs a player reference that a later filter can name. No such block exists; a new one is needed (see the report).
