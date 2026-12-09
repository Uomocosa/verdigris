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

## 2026-12-09

### Agreed with the user
- Job J2 (approved proposal B2) adds the user-named `dethrone()` keyword for Marchesa's Emissary.
  The life check is written with `&` in the trigger definition, not `.if_(..)`, because it is part of
  the 603.2 trigger event, checked when attackers are declared (508.1a/508.3a), and not an
  intervening "if" (603.4). "Most life or tied" is `!life().is(greater_than(..)).of(a(PLAYER))`:
  no player has more life than the attacked player, which works for 2+ players.
- The proposal's `ATTACKED_PLAYER = Arg(Attack::PLAYER)` pointer was contradicted by the code:
  `r508_1a_declare_attackers.rs:57-60` writes `player: action.player`, the attacking player. The new
  const keeps the approved name but resolves `DefendingPlayerOf(Attack::ATTACKER)`
  (`terms/arg_ref.rs:42-46`), which reads the 506.2 defending player. The trace that named this is
  saved at `.local-run/orchestrator/2026-12-09-propose-next-keywords/J2-trace2.log:67`.
- A player quantity as a comparison threshold is the one new building block:
  `ComparisonThreshold::PlayerQuantity` and `Comparison::PlayerQuantity`, mirroring
  `Characteristic` in every match (card-text builders, `holds_against`, `negated_cmp_op`,
  `operator`, `substitute_this` and the Datalog `Untranslatable` arms). No new definition; the
  trigger still uses `ATTACK`.
- `ROGUE` (`205.3m/rogue`) was added to `constants.rs` beside `REBEL` so the fixture's type line
  matches the printed "Human Rogue"; `crates/vocabulary/src/prelude.rs:19-21` exports the new role
  beside `BLOCKED_CREATURE`. No `lele.toml`, lint config or justfile change.

### Changed
- `feat(keywords): dethrone (702.105) + player quantity threshold` (this commit; hash in
  `report-J2.md`): new keyword file, two test cards plus their mod/all-cards/testing exports, the
  new threshold variant and role, the engine's relative player-value evaluation, and the
  `Untranslatable` Datalog arms. Red first:
  `dethrone_puts_a_counter_only_when_attacking_the_player_with_most_life` failed with a trigger
  where none was expected, then passed after the role and evaluator edits.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1901 passed, 31 skipped). Lint
  needed one structural fix: LELECORE009 moved `Comparison::substitute_this` from an inline branch
  to `vocabulary/mtds/comparison/substitute_this.rs`, behind the existing atomic-delegate shell.
  No `#[allow(clippy::…])` added; clippy's `too_many_lines` was met by compacting trace logging,
  not by weakening a lint.

### Touched outside the home area
- Shared vocabulary: `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`, `prelude.rs`,
  `constants.rs`, `terms/arg_ref.rs`, `logic/comparison.rs`, `logic/comparison_threshold.rs`,
  `card_text/conditions.rs`, `mtds/comparison/*`, `testing/cards/*`, `testing/mod.rs`. All additive
  or mirror-an-existing-arm changes; no existing definition changed.
- Rule engine (owned by `verdigris-rule-engine`, outside this branch's home area):
  `mtds/rules/eval_player_value.rs`, `mtds/rules/eval_with_proposal.rs` (one call site passes the
  event), `src/rules/rules.rs` (one shell signature gains the event), the three `Untranslatable`
  arms in `mtds/datalog_legality/`, the attack-trigger rule file's new test, and the Marchesa
  fixture registration. The rule-engine branch should review these when merging.

### Heads-up for other branches
- `ATTACKED_PLAYER` resolves through the 506.2 `DefendingPlayer` component because the engine's
  `Attack::player` is the attacking player. Any future planeswalker/battle attack support must give
  the trigger a way to tell "attacks a player" from "attacks a planeswalker/battle": the keyword
  file's `# Notes` quotes the Gatherer ruling that dethrone does not trigger in those cases.
- Triggers are checked by `rules::Rules::eval_for_trigger` (`src/rules/rules.rs:192`) through
  `eval_with_proposal`, not by Datalog; the new `Comparison::PlayerQuantity` arm in the legality
  translators returns `Untranslatable` like `Characteristic` does, which only affects legality
  queries, not this trigger.
- The new threshold is general: "player with the most life" cards, cross-player quantity
  comparisons (for example cards in hand vs. another player) and power-vs-life comparisons can now
  be written without another syntax change.
