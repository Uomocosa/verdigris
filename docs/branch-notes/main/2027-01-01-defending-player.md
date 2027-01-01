## 2027-01-01 (defending-player: one word)

### Agreed with the user
- `DEFENDING_PLAYER` is its own type; `DEFENDING_PLAYER_STATE` is gone.

### Changed
- This commit: `logic::DefendingPlayer` (derefs to the `ArgRef`, turns into the state for `becomes`); `Players::other_than` takes anything that turns into an `ArgRef`. Skill `verdigris-convert-rule` shows the forms of M2.

### Touched outside the home area
- `crates/rule-engine` prelude, the WASM test guest.

### Heads-up for other branches
- Card text does not change.
