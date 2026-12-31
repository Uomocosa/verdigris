## 2026-12-31 (browser-battles part 1: Battle trait, recorded actions, shared bodies)

### Agreed with the user

- Battles are written once as generic `Battle` bodies under the rule engine's `testing` feature; the old rule test keeps its name and place and calls the body with `MockGame`. `BrowserBattle` in `crates/ui` (part 2) will call the same bodies.
- The brief's `DerefMut<Target = MockGame>` bound cannot be implemented for `MockGame` itself: an identity `DerefMut` makes auto-deref loop (E0055, seen in clippy). The trait therefore has no super-trait bound and instead requires `as_mock_game`/`as_mock_game_mut`; battle bodies read through those. `BrowserBattle` will implement them from its held `MockGame`. Recorded for the user to confirm or change.

### Changed

- `testing::traits::battle::Battle` with `new`, `new_on_turn` (the builder-turn tests need it; `new` is turn 1 PrecombatMain), `play`, `as_mock_game`, `as_mock_game_mut`; `impl Battle for MockGame` in `mock_game.rs`.
- `MockGame` records every `act` (player + concrete `Action`, including what `pass_to` expands to) in `recorded_actions`; `take_recorded_actions()` drains it. Recording lives in `mtds/mock_game/act.rs`, the field in `mock_game.rs`, init in `spawn_game.rs`.
- Eleven existing tests moved to `src/testing/battles/<name>.rs` as generic bodies; their rule-file tests now delegate (alias import inside the test fn). Bodies keep their asserts; mechanical changes only: `G::new`/`G::new_on_turn`, reads through `as_mock_game*`, `rounds += 1` became saturating, the jump `run_system_once(...).unwrap()` became an `is_ok` assert.
- New battle `duel` (generic body + `test_usage`): Lightning Bolt to the player, Colossal Dreadmaw + Grizzly Bears attack, two Bears block the Dreadmaw, divided trample damage 2+2+2 to the player, unblocked Bear, P2 loses turn 1.
- Lint exceptions in `crates/rule-engine/lele.toml` (see report): two narrow `no_allow_attributes` exemptions for `src/testing/mod.rs`.

### Touched outside the home area

- `crates/rule-engine/lele.toml`: the two exemptions above.
- Rule test modules in eight `__comprehensive_rules__` files: delegating tests, two now-unused local consts removed in `r509_1i_...`, unused imports dropped in `r510_1_...`, `r613_1...`, `r704_5h...`.
- `MockGame` gains a field and `take_recorded_actions`; other crates reading `MockGame` see only the additive field/method.

### Heads-up for other branches

- The `wasm` epic works in `crates/rule-engine`: this change is additive there (recording in `act.rs`, a field, the new `testing/battles` and `testing/__traits__` folders, delegating tests). Merge conflicts are most likely in `mock_game.rs`/`testing/mod.rs`.
- Part 2 (BrowserBattle, videos, Commander game) follows in the same job.
