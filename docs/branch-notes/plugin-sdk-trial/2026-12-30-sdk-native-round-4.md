## 2026-12-30 (sdk-native round 4: rules are Bevy systems)

### Agreed with the user

- Brief 4 (`brief-sdk-native-4.md`) wins: a rule file holds only the rule as a Bevy system
  (`Game`/`Events` SystemParams, returns `Outcome` or `Result<Outcome, Waiting>`), registered in
  the pipeline files with `.pipe(carry).in_set(Rule("<CR>"))`. The adapters, `GameView`,
  `ViewSource`, `MillInstruction`, `PlainEvent` and `EventData` are gone.
- The words are the cards' words (`permanent()`, `creature()`, `LIBRARY.of(..)`, `put(..).into(..)`,
  `at_most`, `when`); new words only where the brief allowed (`top`, same-name groups, `except`,
  `when`, `lose_the_game`/`lose_life` on the player view).
- One `rules.replace(id, system)` for every kind of rule; `rules.add(f)` defaults to the
  state-based checks. The two `lele.toml` prelude entries are the user's approved change
  ("Puoi aggiungere i prelude").

### Changed

- Mill (701.17a), legend rule (704.5j), zero life (704.5a) and zero toughness (704.5f) are plain
  SDK functions in their rule files; registration moved to `resolution_actions_pipeline.rs` /
  `add_state_based_systems.rs` with shared carry systems (`carry_events` writes `Did<E>` also for
  replaced rules; `carry_state_based` asks questions and executes).
- Engine `Game` (`src/game.rs`) extended in place: `all(filter)`, `each_player`, `ask_each_controller`,
  `name_and_controller`, plus an `answers` query over the new `AnswerStore` component, drained by
  `ingest_answered` at the head of the state-based chain. No snapshot, no `&World` field (a derived
  `&World` conflicts with the queries and with other params; observed as a schedule-init panic).
- `Events` is a SystemParam reading any engine event (`resolve`/`attempt`/`did`), same events on a
  second ask in one run. Deviation: methods take `&mut self` (the brief's `&self` needs interior
  mutability in `Local` plus a by-value param clippy rejects; recorded in the report).
- State-based sets are chained in the order the systems already ran
  (704.5f, 122.3, 704.5j, 704.5k, 704.5a) so 704.5a/704.5f joining the sets creates no schedule
  cycle and execution order is unchanged from round 3.
- `carry_outcome` counts an action as "performed" only when it resolves inside the state-based
  check (puts with objects, lose-the-game); `LoseLife` resolves in the Update resolution set, so
  counting it spun the SBA loop to its 64-pass guard without life dropping between passes.
- Tests: existing mill/legend/704.5a/704.5f tests unchanged word-for-word; round-3 plugin tests
  follow the new syntax; house-rule test plays two frames (lose-life resolves between checks).

### Touched outside the home area

- `src/game.rs`, `src/players/player_view.rs` (+ `still_in_the_game` lives query in
  `src/players/players.rs`, new `lose_the_game`/`lose_life` bodies in `mtds/player_view/`).
- `src/__basic__/{constants,components,structs}.rs`: `LEGEND` const and the answer-store types
  (`AnswerStore` component, `StoredAnswer`) live with the other root basic types.
- `src/constants.rs`: the SDK zone consts (`LIBRARY`, `GRAVEYARD`, ..., `OWNER`) live at the crate
  root (LELE019: used from `__comprehensive_rules__` and `src/` alike).
- `src/actions/choice.rs`: reads `LEGEND` from its new home.
- `crates/rule-engine/lele.toml`: exactly the two approved prelude entries.

### Heads-up for other branches

- `sdk::GameView`, `sdk::ViewSource`, `sdk::Adapter`, `sdk::MillInstruction`, `sdk::EventData`,
  `sdk::PlainEvent`, `PluginRules::replace_state_based` and the `Destination`/`ZoneKind` SDK enums
  are gone. Rules are systems returning `sdk::Outcome` / `Result<Outcome, sdk::Waiting>`; plugins
  replace/remove by CR number (`Rule("704.5j")` etc.) and `rules.add(f)` runs with the state-based
  checks.
- A system taking both `Game` and `Events` panics at schedule init (`Events` holds `&World`,
  whose read-all access conflicts with `Game`'s queries) — the same limit as the brief's tested
  snippets; the four converted rules each take only one of them.
- `Game` gained an `answers` query (`&AnswerStore`): apps using `Game` systems need the entity
  `register_resources` spawns, which `RulesPlugin` already does.
