## 2026-12-30 (sdk-native round 3: review fixes and replacing a rule)

### Agreed with the user

- Brief 3 (`brief-sdk-native-3.md`) wins over briefs 1-2: general `put_into`, the legend
  double-question scenario, general event data, `attempt`/`resolve`/`did` names, and replacing a
  rule through Bevy system sets (`Rule("701.17a")`).
- A plugin is a function taking `&mut sdk::PluginRules`; the engine collects plain data plus rule
  functions and turns it into Bevy calls. Several plugins apply in order; the last change naming a
  rule wins. An unknown rule number is an error naming it, never a panic.

### Changed

- SDK: `Action::PutIntoZone { card, zone: Destination }` (Graveyard/Exile/Command only, through
  `MoveAnnouncer`); `EventData { id, args }` with plain `ArgValue`s and `events.attempt/resolve/did`;
  the state-based adapter no longer re-asks an outstanding question.
- `Rule(&'static str)` system sets with chained neighbours for 701.17a (Update, between 121.1 and
  119.3) and 704.5j (StateBasedActions, between 122.3 and 704.5k).
- `RulesPlugin::apply_plugins` (`mtds/rules_plugin/apply_plugins.rs`) collects `PluginRules` and
  removes/re-adds systems in the rule's set in the right schedule. Applied from `MockGame`'s new
  builder step `.plugins(&[...])` (errors land in `MockGame.plugin_error`).
- Tests: legend two-pairs scenario; plugin replace-mill-with-exile, last-plugin-wins, remove-704.5j,
  unknown-rule error, replacement-in-old-set (all in `apply_plugins.rs`).

### Touched outside the home area

- `crates/rule-engine/src/__basic__/enums.rs` + new `newtypes.rs`: the `Rule` system set lives with
  the engine's system sets.
- `crates/rule-engine/src/rules_plugin.rs`: `apply_plugins` shell on `RulesPlugin`.
- `crates/rule-engine/src/testing/mock_game/{game_builder,mock_game}.rs` and
  `mtds/game_builder/spawn_game.rs`: the builder step and plugin application at game build.

### Heads-up for other branches

- SDK surface changed: `Action::PutInGraveyard` is gone (now `PutIntoZone` with `Destination`),
  `Events::resolving/done` are `resolve/did` plus new `attempt`, `Phase` variants renamed,
  `EventData` is now general data (`id` + named args) instead of the closed `EventData::Mill`
  enum, and the plain mill type stays `MillInstruction` (naming it `Mill` trips LELE042 on the
  existing `DatalogEvent for events::Mill`).
- The plugin collector is `sdk::PluginRules`, not `sdk::Rules`: a second `Rules` type would share
  the `mtds/rules/` delegate folder with `crate::rules::Rules` (LELECORE009).
