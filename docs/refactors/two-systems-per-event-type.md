# Two Bevy systems per event type

Seen: 2026-12-29, agent benchmark
Where: `crates/rule-engine/src/rules/__traits__/event_registration_ext.rs`
Why: every event type adds a `record_did` system to `Update` and a `count_announced_events` system to `SettleEvents`, about 75 of each. Bevy compares every unordered pair when it builds the schedules, once per game: without them the first action of a game takes 54 ms instead of 79, about 8 % of the CPU time of the engine's tests.

Before: `app.add_systems(Update, record_did::<E>.in_set(RuleSet::Cleanup))` for each event type `E`
After: one system per schedule that goes through the registered event types in a fixed order. The order of the history rows of one frame must stay as it is, or be shown not to matter.
