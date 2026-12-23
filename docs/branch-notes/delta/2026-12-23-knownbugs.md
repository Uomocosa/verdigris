## 2026-12-23 (knownbugs: four bugs from the milestone 10 review recorded as known bugs)

### Agreed with the user

- Orchestrator brief `brief-knownbugs.md`: record the review's must-fix 1 to 3 and record item 4 as
  ignored tests with `# Notes`; fix none of them. Brief: no production code change.
- Follow-up correction (orchestrator): the attraction tests used two made-up cards (`Artifact Watcher`,
  `Open Watcher`), against AGENTS.md rules 8 and 9. Replaced by one test with the real card
  Fateful Discovery; the second test was deleted (same bug, its symptom is named in the note).

### Changed

- Uncommitted. rule-engine `__rules__` (tests and `# Notes` only, plus the new card's registration):
  - `r119_4_r119_8_pay_life.rs`: `# Notes` gains the difference (`has_mana_source` skip, 601.2b / 107.4f);
    ignored test `a_player_with_only_an_untapped_land_pays_life_for_gut_shot`.
  - `r704_5u_sector_designations.rs`: `# Notes` gains the re-ask difference (702.158b, 704.5u); ignored test
    `two_creatures_per_player_are_each_asked_once`.
  - `r701_51a_r701_51b_r701_51c_open_attraction.rs`: `# Notes` corrected (the old sentence said `r603_2`
    queues only other moves' triggers; it queues the opening's ENTER triggers too) and the known bug names
    the duplicate; ignored test `an_artifact_enter_trigger_fires_once_when_an_attraction_opens`, using
    Fateful Discovery (`{3}{U}{U}` enchantment, "Whenever an artifact you control enters, draw a card.",
    Scryfall 2026-12-23); ignored test `deadbeat_attendant_has_its_printed_1_1`.
- New real card Fateful Discovery: `vocabulary/src/testing/cards/fateful_discovery.rs` and
  `rule-engine/src/testing/__fixtures__/cards/fateful_discovery.rs`, registered in both `mod.rs`, both
  `all_cards.rs`, and the explicit `pub use` lists in `rule-engine/src/testing/mod.rs` and
  `__fixtures__/mod.rs`.
- Proof without the ignore: `an_artifact_enter_trigger...` fails with a pending `Pick` choice
  (`ChoiceId("603.3b")`, two entities, count 2, ordered), so one permanent queued two triggers; the
  probe was removed. `deadbeat_attendant_has_its_printed_1_1` fails with `2/2` vs `1/1`.
- No production code, no fixture change (`deadbeat_attendant.rs` stays 2/2).

### Touched outside the home area

- `crates/vocabulary/src/testing/cards/` (new card file, `mod.rs`, `all_cards.rs`) and
  `crates/rule-engine/src/testing/` (fixture card, registrations). Test-only data.

### Heads-up for other branches

- Fateful Discovery is now in the test pool; it is the artifact-enter trigger fixture for the attraction bug.
- When the Phyrexian, sector or attraction fixes land, lift the matching `#[ignore]` in the same commit.
