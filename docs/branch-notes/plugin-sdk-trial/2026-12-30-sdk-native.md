## 2026-12-30 (sdk-native: mill and the legend rule on a draft plugin SDK (trial))

### Agreed with the user
- Trial on branch `plugin-sdk-trial` only: three rules (mill 701.17a, draw 121.1/121.2, legend rule 704.5j) rewritten on a draft native SDK to test the design before any WASM.
- Round 2 shape (user's sketches): an event rule takes `&GameView` and `&Events` and returns an `Outcome`; a choice is one function the engine re-runs, returning `Err(Waiting)` via `?` from `ask`, with nothing executed before `Ok`; a state-based rule takes the game and one player.

### Changed
- New plain-data SDK in `crates/rule-engine/src/sdk/` (bodies in new `mtds/{actor,adapter,events,game_view,outcome,question,view_source}/`): `GameView`, `Events` (resolving/done), `Outcome`, `Question`, `Waiting`, `Answer`, `MillInstruction`, `Cards`/`PermanentList` chain traits, `PlainEvent`, and one generic `Adapter` (`events` / `state_based`) whose Bevy systems execute moves, write `Did`, ask `LEGEND` picks and set `StateBasedActionsPerformed`.
- Mill (701.17a) and the legend rule (704.5j) rewritten as plain functions behind their existing `pub fn` shells; existing rule tests unchanged and green.
- Draw (121.1/121.2) deliberately not moved: it needs staged execution (one card, then pause for choices it did not ask), a held queue, the per-turn cap and `move_object` semantics the draft SDK has no general form for. Details in the job report.
- `mtds/rules_plugin/resolution_actions_pipeline.rs`: mill registered as `r701_17a_mill()`. `mtds/rules_plugin/add_state_based_systems.rs`: expected StateBasedActions system count 27 -> 26 (the legend registration is one system now, not a two-system chain).

### Touched outside the home area
- `crates/rule-engine/src/lib.rs`: registers `pub mod sdk`.
- `crates/rule-engine/mtds/mod.rs`: registers the new SDK body modules.
- Nothing else; no `lele.toml`, `Cargo.toml` or justfile change.

### Heads-up for other branches
- New public module `verdigris_rule_engine::sdk` with the surface listed in the job report; rule files for mill and legend now call `sdk::Adapter::events` / `sdk::Adapter::state_based`.
- The legend rule now asks one name-group at a time per player and buries only after all of that player's groups are answered (it asked all groups at once and buried per answer before); the existing legend tests cover the observable behaviour and pass unchanged.
- Follow-up if the trial continues: draw needs staged outcomes + an engine-held queue before it can move (see report).
