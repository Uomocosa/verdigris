## 2026-12-21 (hauntspell: 702.55a second sentence)

### Agreed with the user

- J09-D of `report-recheck-J09.md`: haunt on an instant or sorcery spell. One
  keyword `haunt()` gives the permanent's trigger and the spell's trigger; the
  `HAUNTING` link and the exile trigger gate are unchanged. "During its
  resolution" is only the move 608.2n makes.

### Changed

- this commit (feat(rules): haunt on a spell 702.55a):
  `crates/vocabulary/src/definitions/put_into_graveyard_during_resolution.rs` —
  `PUT_INTO_GRAVEYARD_DURING_RESOLUTION`, a stack-to-graveyard `MoveToZone`
  caused by resolution (`608.2/resolve`); countered spells (701.6a) and spells
  with illegal targets (608.2b) move under other causes and never match.
- `crates/vocabulary/src/keywords/r702_55a_r702_55b_r702_55c_haunt.rs`: a second
  trigger on that definition, same exile-it-haunting-target-creature effect and
  `HAUNTING` link as the permanent form.
- `crates/rule-engine/__rules__/r603_6_spell_put_into_graveyard.rs` (603.6):
  reads `Did<MoveToZone>` for stack-to-graveyard moves caused by resolution and
  `push_provided`s battlefield sources plus the old spell object, so the spell's
  own trigger is checked with its last-known characteristics (400.7e).
  Registered in `__rules__/mod.rs` and `settle_pipeline.rs`.
- Test card Cry of Contrition (`{B}` Sorcery, Scryfall oracle text: target
  player discards a card; haunt; when the creature it haunts dies, target
  player discards a card) in vocabulary and the rule-engine fixture, plus the
  registries. Three `MockGame` scenarios in the new detector file: the full
  story, a countered Cry, and no creature to haunt.

### Touched outside the home area

- Shared registries only (`definitions/mod.rs`, vocabulary `lib.rs`, testing
  lists in both crates, settle pipeline): lines added only. No file of the
  parallel `modes1` job was edited.

### Heads-up for other branches

- Cipher (702.99) still reuses the same choice-in-resolution shape this job
  avoided: encoding is a `may` choice while the spell resolves, before 608.2n,
  not a trigger on the graveyard move, so it cannot reuse this detector.
- A spell exiled instead of put into a graveyard (rebound, a replacement
  effect) produces no such move and no trigger; a copy is despawned by 608.2n
  with no move at all, so nothing haunts. No pool card copies a spell, so the
  copy case has no test.
