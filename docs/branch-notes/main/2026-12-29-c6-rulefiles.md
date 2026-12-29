## 2026-12-29 (c6-rulefiles: attractions, merge over face-down, hidden agenda, sectors, two tests)

### Agreed with the user
- Epic c6 plan (`/home/uomocosa/.local/share/delta-orch/c6/plan.md`, job `rulefiles`): six
  independent `known bug:` tests, each green for the rule's reason. The brief
  (`/home/uomocosa/.local/share/delta-orch/c6/brief-rulefiles.md`) quotes the deciding CR
  sentences (603.2c, 701.51b/c, 729.2e/f, 702.106e, 704.5u, 702.158b, 702.65a/b).

### Changed
- `fix: attractions, merge over face-down, hidden agenda, sectors, two tests` (this commit):
  - attractions (603.2c, 701.51b/c): deleted `push_open_attraction_triggers` from
    `r701_51a_r701_51b_r701_51c_open_attraction.rs`; `r603_2_r603_6a` alone queues the opening
    move's triggers, so an enters trigger fires once per opening.
  - Deadbeat Attendant: fixture `pt!(2, 2)` → `pt!(1, 1)`
    (`crates/vocabulary/src/testing/cards/deadbeat_attendant.rs:7`); Scryfall confirms printed
    1/1, "Creature — Vampire Employee", "When this creature enters, open an Attraction."
  - merge (729.2e): `perform_merge` sets the permanent's `FaceDown` from its topmost component
    (`r729_2_merge.rs:168`), without counting as turned face up. 729.2f component flipping on
    turn face up/down stays a named difference in that file's `# Notes`.
  - hidden agenda (702.106e): `r104_1_game_ends` reveals every face-down conspiracy when the
    game is over (`r104_1_game_ends.rs:33`); `r800_4a_...` reveals a leaving player's first in
    its chain, before their objects leave (`r800_4a_...rs:48`). Reveal removes
    `FACE_DOWN_CONSPIRACY` and writes `Did<TurnFaceUp>` with cause `702.106e/reveal-conspiracy`,
    as `r116_2j` does for the special action. Registration calls the now chain-returning
    `r104_1_game_ends()` (`mtds/rules_plugin/settle_pipeline.rs`).
  - sectors (704.5u, 702.158b): `ask_for_sectors` writes only the first ask in CR order
    (`r704_5u_sector_designations.rs:219`). While an ask is open no SBA runs (117.5), so answers
    to simultaneous asks expired before `assign_the_chosen_sectors` read them and those
    creatures were re-asked; one at a time, each answer is assigned before the next ask.
  - aura swap test (702.65a/b, 701.12d): new `MockGame` setup `.attached(aura, host)`
    (`player_setup.rs:108`, spawned in `mtds/game_builder/spawn_battlefield.rs`) attaches the
    opponent-owned Arcanum Wings (controlled by P1) to P1's Grizzly Bears, so the refusal is
    only the same-owner exchange check (`r701_12d_exchange.rs:94`). The engine already refused;
    no engine change. One new test: conspiracies revealed when their player leaves
    (`tests/keywords/hidden_agenda.rs`).
  - removed the six `#[ignore = "known bug: …"]` lines; all six tests green, plus the other
    tests of every file changed (22 tests in the final filtered run).

### Touched outside the home area
- `crates/rule-engine/mtds/rules_plugin/settle_pipeline.rs`: call `r104_1_game_ends()` (it now
  returns a chain), forced by the compiler.
- `crates/rule-engine/src/testing/mock_game/player_setup.rs` and
  `crates/rule-engine/mtds/game_builder/spawn_battlefield.rs`: new `.attached(aura, host)`
  setup, needed to state an attached opponent-owned Aura (no legal play in the pool attaches
  one its controller does not own).
- `crates/vocabulary/src/keywords/r702_106a_r702_106b_hidden_agenda.rs`: `# Notes` now say
  702.106e is implemented in `r104_1`/`r800_4a`.

### Heads-up for other branches
- Reveal of a face-down conspiracy (702.106e) writes `Did<TurnFaceUp>` with cause
  `702.106e/reveal-conspiracy`; triggers reading `Did<TurnFaceUp>` see end-of-game and
  leaving-game reveals of conspiracy cards (not permanents).
- `r704_5u` now asks one creature at a time; several `Answered` messages of one SBA question
  family can expire while a later choice of the same family is still open (117.5 runs no SBA
  while a choice blocks) — the same latent shape exists in `r704_5j` (legend rule) with
  simultaneous choices for several players.
- `MockGame` setups can state an attached Aura with `.attached(aura, host)` (same player's
  battlefield lists, found by card name).
