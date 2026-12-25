## 2026-12-25 (championed: CHAMPIONED definition, pair-scoped)

### Agreed with the user

- Decision D4 of plan-b5: `CHAMPIONED` is pair-scoped ("championed with this creature"); the general 702.72c case (a third permanent watching another's champion exile) is a `# Notes` entry in the definition file, quoting the CR words it misses.
- Mistbind Clique itself is a later job; no card for it was added.

### Changed

- `crates/vocabulary/src/definitions/championed.rs` (new): `pub const CHAMPIONED: Definition<MoveToZone>` ("702.72c/championed"), default `put_into(EXILE) & this_way()`; registered in `definitions/mod.rs`, `lib.rs` and `constants.rs` (`DEFINITIONS`).
- `crates/vocabulary/src/logic/condition.rs:188`: `has_this_way` sees through `Defines(named)` via the named default, so a trigger on `CHAMPIONED` joins its pair.
- `crates/rule-engine/mtds/characteristics/with_keyword_abilities.rs:33,62`: pairless referring abilities (numbered before the keyword that opens a pair, keyword abilities being appended after printed ones) join the first pair opened on the object.
- `crates/rule-engine/__rules__/r607_2a_linked_abilities.rs:539,553`: inline test card `Test Championed Faerie Watcher` (`champion(creature() & subtype(FAERIE))` + `whenever((creature() & subtype(FAERIE)).provided(CHAMPIONED), gain 1 life)`) and one test: own champion exile triggers it (life 20→21), a Journey to Nowhere exile of a Faerie does not. The r607 `# Notes` numbering bullet is updated for the second pass.
- `crates/vocabulary/src/keywords/r702_72a_r702_72b_r702_72c_champion.rs`: the "702.72c not modelled" note is replaced by a pointer to `CHAMPIONED`.

### Touched outside the home area

- `crates/vocabulary/src/logic/condition.rs` (`has_this_way`), `crates/rule-engine/mtds/characteristics/with_keyword_abilities.rs` (pair numbering) and `crates/vocabulary/src/constants.rs` (registry): shared vocabulary/rule-engine paths. No existing type or signature changed; `CHAMPIONED` is additive.
- No new detector file: the existing leaves-the-battlefield detector (`r603_6c_r700_4_leaves_the_battlefield`) already pushes battlefield sources for from-battlefield moves, which is where a champion exile always comes from; adding a push in `r603_2`'s exile branch double-triggered.

### Heads-up for other branches

- Card text can now say `whenever(<subject>.provided(CHAMPIONED), ..)`; it triggers (on the stack, 603.2) only when the watching permanent's own champion ability exiled the subject.
- Pair numbering changed for pairless referrers: they now join the first opened pair instead of none. Multi-pair objects can still join the wrong pair (recorded in the r607 Notes).
- `just test`: Summary [  71.396s] 3164 tests run: 3164 passed, 58 skipped. `just fmt`, `just lint`, `just clippy` and check-quotes all pass.
