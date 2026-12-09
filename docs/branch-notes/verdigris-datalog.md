# verdigris-datalog

## 2026-12-09

### Agreed with the user
- Job J1 (approved proposal F1/F2/F3) adds the user-named `job_select()`, `level_up(cost)` and
  `fortify(cost)` keywords. The three constants follow the existing id pattern: `LEVEL` beside
  `TIME`/`FADE` (`crates/vocabulary/src/constants.rs:69-73`), `FORTIFICATION` beside `EQUIPMENT`
  (`:111`), `HERO` beside `HUMAN` (`:116`). `205.3g/fortification` and `205.3m/hero` were confirmed
  in `docs/MagicCompRules-20250919.txt:1424` and `:1434`.
- No new building block: the colorless Hero token is `cards::token([]).creature(pt!(1, 1)).subtype(HERO)`
  (`crates/vocabulary/src/card_text/cards.rs:24`); the cost keywords use `Keyword::from_params`
  (`crates/vocabulary/src/logic/keyword.rs:33`) and `activated(..).only_as_a_sorcery()` like
  equip/outlast. `[]` inferred `[terms::Color; 0]` without a type annotation.
- VRDG003 requires exactly the file stem's rule id in the leading doc paragraph
  (`crates/verdigris-lint/mtds/rule_doc_text/doc_problems.rs:91-103`), so 702.87b/c and 702.67b/c
  are quoted verbatim under `# See also` and the engine gaps under `# Notes`. No lint config change.
- No test card: Warrior's Sword needs 205.1b type-adding, Student of Warfare needs 711 level
  symbols/layer 7b base P/T, and Darksteel Garrison needs a `fortified()` filter plus a tap trigger.
  `crates/vocabulary/lele.toml:145-148` excludes `src/keywords` from tests, so no partial fixture.

### Changed
- `feat(keywords): job select, level up, fortify (702.182, 702.87, 702.67)` (this commit; hash in
  `report-J1.md`): three new files in `crates/vocabulary/src/keywords/`, exported in
  `keywords/mod.rs`, `card_text/keywords.rs` and `card_text/mod.rs`; constants re-exported in
  `lib.rs`. `prelude.rs` untouched — its glob re-exports (`prelude.rs:4-5`) already cover both.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1897 passed, 31 skipped). No new
  lint exemption in the banner.

### Touched outside the home area
- `crates/vocabulary/src/card_text/keywords.rs`, `card_text/mod.rs`, `keywords/mod.rs`,
  `constants.rs`, `lib.rs` — shared vocabulary: additive export/constant lines only, the same set
  the outlast commit (07683c55) touched for a new keyword. No existing definition changed.
- No `lele.toml`, justfile, hook or other crate touched.

### Heads-up for other branches
- Three pending scenario tests, all waiting on blocks outside this job:
  1. `job_select_creates_a_hero_and_attaches_the_equipment` beside
     `living_weapon_creates_a_germ_and_attaches_the_equipment`
     (`crates/rule-engine/__rules__/r701_3_attach.rs:86`) and
     `for_mirrodin_creates_a_rebel_and_attaches_the_equipment` (`:104`); needs a FIN job-select
     Equipment fixture (Warrior's Sword also needs 205.1b "is a Warrior in addition to its other types").
  2. `level_up_puts_a_level_counter_only_as_a_sorcery` beside
     `outlast_pays_cost_taps_and_puts_a_plus_one_plus_one_counter_on_resolution`
     (`crates/rule-engine/__rules__/r602_2_activate_ability.rs:882`, `:907`); needs 711 level symbols
     (layer 7b base P/T) for Student of Warfare.
  3. `fortify_attaches_to_a_land_you_control` in `r701_3_attach.rs`, mirroring
     `equip_cannot_target_an_opponents_creature`
     (`crates/rule-engine/__rules__/r602_2_activate_ability.rs:859`); needs `fortified()` and a tap
     trigger for Darksteel Garrison.
- CR gaps recorded in the keyword files: 301.6's land-only restriction is not checked
  (`r701_3_attach.rs:39-52`), 702.67c's second fortify instance is not reachable
  (`r602_2_activate_ability.rs:129`), and 702.87b's level symbols (711) are not implemented.
