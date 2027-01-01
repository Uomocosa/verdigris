## 2027-01-01 (asking-all: every rule asks the engine)

### Agreed with the user
- The M1 trial goes on; the built-in 704.5f slowdown is accepted.

### Changed
- This commit: `Game` is no longer a copy (`step`, `answers`, `rule_id` and the borrow). 704.5c and 704.5i use `each(..).with(..)`. A built-in rule refused a filter logs an error naming it.

### Touched outside the home area
- `crates/rule-engine`: `GameSnapshot::fill` is `sent_game`; built-in, step and WASM rules all read through the borrow.

### Heads-up for other branches
- Gone: `Permanent`, `Game::{players, permanents, active_player, priority_holder, each_player, player_of, players_in_apnap_order}`. A test without an engine uses `magic_engine::FixedReads`.
