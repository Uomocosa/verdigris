## 2027-01-01 (borrow-trial: 704.5a and 704.5f read the game through a borrow)

### Agreed with the user
- `Game` borrows the engine; a rule keeps `game: &Game` and runs once. Built-in rules read the world; a WASM guest asks the host with `read(question)`, at most 100 reads per call.
- `game.each(PLAYER).with(|player| ..)`; the closure value is named after what it is.
- Built-in 704.5f got about 1.6x slower (3.2 to 5.2 ms at 5,000 creatures, 2027-01-01): accepted, not fixed.
- Only noted, not fixed: a missing toughness reads as `i32::MAX`; `active_player()` and `each` drop a read error without logging it.

### Changed
- This commit: 704.5a and 704.5f in the new form, `magic_engine::{Each, Object, traits::engine_reads::EngineReads, traits::enumerable::Enumerable}`, the host function `read`.

### Touched outside the home area
- `crates/plugin` (the guest's `read`), `crates/rule-engine` (host side), `plugins/magic/engine` (`Game` has a lifetime; other crates read it).

### Heads-up for other branches
- `Game` is `Game<'reads>`. It still carries the copy for the rules not moved yet.
