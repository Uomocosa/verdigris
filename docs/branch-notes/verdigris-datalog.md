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

## 2026-12-09

### Agreed with the user
- Job J3 implements the approved plan with the orchestrator's corrections: card text reads like
  Oracle text (`YOU.may_have(enters_with(...)).otherwise(...)`), no `ArgRef::NewObjectIn` in a
  keyword body; the closure handle is the existing `events::MoveToZoneRoles`.
- Gore-House Chainwalker replaces Rakdos Cackler (hybrid mana cannot be represented); both cards
  live in the shared fixture folders. `BERSERKER` is not a `SubtypeId` in this crate, so
  Zhur-Taa Goblin's type line is `GOBLIN` only — recorded as a difference in the report.
- The `counters` Datalog relation and `PlayerValue` translation are in scope; the fixed-comparison
  mapping is shared by characteristic and counter conditions (no duplicated match).
- 702.136b (multiple instances of riot) is not modelled; the gap is quoted in riot's `# Notes`.
- The third run of the unleash test failed with `WrongTiming` plus the expected restriction; the
  orchestrator confirmed the fix was `game.play([p1.pass_priority()])` after `pass_to(DeclareBlockers)`
  before the rejected `game.act`, with no change to the assertion.

### Changed
- `feat(keywords): riot (702.136) and unleash (702.98) — optional enters-with (614.12a)` (this
  commit; hash in `report-J3.md`): two keywords, optional entering modification + builder, the
  614.12a branch expansion in the replacement pipeline, live counter facts in Datalog, and two
  real test cards. Red first: the riot tests panicked because the single replacement was
  auto-applied; the unleash block failed with `NotPerformable` before the `PlayerValue` translation.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1908 passed, 31 skipped). Lint
  fixes were structural only: moved the counters projection to `DatalogLegality::counter_facts`,
  removed a `terms/` test (`no_tests` folder) into `mtds/you/may_have.rs`, and dropped comments
  VRDG007/LELECORE015 rejected. No `#[allow(clippy::…])`, no `lele.toml` change.

### Touched outside the home area
- Shared vocabulary: `terms/optional_entering.rs` (new), `terms/entering_modification.rs`,
  `terms/mod.rs`, `logic/you.rs`, `mtds/you/*`, `events/move_to_zone.rs`, `events/mod.rs`,
  `mtds/move_to_zone/*`, `mtds/mod.rs`, the two keyword files and all keyword/card-text exports,
  plus the two new testing cards and their registration. All additive; no existing behaviour
  changed except `MoveToZone::modified` gaining the two new variants.
- Rule engine: `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs` (choice expansion + two
  tests) and `__rules__/r509_1a_declare_blockers.rs` (unleash test) are owned by
  `verdigris-rule-engine`; the legality paths (`src/legality/datalog_legality.rs`,
  `mtds/datalog_legality/*`) are this branch's home area. The rule-engine branch should review the
  two rule-file edits when merging.

### Heads-up for other branches
- `You::may_have(replacement)` returns `terms::OptionalEntering`; `.otherwise(closure)` supplies
  the "if you don't" follow-up on `events::MoveToZoneRoles::new_object()`. The pipeline expands
  `EnteringModification::Optional` into accept and `Declined` branches before the 616.1 choice,
  so any other optional entering keyword can use the same shape.
- Datalog now projects `counters(Entity, CounterId, Count)` for every visible entity and translates
  `Condition::PlayerValue` with fixed comparisons; `DatalogLegality::comparison_operator` is the
  shared mapping. Non-counter player values (life, cards in hand) remain untranslatable there.
- `keywords::unleash::CANT_BLOCK` is a rule restriction id; the block veto reads the live counter
  set, so a counter from any source makes the creature unable to block.
- 702.136b multiple riot instances are still not distinguishable: `replacements` keeps one change
  per source and `ReplacementInstance` has no ability index. Fixing it touches `May.applied`,
  `ReplacedAttempt` and `PendingReplacement`.

## 2026-12-09

### Agreed with the user
- Job J4: 702.110b is its own CR term, so `EXPLOIT` is a named definition (RATIONALE #15), not
  `ENTER & ...`. The orchestrator confirmed the identity choice (`Sacrifice::source` plus the
  608.2 resolution cause, not a new per-ability cause) and the Oracle-shaped keyword body
  `YOU.may(YOU.sacrifice(1, creature()))` with a new first-person `You::sacrifice` verb.
- The butcher test's last assertion was wrong, not the engine: a cast card is a new object on the
  battlefield (400.7), so the test re-looks-up the entered permanent (orchestrator confirmation).
- Silumgar Butcher prints both printed subtypes now (`ZOMBIE`, `DJINN`); `DJINN` is a new
  `SubtypeId("205.3m/djinn")` in the shared vocabulary.

### Changed
- `fix(rule-engine): keep the sacrifice cause when the player chooses (701.21a)` (`865de360`):
  the asked path now reads `cause` from the `CandidateCheck::Sacrifice` in the pick; red assert
  added to `the_targeted_player_chooses_which_creature_to_sacrifice` first.
- `feat(keywords): exploit (702.110) + EXPLOIT definition` (this commit; hash in `report-J4.md`):
  exploit keyword + definition + rule registry, `Sacrifice`/`SacrificeRequest` gain `source` (113.7)
  threaded through the ask paths and performer, a `Did<Sacrifice>` trigger detector in
  `r701_21a_sacrifice` (603.2), Silumgar Butcher in both fixture registries, and a red-first
  scenario test (accept/pick Bears shrinks an opponent's Watchwolf; decline does nothing).
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1909 passed, 31 skipped).
  Two shape assertions were updated for the new data: `event_args_tests::sacrifice_args_are_bound`
  and `mtds/rules_plugin/resolution_pipeline.rs` (75 -> 76 systems). No `#[allow(clippy::…])`,
  no `lele.toml` change.

### Touched outside the home area
- Shared vocabulary: `events/sacrifice.rs` + `events/sacrifice_request.rs` (new `source` arg/field),
  `logic/you.rs` (`sacrifice` verb), `card_text/{keywords,mod}.rs`, `constants.rs` (`DJINN`),
  `definitions/{exploit.rs,mod.rs}`, `keywords/{r702_110a_exploit.rs,mod.rs}`, `lib.rs`,
  and the two new testing cards with their registrations. The `Sacrifice` API change reaches every
  constructor in the rule engine (effect performer, legality helpers/tests) — those are updated.
- Rule engine: `__rules__/r701_21a_sacrifice.rs` and `src/keywords/mod.rs` are owned by
  `verdigris-rule-engine`; the legality paths (`__legality_rules__/`, `mtds/datalog_legality/`) and
  `mtds/rules_plugin/resolution_pipeline.rs` are this branch's home area. The rule-engine branch
  should review the rule-file renumbering of the pipeline count when merging.

### Heads-up for other branches
- `Sacrifice` now carries `#[arg] source: Entity` and `SacrificeRequest` carries `source`; any other
  branch constructing these events must supply it (113.7: the source of the ability or spell).
- `EXPLOIT` is registered in `DEFINITIONS` with id `702.110b/exploit`; its default reads the
  sacrifice's `SOURCE` and `CausedBy(RESOLUTION_CAUSE)`. The detector adds `sacrifice.source` to the
  trigger sources so a creature that exploits itself is still seen (603.10a look back).
- `YOU.sacrifice(count, filter)` is the first-person verb for "you sacrifice"; bare `sacrifice`
  has no subject and announces no request.
- No CR difference recorded: 702.110a/b, 701.21a, 603.5/608.2d and 603.10a are covered by the
  keyword, definition, detector and test.

## 2026-12-09

### Agreed with the user
- Job J2b: a declared `Attack` names the attacked player in `player` (508.1b, 508.3a); mobilize's
  tokens attack that player (508.4). The orchestrator accepted the 508.1a legality probe keeping
  the declaring player in `player` as a documented stopgap: a separate attacked-player argument is
  the clean alternative, rejected for size (~40 literals in ~20 files). A trace showed the event
  pipeline re-checks that restriction on `Attempt<Attack>`, so the stopgap is stage-dependent:
  `Attempt`/`Resolve` keep the declaring player and `Did` (what triggers read) names the defender.
- No per-attacker target yet: 802.2/802.3 multiple defenders and planeswalker/battle attacks are
  recorded in `# Notes`, not implemented. There is no real game path to declare attackers without
  a defending player (506.2 marks the sole opponent at beginning of combat; 507.1 asks in
  multiplayer), so no `WrongTiming` rejection branch or test for that state was added; the marker
  lookup mirrors `mtds/rules/resolve.rs:15-21`.

### Changed
- `fix(attack): the declared attack names the attacked player (508.1b); mobilize attacks the defender (508.4)`
  (this commit): `r508_1k` resolves the `DefendingPlayer` marker into `Did<Attack>::player` and
  `cards::Attacking`; red-first asserts in `r508_1k` and the mobilize test pin the attacked player.
  `r508_1a` keeps the declaring player in `Attempt`/`Resolve`: a trace showed the pipeline
  re-checks 508.1a's `NOT_CONTROLLED` restriction on that event, which reads `player` as the
  attacker's controller (`J2b-trace-attack.log:15-16`).
- `refactor(vocabulary): ATTACKED_PLAYER is the attack event's player (702.105a, 702.181a)` (next
  commit): `ATTACKED_PLAYER` drops the `DefendingPlayerOf(ATTACKER)` indirection; docs on dethrone,
  mobilize, `attacking`, `BecomeAttacking` and the `resolve` test state the new meaning.
- Both new asserts failed before the fix (p1 where p2 was expected) and pass after it; dethrone
  and the legality/translation tests are the guard that the probe did not change.

### Touched outside the home area
- Shared vocabulary: `events/attack.rs`, `terms/arg_ref.rs`, `terms/attacking.rs`,
  `terms/effect_kind.rs`, `keywords/r702_105a_dethrone.rs`, `keywords/r702_181a_mobilize.rs`
  (docs/notes and one const value; no new public name).
- Rule-engine branch's files: `__rules__/r508_1a_declare_attackers.rs`, `__rules__/r508_1k_becomes_attacking.rs`,
  `__rules__/r603_7_delayed_triggered_abilities.rs`, `mtds/rules/resolve.rs`; the legality path
  `__legality_rules__/r508_1a_declare_attackers.rs` is this branch's home area.

### Heads-up for other branches
- `events::Attack::player` now means the attacked player in every declared event (508.1b/508.3a);
  the 508.1a legality probe still builds it with the declaring player. Any branch reading
  `Attack::PLAYER` from a trigger gets the defender.
- `cards::Attacking(player)`, `BecomeAttacking.player` and `ATTACKED_PLAYER` all mean the attacked
  player. Other clones should grep `Attack::PLAYER` / `cards::Attacking` before merging.

## 2026-12-09

### Agreed with the user
- Job J2c removes J2b's stage-dependent stopgap: `Attack::PLAYER` is the attacked player on
  `Attempt`, `Resolve` and `Did`. 508.1a's control check no longer reads a player argument of the
  event: 506.2 makes the active player the attacking player, so the restriction asks whether the
  attacker is controlled by the active player (`active_player(Attack::ATTACKER.controller())`).
- The orchestrator's two hypotheses were tested: the viewer is passed separately to legality but
  there is no viewer `ArgRef`, so the check uses the existing `Condition::ActivePlayer` and the
  Datalog `controller`/`active` facts. Both translation paths (production `translate_condition`
  and the vocabulary `ToDatalog` oracle) were extended by one small branch so they agree with the
  Rust evaluator. No third event argument was added.
- 802.2/802.3 multiple defenders and planeswalker/battle attack targets remain unmodelled and are
  still recorded in `# Notes`.

### Changed
- `refactor(attack): the attack event names the attacked player at every stage (508.1a, 508.1b)`
  (this commit): `__legality_rules__/r508_1a` now forbids an attacker not controlled by the active
  player; `r508_1a` writes the `DefendingPlayer` marker into `Attempt<Attack>::player`;
  `r508_1k` copies `Resolve<Attack>` to `Did<Attack>` unchanged instead of resolving the marker
  again. The `# Notes` on `events/attack.rs`, `terms/arg_ref.rs` and both rule files no longer
  describe a dual role.
- One translation branch each in `mtds/datalog_legality/translate_condition.rs` (joins
  `controller(C, H), active(H)`) and `vocabulary/mtds/condition/supported.rs` (a `holds` rule bound
  by `candidate`), plus the matching oracle expectation and a focused translation test. Existing
  508.1a tests, including the p1-attacks-with-p2's-creature case and both translation oracles,
  stayed green unchanged in behaviour.
- The fast suite found one test encoding the old dual role: `legality::tests::test_usage_attack`
  expected `Illegal(NOT_CONTROLLED)` only because the event's player was changed to the other
  player. It now probes the attacked player (`other`) and expects `Legal` for the active player's
  Bears, and uses an opponent-controlled Bear for the `NOT_CONTROLLED` case. Evidence:
  `.local-run/orchestrator/2026-12-09-propose-next-keywords/J2c-trace.log`.
- Orchestrator review follow-up (this commit): `refactor(datalog): split the active-player-of-controller
  translation out (no rustfmt skip)`. Both dispatch functions were restored to rustfmt formatting
  (keeping the pre-existing `#[rustfmt::skip]` on their local closure bindings); the added arms now
  delegate to `Condition::supported_active_player_of_controller`,
  `Condition::supported_points_to_controller_of`, `DatalogLegality::translate_active_player_of_controller`
  and `DatalogLegality::translate_zone_is` (the latter moved to get under clippy's `too_many_lines`),
  each with a `test_usage`. Dethrone's doc now says `Attack::PLAYER` is the attacked player at every
  stage. No `#[allow(clippy::…])` was added.

### Touched outside the home area
- Shared vocabulary: `events/attack.rs`, `terms/arg_ref.rs`,
  `keywords/r702_105a_dethrone.rs` (docs), `mtds/condition/supported.rs`,
  `mtds/condition/supported_active_player_of_controller.rs`,
  `mtds/condition/supported_points_to_controller_of.rs`, `src/logic/condition.rs` and
  `mtds/condition/mod.rs` (new atomic delegates).
- Rule-engine branch's files: `__rules__/r508_1a_declare_attackers.rs` and
  `__rules__/r508_1k_becomes_attacking.rs`. The legality path
  `__legality_rules__/r508_1a_declare_attackers.rs`, `mtds/datalog_legality/translate_condition.rs`
  and `mtds/datalog_legality/legality.rs` (test only) are this branch's home area.

### Heads-up for other branches
- `events::Attack::player` now means the attacked player at **every** stage, with no probe
  exception. Legality probing (`validate_attackers`, `legal_actions`) still builds a transient
  `Attack` with the acting player, but no 508.1a condition reads that field any more; those probe
  values are not emitted game events.
- Restrictions/replacements on `attack()` that use the `PLAYER` role (`.by(..)` / `.except_by(..)`)
  now read the attacked player at declaration time, including "can't attack you" cards.
- `ATTACKED_PLAYER`, `cards::Attacking(player)` and `BecomeAttacking.player` keep the attacked-player
  meaning. Other clones should grep `Attack::PLAYER` / `cards::Attacking` before merging.

## 2026-12-09

Job J5a, plan-J5.md §D6 commits 1–3 (past events for any definition + bloodthirst 702.54a).

### Agreed with the user
- Orchestrator decisions: `happened(trigger).at(role)`, names `ProvidedEvent`,
  `EventPattern::Provided`, `Replacement::if_`. `EventPattern::Never` is kept: a step moment CAN
  reach `From<TypedTrigger<E>>` (`card_text::turns::the_next` and `BeginningOf::of` both return
  `TypedTrigger<NoRoles>`), so a fallback variant is needed for `happened(beginning_of(..))`.
- `replacements()` now evaluates `when` with `EventWithSource { event, source }`, found before the
  check; `YOU`/`OPPONENT` in a replacement condition mean the source's controller (CR 109.5).
  All four existing replacement tests stayed green (`just tp verdigris-rule-engine replacements`).
- 702.54b (Bloodthirst X) is out of scope and recorded in the keyword's `# Notes`.

### Changed
- `034445d6 feat(vocabulary): a past event pattern for any definition` — `ProvidedEvent` +
  `EventPattern::Provided`/`Never`, `happened(impl Into<EventPattern>)`, `Happened::at`,
  `Event::event_id` and `EventWithSource`'s forwarding. Minimal `false`/`Untranslatable` arms in
  `eval_happened.rs` and `happened_holds.rs` kept the workspace compiling between commits.
- `b8829f80 feat(rule-engine): evaluate a definition over recorded events` — a non-generic
  `history::RecordedEvent` view over `HappenedRow`s (recorded values first, only
  `AbilityContext::SPELL_OR_ABILITY` forwarded from the outer event), grouping rows by `seq`,
  threading `viewpoint` into `eval_happened` and comparing `event_id()` in `eval_event_is`.
- This commit, `feat(vocabulary): bloodthirst (702.54a)` — `Replacement::if_` ANDs into
  `Change::Modify`/`Instead.when`; the `r702_54a_bloodthirst` keyword, a Gorehorn Minotaurs fixture
  in both fixture folders, and `bloodthirst_enters_with_counters_only_after_damage_to_an_opponent`
  in `r122_6_put_counters.rs` (Bolt on P2 → 2 counters; no damage → none).

### Touched outside the home area
- Shared vocabulary (as above): `logic/event_pattern.rs`, `terms/provided_event.rs`, `terms/mod.rs`,
  `terms/happened.rs`, `card_text/conditions.rs`, `logic/event.rs`, `logic/event_with_source.rs`,
  `terms/replacement.rs`, `keywords/r702_54a_bloodthirst.rs`, `keywords/mod.rs`, `constants.rs`,
  `testing/cards/{mod,all_cards,gorehorn_minotaurs}.rs`, `src/testing/mod.rs`, and — beyond the
  plan's file list — `card_text/keywords.rs` and `card_text/mod.rs`, which are the two re-export
  lists needed for the bare `bloodthirst(2)` call in a card fixture.
- `crates/frogmyr` was read only (Value variants); no file changed there.
- Rule-engine: `mtds/rules/{eval_happened,eval_event_is,eval_with_proposal,replacements}.rs`,
  `src/rules/rules.rs`, `src/history/{mod.rs,__basic__/mod.rs,__basic__/recorded_event.rs}`,
  `__rules__/r122_6_put_counters.rs`, and the five testing/fixture registration files.

### Heads-up for other branches
- `Event::event_id()` is now the id to compare in evaluators; `E::ID` is only the static default.
  `RecordedEvent` is deliberately NOT generic over the outer event: `RecordedEvent<E>` with
  `outer: E` made `eval_happened::<RecordedEvent<..>>` recurse into ever-nested types and hit the
  compiler's recursion limit. Storing just the source entity is enough for 109.5.
- `Condition::Happened` with `Provided`/`Never` is untranslatable to Datalog
  (`mtds/datalog_legality/happened_holds.rs`); a legality restriction using it is waivable only
  with an explicit `Allow`. `ThisCombat` (commit 4) is not implemented yet.
- The keyword's `# Notes` records the 608.2i limitation: `WasRow` stores only P/T and Zone, so a
  creature that stops being a creature after the event still counts here; bloodthirst's damaged
  player is a player, so it is exact. 702.54c multiple instances are not distinguished yet.
- Commits 4–5 of plan-J5 (ThisCombat window, melee) were NOT started.

## 2026-12-09

Job J5b, plan-J5.md §D6 commits 4–5 (the this-combat window + melee 702.121a).

### Agreed with the user
- Orchestrator decisions: `Window::ThisCombat` and `Happened::this_combat()`; combat start is
  recorded at the beginning of combat by a new 506.1 rule. Counts inside `happened(...)` use
  current characteristics (608.2h); the 608.2i look-back case gets a `# Notes` line in melee.
- The two-opponent melee case stays ignored: 802.2 multi-defender is not implemented, and declare
  attackers takes one defending player.
- The red test needed Upwelling: unspent mana empties at every step end (500.4), so a second Bolt
  in the beginning-of-combat step is otherwise unpayable.

### Changed
- `be279d22 feat(vocabulary): the this-combat window (506.1)` — `Window::ThisCombat`,
  `Happened::this_combat()`, `GameHistory.combat_start_seq` (+ `window_start`), the new
  `r506_1_combat_phase` rule that remembers `next_seq` when BeginningOfCombat begins, row/seq
  filtering by window start in `eval_happened`, and `Untranslatable` for `ThisCombat` in Datalog.
  Red: `the_combat_window_starts_at_the_beginning_of_combat` (Bolt before/after the step boundary).
- (this commit) `feat(vocabulary): melee (702.121a)` — the `melee` keyword counts distinct opponents
  attacked this combat via `happened((creature() & controlled_by(YOU)).provided(ATTACK)).at(ATTACKED_PLAYER).this_combat()`,
  with Wings of the Guard fixtures in both fixture trees. Red:
  `melee_pumps_for_each_opponent_attacked` (Wings resolves to 2/2; two creatures at one opponent
  stay 2/2); a 3-player test is `#[ignore = "needs 802.2 multi-defender"]`.

### Touched outside the home area
- Shared vocabulary: `terms/window.rs`, `terms/happened.rs` (additive; no new public names beyond
  the approved `ThisCombat` / `this_combat`).
- Rule engine: `mtds/rules/eval_happened.rs`, `mtds/datalog_legality/happened_holds.rs`,
  `src/history/game_history.rs`, `__rules__/r506_1_combat_phase.rs`.
- Beyond the plan's commit-4 file list: `__rules__/mod.rs` and
  `mtds/rules_plugin/add_step_started_systems.rs` register the new rule system (the latter's
  system-count assertion moved 22 → 23). No lele.toml / clippy.toml / hook change.
- For commit 5, beyond the plan's file list: `card_text/keywords.rs` and `card_text/mod.rs`
  (re-export `melee` for the fixture), `testing/mod.rs` in vocabulary and both testing trees, and
  the five Wings fixture registration files. `BIRD` already existed in `constants.rs:108`.

### Heads-up for other branches
- `GameHistory` has a new field `combat_start_seq`; `Default` is still 0, so windows before the
  first combat behave like `ThisTurn`. `GameHistory::window_start(window)` is the single reader.
- `Condition::Happened(..., ThisCombat)` is untranslatable to Datalog (like `Provided`/`Never`);
  a restriction using it needs an explicit runtime `Allow` waiver.
- Melee uses `Filter::controlled_by` as an associated function via `(creature() & controlled_by(YOU))`
  — there is no `.controlled_by(YOU)` method in this clone. The 608.2i look-back limitation is in
  the keyword's `# Notes`; two identical instances remain indistinguishable.
- Commits 4–5 land on this branch; other clones need the new vocabulary variants only if they use
  `happened(...).this_combat()` or `keywords::melee()`.

## 2026-12-09

### Agreed with the user
- Job J7 of the keyword proposal: card text is `move_counter(amount).from(THIS).onto(recipient)`,
  one atomic `EffectKind::MoveCounters` performs 122.5's all-or-nothing move, and graft is written
  with an intervening `if` (603.4) plus `YOU.may` (603.5).
- Per the orchestrator's decision, the 122.5 test lives beside the enters-with tests in
  `__rules__/r122_6_put_counters.rs`; no test-only `r122_5_*.rs` rule file is added because 122.5 is
  performed by the effect performer, not a rule system. The 122.5 quote and the "can't have counters
  put onto it" gap live on `EffectKind::MoveCounters` (comments are banned in `mtds/`).

### Changed
- (this commit) `feat(keywords): graft (702.58) + move a counter (122.5)` — new `graft` keyword,
  `move_counter` builder / `CounterMove` terms and `MoveCounters` effect kind; the performer
  preflights identity, counter supply and zone/counter-eligibility before announcing
  `RemoveCounters` + `PutCounters`; Simic Initiate fixtures in both fixture trees. Red:
  `graft_moves_a_counter_onto_an_entering_creature` (accept moves the only counter and 704.5f buries
  the 0/0 initiate; decline moves nothing).

### Touched outside the home area
- Shared vocabulary (additive): `terms/effect_kind.rs`, `terms/counter_move.rs`, `terms/mod.rs`,
  `card_text/move_counter.rs`, `card_text/mod.rs`, `card_text/keywords.rs`, `keywords/r702_58a_graft.rs`,
  `keywords/mod.rs`, and the vocabulary fixture files/registrations.
- Rule engine (outside the legality home area): `mtds/effect_performer/perform_card_effects.rs`,
  `__rules__/r122_6_put_counters.rs`, and the rule-engine fixture files/registrations.
- Beyond the plan's file list: `card_text/keywords.rs` re-exports `graft` for the fixture; clippy's
  `too_many_lines` forced the counter arms into a new `EffectPerformer::perform_counter_effects`
  delegate (`src/rules/effect_performer.rs` shell, `mtds/effect_performer/perform_counter_effects.rs`
  body, `mtds/effect_performer/mod.rs` index). No `lele.toml` / `clippy.toml` / justfile / hook change.
  `HUMAN` and `MUTANT` already existed; `constants.rs` needed no edit.

### Heads-up for other branches
- New public vocabulary names: `EffectKind::MoveCounters`, `terms::CounterMove`,
  `terms::CounterMoveFrom`, `card_text::move_counter`, `keywords::graft`. Exhaustive matches over
  `EffectKind` in other clones need a `MoveCounters` arm (the workspace uses a catch-all today).
- 122.5's "second object can't have counters put onto it" has no engine veto yet; the gap is
  recorded in `EffectKind::MoveCounters`'s `# Notes`. Multiple graft instances are separate
  trigger sources, but `ReplacementInstance` equality still cannot distinguish identical instances.
- The performer announces both halves; in this clone the pipeline settles `PutCounters` before
  `RemoveCounters`. Both halves are gated by the same preflight, so no counter is removed if the
  move is impossible.

## 2026-12-09

### Agreed with the user
- Job J6a of plan-J6.md, commits 1–3: activation instructions on `ActivatedAbility::Effect` with the
  public card-text builders `.only_if(..)`, `.only_once()`, `.only_once_each_turn()`; an
  `AbilityIndex` in the action and `Activate` event; and `Did<Activate>` after payment (601.2h).
- Orchestrator decisions: keep the accepted names `ActivationInstructions`, `ActivationLimit`,
  `AbilityIndex`; no `ACTIVATE` definition yet (D7); enforce the limit by eval in r602_2, not
  Datalog (D5), recording why in the rule file's `# Notes`; boast and exhaust themselves (plan
  commits 4–5) belong to the next job.

### Changed
- `19608dca feat(vocabulary): activation instructions on an activated ability` — new
  `ActivationInstructions`, `ActivationLimit`, `AbilityIndex` terms, `only_if`/`with_limit`
  delegates and the three builders on `ActivatedAbility::Effect`; `card_text::activated` supplies
  `Default::default()`.
- `10531874 feat(vocabulary): an ability index names one activated ability` —
  `Action::ActivateAbility { source, ability }`, `TestAbility::ActivatedAt`,
  `TestCard::activated_ability_at`, r602_2 selects `printed[index]` (out of range or wrong
  zone/variant rejected). Red: `the_action_names_which_activated_ability` (a two-ability test card:
  index 1 draws, index 0 gains life). All 29 existing r602_2/cycling/scavenge/equip tests stayed
  green unchanged through the helper resolving the first `Effect` index.
- (this commit) `feat(rule-engine): record a completed activation (602.2)` — `Activate::ABILITY`,
  `AbilityOnStack.activation`, `Did<Activate>` after `pool.pay` in 601.2h, `Activate::register`,
  `GameHistory::has_activated`, r602_2 eval of `only_if` + the limit, and the mana ability's real
  index in 605.3a. Red: `has_activated` `test_usage` (once-per-turn expires, once does not). The
  index test also asserts one `PERMANENT` history row for the chosen ability.

### Touched outside the home area
- Shared vocabulary (additive): `terms/ability_index.rs`, `terms/activation_instructions.rs`,
  `terms/activation_limit.rs`, `terms/mod.rs`, `terms/activated_ability.rs`,
  `card_text/abilities.rs`, `mtds/activated_ability/{only_if,with_limit}.rs` + `mod.rs`, and
  `events/activate.rs`.
- Rule engine outside legality: `actions/action.rs`, `testing/__app__/{test_ability,test_card}.rs`,
  `mtds/mock_game/play.rs`, `mtds/rules_plugin/register_messages_and_resources.rs`,
  `src/stack/__basic__/components.rs`, `src/history/game_history.rs`,
  `mtds/game_history/{has_activated,mod}.rs`, `__rules__/{r602_2,r601_2h,r605_3a,r603_3,r603_3b}.rs`,
  `mtds/targeting/is_legal_target.rs`.
- Legality home area: `__legality_rules__/event_args_tests.rs` asserts the new `ABILITY` arg;
  `mtds/datalog_legality/legality.rs` test literals add `ability: 0`.
- Beyond the plan's file list, clippy's `too_many_lines` forced three delegate bodies out of
  `mtds/mock_game/play.rs` into `mtds/test_ability/activated_ability.rs` (with `mod.rs` and
  `mtds/mod.rs`) and `mtds/test_card/activated_ability_at.rs`; r602_2 keeps three private helpers
  after its system (the `__rules__` exemption allows them). No `lele.toml` / `clippy.toml` /
  justfile / hook change.

### Heads-up for other branches
- New public vocabulary names: `terms::{AbilityIndex,ActivationInstructions,ActivationLimit}`,
  `.only_if(..)`, `.only_once()`, `.only_once_each_turn()`, `events::Activate::ABILITY`.
  `ActivatedAbility::Effect` has a new field, so exhaustive literals need `instructions`; all
  in-repo literals use `..` except `card_text::activated`.
- `Action::ActivateAbility` and `events::Activate` gained an `ability` field; raw action literals
  in other clones will not compile until they pass an index. `ability: 0` is the default meaning
  for existing single-ability cards.
- `AbilityOnStack` gained `activation: Option<events::Activate>`; spell/trigger literals use `None`.
  `Did<Activate>` is now a registered, recorded event: one history row per argument with a shared
  `seq`; `GameHistory::has_activated` groups by `seq` and compares `PERMANENT`/`ABILITY`.
- An index shift when an object gains an activated ability (602.5c) is a known limit recorded in
  the `AbilityIndex` and r602_2 docs; 702.177b's "begun to activate" is not modelled because mana
  abilities and unpaid activations leave no `Did<Activate>`. Both are inputs to commits 4–5.

## 2026-12-09

### Agreed with the user
- Job J6b of plan-J6.md, commits 4–5: the approved `boast` and `exhaust` keyword names and the
  test cards Usher of the Fallen and Hazard of the Dunes. Boast is the card's own activated
  ability (`boast(cost, effect)`), with `only_if(happened(THIS.provided(ATTACK)).this_turn())`
  (508.6: declared attackers only, 508.4: tokens put onto the battlefield attacking never
  "attacked") and `only_once_each_turn` (702.142a); exhaust is `only_once` (702.177a).
- Adaptations reported to the user: `creates(..)` yields `CreatesEffect`, so both keyword builders
  take `impl Into<logic::Effect>` to keep conversions out of card text; no Plains fixture exists,
  so the boast test taps real Tundra cards for `{W}{W}` in the step where it activates (500.4).

### Changed
- (this commit) `feat(vocabulary): boast (702.142a)` — new `keywords/r702_142a_boast.rs` with the
  CR quote, the `702.142b` seam and the 602.5c index-shift note; Usher of the Fallen and the
  reusable 1/1 white Human Warrior token. Red: `boast_only_after_attacking_and_once_each_turn`
  failed before the restriction was added: a precombat activation succeeded (`last_rejection()`
  was `None` rather than `CannotActivateAbility`). Green after `.only_if(..).only_once_each_turn()`;
  all 30 r602_2 tests pass.
- (next commit) `feat(vocabulary): exhaust (702.177a)` — new `keywords/r702_177a_exhaust.rs`,
  Hazard of the Dunes and `exhaust_activates_only_once`.

### Touched outside the home area
- Shared vocabulary (additive): `keywords/r702_142a_boast.rs`, `keywords/mod.rs`,
  `card_text/{keywords,mod}.rs` (the bare prelude re-export), `testing/cards/usher_of_the_fallen.rs`,
  `testing/cards/{mod,all_cards}.rs`, `testing/tokens/human_warrior_token.rs`,
  `testing/tokens/mod.rs` and `testing/mod.rs` (new `USHER_OF_THE_FALLEN` and
  `HUMAN_WARRIOR_TOKEN` re-exports).
- Rule engine tests only: `__rules__/r602_2_activate_ability.rs` gains two local
  `Card::from_reference` constants and the boast scenario.
- No `lele.toml` / `clippy.toml` / justfile / hook change.

### Heads-up for other branches
- New public vocabulary names: `boast(cost, effect)`, `exhaust(cost, effect)` (both
  `impl Into<logic::Effect>`), `testing::{USHER_OF_THE_FALLEN, HAZARD_OF_THE_DUNES}` and
  `testing::{tokens::HUMAN_WARRIOR_TOKEN, HUMAN_WARRIOR_TOKEN}`. Call them from the prelude; do not
  reach into the keyword modules for their private `ID`.
- 702.142b ("boasting") and 702.177b ("begun to activate") are still not modelled: the recorded
  `Did<Activate>` is the named seam, and no `ACTIVATE` definition exists yet.

## 2026-12-09

### Agreed with the user
- Job J8 of plan-J8.md: the approved `Change::Prevent` variant (615.1a), `ReplacementOutcome::Prevented`,
  `Event::prevented`, and absorb (702.64) on Lymph Sliver. The 609.7 "any source" filter is named
  `any_source()` (not `source()`, which already means "this object" in `card_text/statics.rs:27`).
- Deviation from the plan's card text, required by 616.1 and by `holder_changes`: the keyword uses
  `if_a(any_source()).would(DEAL_DAMAGE).by(DealDamage::RECIPIENT).to(THIS).prevent(n)`. Without
  `.by(RECIPIENT)` the change would be looked up on the damage source (DealDamage's `HOLDER`) while
  absorb is granted to the damaged creature, so it would never apply. The holder is the affected
  object, as 616.1 requires.
- A fully prevented event (amount 0) is consumed with no `Resolve`/`Did` (615.6/120.8). No system
  requires every `Attempt<DealDamage>` to reach `Resolve`; only `r510_1`/`r510_2` write those attempts.
- The generic `608.2h` amount resolver (`EffectPerformer::resolve_amount`) is used in the collector,
  so no fixed-amount-only gap is recorded.

### Changed
- `42ddd4ab` `feat(rules): prevention effects (615) in the 616.1 loop` — new `Change::Prevent`,
  `ReplacementOutcome::Prevented`, `Event::prevented` (DealDamage only, saturating subtraction),
  `Would::prevent`, generic amount resolution in `mtds/rules/replacements.rs`, holder lookup, and the
  `Prevented` arm in the 616.1 loop (Any bucket, 616.1f repeat, drop on zero). Red first:
  `absorb_prevents_one_damage_from_each_source` failed with 3 marked instead of 2; the saved traces
  at `.local-run/orchestrator/2026-12-09-propose-next-keywords/J8-trace*.log` showed the reduced event
  needs one more settle frame, so the test calls `game.tick()` after each cast. Green after that.
- (this commit) `feat(keywords): absorb (702.64)` — `keywords/r702_64a_absorb.rs` with `702.64a-c`,
  the `any_source()` filter, Lymph Sliver in both fixture folders, and the red→green rule test.

### Touched outside the home area
- Shared vocabulary (additive): `terms/{change,replacement_outcome}.rs`, `logic/{event,would}.rs`,
  `events/deal_damage.rs`, `mtds/deal_damage/`, `mtds/would/`, `mtds/mod.rs`,
  `mtds/keyword_rule_change/to_datalog.rs`, `card_text/{filters,keywords,mod}.rs`, `keywords/mod.rs`,
  `keywords/r702_64a_absorb.rs`, and `testing/` card registrations for `LYMPH_SLIVER`.
- Rule engine: `mtds/rules/{replacements,holder_changes}.rs`, `__rules__/r614_1a_...rs` (code + CR
  quotes + notes), `__rules__/r120_3e_damage_to_a_creature.rs` (new test), and `testing/` registrations.
- No `lele.toml` / `clippy.toml` / justfile / hook change.

### Heads-up for other branches
- New public vocabulary names: `Change::Prevent { holder, when, amount }`,
  `ReplacementOutcome::Prevented(u32)`, `Would::prevent(impl Into<Amount>)`, `card_text::any_source()`,
  `keywords::absorb(i32)`, `testing::{LYMPH_SLIVER}`. Exhaustive `Change` matches need a no-op
  `Prevent` arm; exhaustive `ReplacementOutcome` matches need a `Prevented` arm.
- `Event::prevented(&self, u32) -> Option<Self>` is a new default trait method (None for events
  prevention does not apply to); a delegate body is mandatory for multi-line impls.
- 702.64c is only partly modelled: two *identical* absorb instances on one creature are deduplicated
  by source/applied set, so the second does not apply. Different amounts still apply in turn.
  This CR difference is recorded in the 616.1 rule file's `# Notes`.
- `just clippy` (whole workspace) initially failed in a path dependency outside this repo
  (`freenet-libp2p-bevy-plugin/crates/vocabulary`, `#[atomic_delegates]` looking for `crate::methods`);
  the scoped clippy for `vocabulary` + `verdigris-rule-engine` passes, as does the pre-commit hook.

## 2026-12-09

### Agreed with the user
- Orchestrator review of J8: `.by(events::DealDamage::RECIPIENT)` in the absorb keyword was engine
  wording in a keyword (AGENTS rule 2) and repeated `.to(THIS)`. A prevention is held by the object
  or player the damage would be dealt to — 615.1's "shields around whatever they're affecting" and
  616.1's affected object — so `Would::prevent(..)` now chooses that holder itself.
- `.to(..)` and `.instead(..)` keep their behaviour; absorb reads
  `if_a(any_source()).would(DEAL_DAMAGE).to(THIS).prevent(n)`.

### Changed
- (this commit) `refactor(rules): a prevention is held by the protected object (615.1)` —
  `Would::prevent`'s delegate builds `Change::Prevent` with `holder: DealDamage::RECIPIENT` and a
  615.1 doc quote; the `.by(..)` call is removed from the absorb keyword and from the delegate's
  usage test. The unchanged `absorb_prevents_one_damage_from_each_source` test passes on the first
  run; `just fmt`, `just lint`, scoped clippy and the full `just test` (1931 passed, 32 skipped) pass.

### Touched outside the home area
- Shared vocabulary: `logic/would.rs`, `mtds/would/prevent.rs`, `keywords/r702_64a_absorb.rs`.
- No rule-engine code, fixture, `lele.toml`, `clippy.toml`, justfile or hook change.

### Heads-up for other branches
- `Would::prevent(..)` always holds the prevention on `DealDamage::RECIPIENT`; a `.by(..)` override
  before `.prevent(..)` is now ignored by that builder (it still works for `.instead(..)`). No new
  public type or variant: the holder rule is internal to the delegate.
- Whole-workspace `just clippy` was previously blocked by the unrelated path dependency
  `freenet-libp2p-bevy-plugin/crates/vocabulary`; scoped clippy for `vocabulary` and
  `verdigris-rule-engine` passes.

## 2026-12-10

### Agreed with the user
- Job J1 (approved proposal B5) adds the user-named `forecast(cost, effect)` keyword and the
  `reveal_this()` self cost for Steeling Stance. 702.57a/b and 701.20a/b were quoted from
  `docs/MagicCompRules-20250919.txt:4385,4387,3419,3421` before any edit.
- The proposal's `active_player(OWNER)` was contradicted: `OWNER` is `OwnerOf(MoveToZone::OBJECT)`
  (`crates/vocabulary/src/terms/arg_ref.rs:36`) and activation instructions are eval'd against
  `AbilityContext { spell_or_ability }`, which has no `"object"` argument. The CR-correct
  `events::AbilityContext::SPELL_OR_ABILITY.owner()` reads the card's real `Owner` component. No
  Oracle-like owner role exists for an activated ability, so no new public role was added.
- The +1/+1 failure was not an engine bug: 611.2a (`docs/...:2887`) makes the effect last as
  stated, and the trace showed it was created but not spawned before the assert; the test now
  settles two frames, as the existing Giant Growth rule test does
  (`__rules__/r611_2a_continuous_effects.rs:92-97`). No 611.2c set-of-objects problem.

### Changed
- (this commit) `feat(keywords): forecast (702.57) and reveal as an activation cost (701.20)`
  (hash in `report-J1.md`): new keyword and `SelfCost::Reveal`/`reveal_this()`, composite
  `ActivationCost` parameter, 601.2h log-only payment, Steeling Stance fixture + registrations,
  permanent trace logs at effect creation (`r611_2a`) and the layer pass (`r613_1`), and the
  red→green `steeling_stance_forecasts_only_during_its_owners_upkeep_once` test.
- Gate green, each run once in the foreground: `just fmt`, `just clippy`, `just lint`,
  `just test` (1932 passed, 32 skipped). The filtered test passed on the third (last budgeted)
  retry run. No `#[allow(clippy::…)]`, no `lele.toml`/justfile/hook change.

### Touched outside the home area
- Shared vocabulary (additive): `terms/self_cost.rs`, `card_text/{abilities,keywords,mod}.rs`,
  `keywords/{r702_57a_r702_57b_forecast,mod}.rs`. No existing definition or role changed.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/{r601_2h_pay,r602_2_activate_ability,
  r611_2a_continuous_effects,r613_1_r613_4c_layers}.rs`, `src/{keywords,prelude}/mod.rs`, and
  five testing/fixture registration files. The rule-engine branch should review these when merging.

### Heads-up for other branches
- New public names: `SelfCost::Reveal`, `card_text::reveal_this()`, `keywords::forecast(..)`.
  Exhaustive `SelfCost` matches need a `Reveal` arm (only `r601_2h_pay.rs:78-106` has one today).
- 702.57b's "plays with that card revealed in their hand" is not modelled: the engine has no
  hidden information. Revealing changes no zone (701.20b) and is logged at `verdigris::701.20a`.
- `r611_2a` now traces each created continuous effect and `r613_1` traces each layer pass's
  applicable effects; both are off by default and stay in the code for the next diagnosis.
- A card in hand can now source a targeted continuous effect; no engine change was needed for
  its zone. The settle-frame need is a MockGame-script concern, not a CR difference.

## 2026-12-10

### Agreed with the user
- Job J3a is commit 1 of `plan-J3.md` §8: the DESTROY definition and the 120.6 `RemoveDamage`
  event/effect/rule plumbing, with no keyword and no card yet. 120.6 and 701.8a/b were quoted from
  `docs/MagicCompRules-20250919.txt:1125,3302,3304` before any edit.
- Plan open question 1 resolved by grep: events are registered at
  `rule-engine/mtds/rules_plugin/register_messages_and_resources.rs:34` (next to
  `RegenerationApplied`); the rule system is registered at `settle_pipeline.rs:23` with
  `Attempt::<RemoveDamage>::resolved_by`. Open question 2 resolved: the new event id and its
  restriction list were added to `rule_registry/engine_ids_and_lists.rs:25,62` to keep the registry
  aligned.
- The performer arm follows the real shape at `perform_special_effects.rs:75-84` (`permanent_target`,
  not the plan's `.or(object)` guess). The new rule's test is `#[ignore = "needs umbra armor (J3b):
  no card removes damage yet"]` per AGENTS rule 7: no player action can emit `RemoveDamage` today
  (regeneration and cleanup still insert `Damage(0)` directly, out of scope). The 120.6 rule file's
  `# Notes` records that remaining CR gap.

### Changed
- (this commit; hash in `report-J3a.md`) `feat: destroy definition, remove-damage event and effect
  (120.6)`: new `definitions/destroy.rs`, `events/remove_damage.rs` and
  `__rules__/r120_6_remove_damage.rs`; `EffectKind::RemoveAllDamage`, `remove_all_damage()`,
  `AnyEvent::RemoveDamage`, performer arm, event registration, rule registry id, settle-pipeline
  system and all exports. Gate green, each run once in the foreground: `just fmt`, `just clippy`,
  `just lint`, `just test` (1933 passed, 33 skipped). No `#[allow(clippy::…)]`, no
  `lele.toml`/justfile/hook change.

### Touched outside the home area
- Shared vocabulary (additive): `src/definitions/{destroy,mod}.rs`, `src/events/{remove_damage,mod}.rs`,
  `src/terms/effect_kind.rs`, `src/card_text/{effects,mod}.rs`, `constants.rs`, `lib.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/{r120_6_remove_damage,mod}.rs`,
  `src/rules/any_event.rs`, `mtds/effect_performer/perform_special_effects.rs`,
  `mtds/rule_registry/engine_ids_and_lists.rs`,
  `mtds/rules_plugin/{register_messages_and_resources,settle_pipeline}.rs`. The rule-engine branch
  should review these when merging.

### Heads-up for other branches
- New public names: `vocabulary::DESTROY`, `events::RemoveDamage`, `EffectKind::RemoveAllDamage`,
  `card_text::remove_all_damage()`, `AnyEvent::RemoveDamage`. J3b uses them for umbra armor.
- `DESTROY` is registered in `vocabulary::DEFINITIONS`, so rule changes can target
  `DefinitionId("701.8a/destroy")`.
- J3b must un-ignore `umbra_armor_removes_all_damage_when_it_replaces_a_destroy`
  (`__rules__/r120_6_remove_damage.rs`) when Hyena Umbra exists; it currently has no aura to attach.
- Moving regeneration (`r701_19a_regenerate.rs:84`) and cleanup (`r514_2_cleanup_step.rs:24`) onto
  this event is a follow-up refactor, deliberately not in this commit.

## 2026-12-10

### Agreed with the user
- Job J3b is commit 2 of `plan-J3.md` §8: umbra armor (702.89) and Hyena Umbra, following J3a's
  DESTROY/RemoveDamage plumbing. 702.89a/b, 701.8b, 614.6, 120.6, 704.5g and 702.12b were quoted
  from `docs/MagicCompRules-20250919.txt` before any edit; the Hyena Umbra Oracle text came from
  `cards.md`.
- The brief's `.modification` keyword shape could not work: `Ability::from(Keyword)` yields
  `StaticAbility::Keyword`, which `continuous_abilities()` does not return, so `static_changes`
  never saw an Aura-sourced change; and `.modification` discarded the `Would` filter. The user chose
  option (a): carry the filter in `Modification::Continuous` and surface printed keywords' continuous
  abilities from their source. Option (b) (writing the fixture as a raw Continuous) was rejected
  because it drops the keyword from the card, contrary to 702.89a / RATIONALE §5.
- `remove_all_damage & destroy(THIS)` had to become two effects: `Effect::bitand` keeps only each
  effect's `kind`, so the follow-up `destroy(THIS)` inherited the first effect's object (Bears)
  instead of the Aura. Two effects keep their own subjects.

### Changed
- (this commit; hash in `report-J3b.md`) `feat: umbra armor (702.89) and Hyena Umbra`: the
  `enchanted_permanent()` filter, the `r702_89a_umbra_armor` keyword, the Hyena Umbra fixture and
  the `Modification::Continuous` seam. Gate green, each run once in the foreground: `just fmt`,
  `just clippy` (once more after a test-only fix), `just lint`, `just test` (1935 passed, 32 skipped).
  No `#[allow(clippy::…)]`, no `lele.toml`/justfile/hook change.

### Touched outside the home area
- Shared vocabulary (additive): `src/terms/{modification,continuous}.rs`,
  `src/logic/card_definition.rs`, `mtds/card_definition/{mod,keyword_continuous_abilities}.rs`,
  `src/card_text/{filters,mod}.rs`, `src/keywords/{mod,r702_89a_umbra_armor}.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/r120_6_remove_damage.rs`,
  `mtds/rules/{static_changes,replacements}.rs`,
  `src/rules/rule_registry.rs`, `mtds/rule_registry/keyword_restriction_ids.rs`,
  `mtds/characteristics/with_keyword_triggers.rs`, `src/{keywords,prelude}/mod.rs` and five
  testing/fixture registration files. The rule-engine branch should review these when merging.

### Heads-up for other branches
- New public names: `terms::Modification::Continuous(Box<Continuous>)`, `From<Continuous>` for it,
  `CardDefinition::keyword_continuous_abilities()`, `card_text::enchanted_permanent()`,
  `keywords::umbra_armor()`, `testing::HYENA_UMBRA`. Exhaustive `Modification` matches now need a
  `Continuous` arm (three consumers were updated; others use wildcards or `if let`).
- `static_changes` and `replacements` now read printed keyword continuous abilities from each
  battlefield source; `r611_3a_static_effects` still reads only `continuous_abilities()` (no
  characteristic effect is needed for umbra armor). Keywords GAINED at runtime are not surfaced by
  this seam.
- `Continuous` now derives `Hash` so `Modification` can keep its `Hash` derive.
- `r120_6_remove_damage.rs`'s two-scenario test covers Murder and lethal-damage SBA; the Scryfall
  rulings (not regeneration, indestructible does nothing) are quoted in the keyword's `# Notes`.

## 2026-12-10

### Agreed with the user
- Job J2 (approved plan-J2.md + orchestrator redirections) writes `YOU.may(x).otherwise(y)` as
  603.5/608.2d: one whole `logic::Effect` per branch (`EffectKind::MayOrElse`), chosen at
  resolution. The "yes is impossible" dry run is applied only to `MayOrElse`; plain `may` still
  always asks, and that scope limit is quoted under `r608_2_r608_2c_resolve.rs`'s `# Notes`.
- Fabricate (702.123a/b) quotes the CR and the Glint-Sleeve Artisan 2016-09-20 Scryfall ruling in
  `r702_123a_fabricate.rs`; the Servo is that rule's own token. The third test's Bolt is cast by
  P2 so the Bolt and the dead Artisan go to different graveyards and no 404.3 graveyard-order pick
  suspends priority while the fabricate trigger waits to resolve.
- `card_text/keywords.rs` also needed the `fabricate` export (plan §4.7 listed only
  `card_text/mod.rs`); additive re-export, no lint config or `lele.toml` change.

### Changed
- `feat(keywords): fabricate (702.123) and may-or-else effects (603.5, 608.2d)` (this commit):
  `EffectKind::MayOrElse`, `Effect::otherwise`, the keyword + Servo token, the three subtype
  constants, Glint-Sleeve Artisan reference/fixture and all wiring, `EffectPerformer::can_perform`,
  the ask/apply sites in 608.2c, the performer arm and the PutCounters recipient guard. Three new
  rule tests in `r122_6_put_counters.rs` plus the `otherwise` unit test.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1939 passed, 32 skipped). No
  `#[allow(clippy::…)]`, no `lele.toml` change; no new line in the lint banner.
- Red first: the three fabricate tests failed before the engine change; the impossible-yes test
  needed two extra run budgets (see `report-J2.md`) to land the P2-casts-Bolt choreography.

### Touched outside the home area
- Shared vocabulary (additive only): `terms/effect_kind.rs`, `logic/effect.rs`, `constants.rs`,
  `lib.rs`, `keywords/mod.rs`, `keywords/r702_123a_fabricate.rs`, `card_text/keywords.rs`,
  `card_text/mod.rs`, `testing/cards/*`, `testing/mod.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/r608_2_r608_2c_resolve.rs`,
  `__rules__/r122_6_put_counters.rs`, `mtds/effect_performer/perform.rs`,
  `mtds/effect_performer/perform_counter_effects.rs`, `src/rules/effect_performer.rs`, and the
  Glint-Sleeve Artisan fixture registration. The rule-engine branch should review these on merge.
- No parser/UI/datalog/legality path changed; no `EffectKind` translation exists in Datalog.

### Heads-up for other branches
- New public names: `EffectKind::MayOrElse`, `Effect::otherwise`, `keywords::fabricate()`,
  `constants::SERVO`/`DWARF`/`ARTIFICER`, `EffectPerformer::can_perform` (`pub(crate)`),
  `testing::GLINT_SLEEVE_ARTISAN` in both crates. Exhaustive `EffectKind` matches have a catch-all;
  only `perform.rs` gained an explicit `MayOrElse` arm so it logs instead of silently dropping.
- `can_perform` defines "impossible" as "the performer produced no output"; choice-driven effects
  (sacrifice picks, targets) can report nothing before a choice is made, which is why the dry run is
  scoped to `MayOrElse`. A plain `may` on an impossible effect is still asked.
- `MayOrElse` as a follow-up or hook effect is not unwrapped: the performer logs and does nothing.
  No card reaches it today.

## 2026-12-10

### Agreed with the user
- Job J4a lands plan-J4.md §7 commits 1 and 2 as one commit: the mana value characteristic and its
  Datalog fact, but **no keyword** (soulshift is J4b). Names were pre-approved in the proposal
  (`proposal.md` "New public names", B2 row).
- Rules check from `docs/MagicCompRules-20250919.txt:1354,1368,1370,1374`: 202.3, 202.3e (X is 0
  off the stack), 202.3f (hybrid uses its largest component) and 202.3g (each Phyrexian symbol
  contributes 1) are quoted verbatim on the new items. `Cost::mana_value()` sums the color fields,
  generic and (202.3g) the already-counted Phyrexian color, ignores `variable` (202.3e), and
  records 202.3f as unreachable because `Cost::plus` rejects hybrid symbols (`logic/cost.rs:79-85`).
- Mana value is read from `CardDefinition.cost` in every zone, not from `EffectivePT`/`LastKnown`,
  and projected as a `CHARACTERISTIC(C, "ManaValue", N)` fact for every visible entity. The sum uses
  `u32::from` + `saturating_add` (`clippy.toml` does not allow arithmetic on `u32`). No `lele.toml`,
  lint config, justfile or hook change; no `#[allow(clippy::…)]`.

### Changed
- `feat: mana value of a cost and as a characteristic (202.3)` (this commit; hash in
  `report-J4a.md`): `Characteristic::ManaValue`, `card_text::mana_value()`, `Cost::mana_value()` +
  its delegate, the eval/`characteristic_amount` arms, the two Datalog translation arms, and the
  mana-value fact in `entity_facts.rs`. New tests: `mana_value` `test_usage`, ManaValue asserts in
  `eval_characteristic`/`characteristic_amount`, Wind Drake (3) and Forest (0) asserts in the
  `entity_facts` `test_usage`.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test`. No new line in the lint banner.

### Touched outside the home area
- Shared vocabulary (additive only): `terms/characteristic.rs`, `card_text/conditions.rs`,
  `card_text/mod.rs`, `logic/cost.rs`, `mtds/cost/mana_value.rs`, `mtds/cost/mod.rs`. Rule-engine
  `mtds/rules/eval_characteristic.rs` and `mtds/rules/characteristic_amount.rs` belong to
  `verdigris-rule-engine`; the three `mtds/datalog_legality/` files are this branch's home area.
  Both branches should review on merge. No parser/UI/datalog crate changed.

### Heads-up for other branches
- New public names: `terms::Characteristic::ManaValue`, `card_text::mana_value()`,
  `logic::Cost::mana_value()`. All six exhaustive `Characteristic` matches gained an arm (§5);
  `src/terms` and `src/card_text` are `no_tests` folders (`crates/vocabulary/lele.toml:148`), so the
  enum variant and builder have no inline test by design.
- `DatalogLegality` now emits `CHARACTERISTIC(C, "ManaValue", N)` for every visible card, including
  graveyard cards; consumers that enumerate characteristics should expect the new symbol.
- 202.3e's on-stack X value is not modelled (X is always 0); 202.3f hybrid cannot arise because
  `Cost::plus` rejects it. Both are recorded in `logic/cost.rs`'s `# Notes`. Soulshift (702.46) and
  its fixtures/tests remain for J4b.

## 2026-12-10

### Agreed with the user
- Job J4b completes plan-J4.md §7 commit 3: soulshift (702.46), Forked-Branch Garami in both
  fixture registries, and MockGame tests in `r603_3d_trigger_targets.rs`. The target filter is
  `subtype(SPIRIT) & in_zone(GRAVEYARD.of(YOU)) & mana_value().is(Value(*n).or_less())`.
- `card()` is deliberately absent: 603.3d chooses a trigger's target as the ability goes on the
  stack, after state-based actions (704.3), and 704.5d says "If a token is in a zone other than the
  battlefield, it ceases to exist." Only a card can be in a graveyard then, and `card()` has no
  Datalog translation in the pick path. 400.3 makes `GRAVEYARD.of(YOU)` the whole "from your
  graveyard" condition. All three rules are quoted verbatim in the keyword's `# Notes`.
- Spirit targets are the existing real fixtures `SPIRIT_OF_THE_LABYRINTH` (MV 2) and
  `DISOWNED_ANCESTOR` (MV 1); Garami itself (MV 5) is the excluded side. Kami of Ancient Law cannot
  be written yet because "Sacrifice this creature" is not a cost the syntax supports.
- The plan's §4.13 re-export list was incomplete: the fixture calls `soulshift(4)` through the
  testing prelude, which comes from `card_text/keywords.rs` and `card_text/mod.rs`. Both lists
  gained `soulshift` in addition to the plan's `keywords/mod.rs` and rule-engine re-exports.
  No `lele.toml`, lint config, justfile or hook change; no `#[allow(clippy::…)]`.

### Changed
- `feat: soulshift (702.46) and Forked-Branch Garami` (this commit; hash in `report-J4b.md`):
  `keywords/r702_46a_soulshift.rs`, its exports in both crates, the reference card and mirrored
  fixture registration (14 paths), and two rule tests: `forked_branch_garami_returns_a_spirit_card_twice`
  (two Spirits returned; Garami's MV 5 excludes it) and
  `both_soulshifts_targeting_one_spirit_return_it_only_once` (Scryfall ruling 2005-02-01, 608.2b:
  the second ability's target is illegal after the first resolves).
- Red first: with the mana-value condition temporarily absent, the target choice included Garami
  itself among the legal targets. The condition was then added and the test went green.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1942 passed, 32 skipped).
  No new line in the lint banner.

### Touched outside the home area
- Shared vocabulary (additive only): `src/keywords/r702_46a_soulshift.rs`, `src/keywords/mod.rs`,
  `src/card_text/keywords.rs`, `src/card_text/mod.rs`, `src/testing/cards/forked_branch_garami.rs`,
  `src/testing/cards/mod.rs`, `src/testing/cards/all_cards.rs`, `src/testing/mod.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/r603_3d_trigger_targets.rs` (two new
  tests), `src/keywords/mod.rs`, `src/prelude/mod.rs`, and the Garami fixture plus its four
  registrations. That branch should review these on merge. No parser/UI/datalog/legality path
  changed.

### Heads-up for other branches
- New public names: `keywords::soulshift()` (vocabulary, `card_text` and rule-engine prelude) and
  `testing::FORKED_BRANCH_GARAMI` in both crates. The keyword is `Keyword::from_params` with one
  DIE trigger per instance, so a creature with two soulshifts queues two triggers.
- Two setup details the tests answer through legal player actions: two cards put into one graveyard
  at setup open a 404.3 arrange-graveyard choice (`p1.arrange_graveyard(..)`), and two triggers from
  one controller open a 603.3b order choice (`p1.order_triggers(..)`). Both suspend priority until
  answered; a graveyard target fixture with 2+ cards needs those steps.
- The keyword reads `CardDefinition.cost.mana_value()` through the J4a characteristic fact, which
  is projected for graveyard cards; no new Datalog atom or engine change was needed.

## 2026-12-10

### Agreed with the user
- Job J5a completes plan-J5.md commit (a): protection (702.16b/e/f), White Knight, and the Datalog
  source relation needed by targeting legality. 702.16c/d (attachments) and 704.5m/n stay for J5b.
- The keyword file is named `r702_16b_r702_16e_r702_16f_protection.rs` after the sub-rules it
  implements now; J5b should rename it when it adds c/d. 702.16a-p are quoted verbatim in its doc
  comment, with a-p other than b/e/f under `# Restates` so VRDG003 keeps the file-name ids exact.
- The brief's literal `quality.of(SourceOf(other)).substitute_this(subject)` is CR-wrong:
  `SourceOf(spell_or_ability)` *is* `THIS` (`subject/from_this.rs:5`, event-derive emits
  `ArgId("spell_or_ability")` for both `BecomeTarget` and `AbilityContext`), so `substitute_this`
  rewrites the role to the protected target and the filter is checked on the wrong object. The
  implementation applies `substitute_this` to the inner quality first and keeps `SourceOf(other)`:
  `Of(SourceOf(other), quality.substitute_this(subject))`. With the literal expression the new
  targeting test fails (`white_knight_has_protection_from_black`, one red run, error line 583);
  with the corrected one it passes.
- Datalog now projects `SOURCE_OF(stack_object, source)` for every stack object (ability uses
  `AbilityOnStack.source`, spell falls back to itself) and joins `ArgRef::SourceOf` through it in
  `translate_holds`. This mirrors `mtds/rules/resolve.rs:89-92`.
- No `lele.toml`, lint config, justfile or hook change; no `#[allow(clippy::…)]`.

### Changed
- `feat: protection (702.16b/e/f) and White Knight` (this commit; hash in `report-J5a.md`).
- Vocabulary: `terms::ProtectionQuality`, `RestrictionFilter::Quality`, `SpellsOrAbilities::with`,
  the protection keyword, and the White Knight reference card, all exported through the existing
  prelude/registry lists.
- Rule engine (Datalog home area): `source_of` relation, `SOURCE_OF`/`SOURCE_VAR` constants,
  `stack_facts` projection, and `source_of_holds`/`translate_source_holds` delegates used by
  `translate_holds`.
- Four new behaviour tests: black spell cannot target White Knight (pick lists
  `CANT_BE_TARGETED`), cast rejection, Walking Corpse cannot block it, black combat damage is
  prevented, plus a black source's exploit ability cannot target it.

### Touched outside the home area
- Shared vocabulary (additive only): `src/keywords/`, `src/card_text/`, `src/logic/`,
  `src/terms/` and the four fixture-registration files.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/r601_2c_targets.rs`,
  `__rules__/r509_1a_declare_blockers.rs`, `__rules__/r120_3e_damage_to_a_creature.rs`,
  `__rules__/r701_21a_sacrifice.rs` (tests only), `src/keywords/mod.rs`, `src/prelude/mod.rs`,
  `src/effects/mod.rs` (`black` re-export) and the White Knight fixture plus its four registrations.
  That branch should review these on merge. No parser/UI/p2p path changed.

### Heads-up for other branches
- New public names: `keywords::protection()`, `terms::ProtectionQuality`,
  `RestrictionFilter::Quality`, `SpellsOrAbilities::with`, `logic::RestrictionId::rule` ids
  `702.16b/targeted` and `702.16f/blocked`, `testing::WHITE_KNIGHT` in both crates, and the
  Datalog relation `source_of(Entity, Entity)`.
- `source_of` facts are projected only for stack objects. A restriction condition asking
  `SourceOf` of a non-stack entity (e.g. a card in hand used as a manual pick context) has no fact
  and will not produce a Datalog `VIOLATES`; real casts and triggers use stack entities.
- J5b must add 702.16c/d: `attached()`, the 701.3a legality check in `r701_3_attach.rs`, the
  Aura-only 704.5m check and the new 704.5n unattach rule, and rename the keyword file.

## 2026-12-10

### Agreed with the user
- Job J5b completes plan-J5.md commit (b): 702.16c/d attachment restrictions, 701.3a attach
  legality, Aura-only 704.5m, and a new 704.5n that unattaches Equipment/Fortifications.
- The keyword file is renamed to `r702_16b_r702_16c_r702_16d_r702_16e_r702_16f_protection.rs`
  so VRDG003 sees c/d as implemented top-level paragraphs. New restriction ids:
  `702.16c/enchanted` and `702.16d/equipped`.
- Dead Weight's Oracle text was fetched from Scryfall (2026-12-10, `scryfall` skill): `{B}`,
  Enchantment — Aura, Enchant creature, Enchanted creature gets -2/-2. It is a real card fixture
  in both crates.
- The 704.5m "protected Aura" test is `#[ignore]` with a reason (AGENTS rule 7): 702.16b forbids
  a black Aura spell from targeting White Knight, so no existing card reaches an attached black
  Aura on a creature with protection from black. It was seen red before the fix (cast rejected).
- No `lele.toml`, lint config, justfile or hook change; no `#[allow(clippy::…)]`.

### Changed
- `feat: protection attachment (702.16c/d), 701.3a legality and 704.5m/n` (this commit;
  hash in `report-J5b.md`).
- Vocabulary: `attached()`, `aura()`/`equipment()`/`fortification()` subtype filters, two new
  protection restrictions, the renamed keyword file, and the Dead Weight reference card.
- Rule engine: `r701_3_attach` refuses illegal `Attach` (`answers.legal`, trace at
  `verdigris::701.3a`); `r704_5m` buries Auras only and also when the attachment is illegal;
  new `r704_5n` unattaches illegal Equipment/Fortifications and leaves them on the battlefield.
- Red first: the black-Aura test failed at cast (702.16b), and the equipped-creature-dies test
  failed because 704.5m buried Bonesplitter. After the fix, the 704.5n test passes and the
  existing 704.5m/701.3 tests stay green.

### Touched outside the home area
- Shared vocabulary (additive only): `card_text/restrictions.rs`, `card_text/filters.rs`,
  `card_text/mod.rs`, `keywords/mod.rs`, renamed keyword file, and four fixture-registration files.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/r701_3_attach.rs`,
  `__rules__/r704_5m_aura_illegal.rs`, new `__rules__/r704_5n_equipment_illegal.rs`,
  `__rules__/mod.rs`, `mtds/rules_plugin/add_state_based_systems.rs` (system count 17 → 18),
  and the Dead Weight fixture plus its four registrations. That branch should review on merge.

### Heads-up for other branches
- New public names: `card_text::attached()`, `card_text::aura()`, `card_text::equipment()`,
  `card_text::fortification()`, `keywords::protection::CANT_BE_ENCHANTED` and
  `CANT_BE_EQUIPPED`, `testing::DEAD_WEIGHT` in both crates, and the new rule
  `r704_5n_equipment_illegal`.
- Equipment and Fortifications now become unattached (component removed) instead of being buried
  when their target leaves the battlefield or becomes illegal; any downstream code that expected
  `Enchanting` to stay on a dead creature's Equipment must change.
- 702.16n/p (the "doesn't remove" Aura exceptions) are still unmodelled and recorded in the
  keyword's `# Notes`; a card that needs them will require a way to name attached permanents.

## 2026-12-10

### Agreed with the user
- Job J1 (block B1 of the approved proposal) adds the user-named `hexproof_from(quality)` for
  702.11d and the real Knight of Grace fixture. It keeps `keywords::hexproof`'s `ID`
  `702.11/hexproof` and `CANT_BE_TARGETED` (`crates/vocabulary/src/logic/restriction_filter.rs:12`)
  so 702.11e's "looks for a card with hexproof" and the hexproof waiver fixtures keep working.
- `RestrictionFilter::Both` ANDs the two conditions because `CantRestriction::by` replaces the
  condition (`crates/vocabulary/src/logic/cant_restriction.rs:45-48`). `terms::ProtectionQuality`
  is reused unchanged. No `lele.toml`, justfile or hook change.
- The negative half of the quality ("a non-black spell can target") could not be shown green:
  the compiled Datalog restriction refuses any opponent spell, and the red spell's candidate list
  still reports `Why::Restriction(hexproof::CANT_BE_TARGETED)`. Recorded under `# Notes` in the
  keyword and in `report-J1.md`; no out-of-leash legality change was made.

### Changed
- `feat(keywords): hexproof from [quality] and Knight of Grace (702.11d)` (this commit; hash in
  `report-J1.md`): renamed `r702_11b_hexproof.rs` to `r702_11b_r702_11d_hexproof.rs`, added
  `hexproof_from`, `RestrictionFilter::Both` + `.with(..)`, the fixture and its registrations, and
  extended the two r601.2c hexproof tests. Red first: with the quality ignored, the test failed
  because a black spell was refused but every opponent spell was; green after `Both`.

### Touched outside the home area
- Shared vocabulary (additive only): `logic/restriction_filter.rs`, the renamed keyword file,
  `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/r601_2c_targets.rs` (test extension
  only, no rule system), `src/keywords/mod.rs`, `src/prelude/mod.rs`, the `knight_of_grace`
  fixture and its four registration files. That branch should review on merge.

### Heads-up for other branches
- New public names: `keywords::hexproof_from`, `logic::RestrictionFilter::Both`, and
  `testing::KNIGHT_OF_GRACE` in both crates. `hexproof()` is unchanged and still exported from the
  renamed file.
- A fixture that uses `hexproof_from(q)` shares `CANT_BE_TARGETED` with plain hexproof on purpose
  (702.11e). Removing keywords by full equality still cannot implement "lose hexproof loses every
  hexproof from [quality]" (702.11e); a by-ID removal would wrongly strip protection from white
  when losing protection from black.
- The Datalog translation of `Not(All(..))` restrictions does not let a non-black opponent spell
  target a creature with `hexproof from black`; fixing it needs a legality seam change outside this
  job's leash.

## 2026-12-10

### Agreed with the user
- Job J1b fixes orchestrator open question 1: 702.11d requires a non-black opponent spell to be
  able to target Knight of Grace. This is a model fix, not a stopgap; the J1 `# Notes` gap line was
  removed. Logged first (`definition-logging`): the saved trace is
  `.local-run/orchestrator/2026-12-10-propose-next-keywords-2/trace-J1b.log`.
- The trace named the cause, contradicting the ranked hypotheses: `arm="SourceOf"` **did** fire
  (log line 3609), but the child rule was `holds_6(C,P) <- candidate, color(SOURCE, Black)` —
  `SOURCE` appeared only in the body (log line 3612). The parent `source_of(P, SOURCE)` then joined
  an unbound black object, so any opponent spell was forbidden while any black object existed.
- The fix carries `SOURCE` in the child head: `translate_holds` adds `Term::Var(SOURCE_VAR)` as a
  third head term when its subject is the source. A closure in `recursion` keeps the shape (an inner
  `fn` would break LELE021) and the line count under clippy's 100-line cap. A permanent trace in
  `card_restriction_rules.rs` prints each translated restriction and its `violates` rule.

### Changed
- `fix(datalog): bind the source of a quality restriction in the holds head` (this commit; hash in
  `report-J1b.md`): `mtds/datalog_legality/translate_holds.rs`, `card_restriction_rules.rs`, the
  extended `a_source_of_quality_joins_through_the_stack_objects_source` test, the r601.2c hexproof
  tests (black refused / Lightning Bolt allowed; the second scenario is now its own test because
  clippy caps a test at 100 lines), and the removed keyword `# Notes` gap line.

### Touched outside the home area
- `crates/rule-engine/__rules__/r601_2c_targets.rs` (owned by `verdigris-rule-engine`): test only,
  no rule system. That branch should review on merge.
- `crates/vocabulary/src/keywords/r702_11b_r702_11d_hexproof.rs` (shared): removed the gap note.

### Heads-up for other branches
- The holds-head arity is now three terms for source-subjected conditions. Any hand-written Datalog
  program that references a `holds_N` atom produced under `ArgRef::SourceOf` must use the same
  three-term shape; the existing tests and the full suite are green.
- White Knight protection uses the same `Of(SourceOf, Color(Black))` condition and had the same
  latent over-restriction; it is fixed by the same change. No test for its non-black case yet.
- 702.11e's "lose hexproof loses every hexproof from [quality]" is still a stopgap (by-ID removal
  would wrongly strip protection from white); cast-time quality still cannot read a spell's colour
  because `source_of` facts exist only for stack objects. Both remain recorded in `report-J1b.md`.

## 2026-12-10

### Agreed with the user
- Job J2a applies plan-J2 Commits 1–3 as one commit. The orchestrator changed the test card from
  Culling Drone to Silent Skimmer: Culling Drone also has ingest, which does not exist yet, so its
  fixture would not match its printed text (AGENTS rule 11). Oracle text from `cards.md:22-27`:
  `{3}{B}`, Creature — Eldrazi Drone 0/4, Devoid, Flying, "Whenever this creature attacks,
  defending player loses 2 life". Written as `devoid()`, `flying()` and
  `whenever(THIS.provided(ATTACK), |_| DEFENDING_PLAYER.lose_life(2))`; spellings confirmed at
  `crates/vocabulary/src/keywords/r702_130a_afflict.rs:18` and
  `crates/vocabulary/src/testing/cards/borderland_marauder.rs:8`.
- The approved name `THIS.has_colors([])` builds
  `Modification::Characteristic(Layered::BecomeColor(vec![]))`; both variants already exist
  (`crates/vocabulary/src/terms/modification.rs:6`, `terms/layered.rs:10`), so no enum change.
  Rules checked before the edit: 702.114a (`:4779`), 604.3 (`:2652`), 105.2c (`:395`) and 613.3
  (`:2965`) in `docs/MagicCompRules-20250919.txt`.
- The `# Notes` in `r702_114a_devoid.rs` records the gap: the colour does not take effect until the
  engine seam lands in J2b. No behaviour change, so no red test in this job (AGENTS rule 6).

### Changed
- `feat(keywords): devoid (702.114a) vocabulary and Silent Skimmer` (this commit; hash in
  `report-J2a.md`): the `This::has_colors` shell and its `mtds/this/has_colors.rs` body with
  `test_usage`, the `r702_114a_devoid` keyword and its exports in both crates, the `DRONE` subtype
  constant and re-export, and the `SILENT_SKIMMER` fixture with its four registration lists.

### Touched outside the home area
- Shared vocabulary (additive only): `terms/this.rs`, `mtds/this/has_colors.rs`,
  `mtds/this/mod.rs`, `keywords/r702_114a_devoid.rs`, `keywords/mod.rs`,
  `card_text/keywords.rs`, `card_text/mod.rs`, `constants.rs`, `lib.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `src/keywords/mod.rs`, `src/prelude/mod.rs`, the
  `silent_skimmer` fixture and its four registration lists. That branch should review on merge.
- No `lele.toml`, justfile, hook or `__rules__/` file touched.

### Heads-up for other branches
- New public names: `keywords::devoid` (both crates), `This::has_colors`, and
  `testing::SILENT_SKIMMER` in both crates. `ELDRAZI` already existed; `DRONE` is new.
- `devoid()` currently carries its CDA as data only: `EffectiveColors` still comes from the mana
  cost. J2b adds the `from_printed` seam and extends the all-zones and protection tests; until then
  a devoid card is still a black card to the engine.
- Only a devoid printed on the card is intended to apply; one granted by an effect would land in
  layer 6 after the layer-5 CDA (613.3) and is not modelled.

## 2026-12-10

### Agreed with the user
- Job J2b applies plan-J2 Commit 4 (the seam and its two red tests). The orchestrator directed that
  Silent Skimmer be used everywhere the plan says Culling Drone: `SILENT_SKIMMER` is already
  committed (`crates/rule-engine/src/testing/__fixtures__/cards/silent_skimmer.rs:3-14`) and Culling
  Drone's printed "Ingest" cannot be modeled yet. The commit message is the one the job specified.
- Rules quoted from `docs/MagicCompRules-20250919.txt` before the edit: 702.114a (`:4779`), 604.3
  (`:2652`), 105.2c (`:395`) and 702.16f (`:3996`). 613.3 (`:2965`) puts a CDA first within layer 5,
  so `from_printed` applies the card's own CDAs before `with_effects`.
- Reuse decision: `with_layered` owns all four `Layered` variants (`terms/layered.rs:6-11`) and
  `with_effects` delegates to it, rather than duplicating the colour/keyword arms. Granted devoid is
  still out of scope and stays under `# Notes` in `r702_114a_devoid.rs`.

### Changed
- `feat(rules): devoid as a characteristic-defining ability in every zone (604.3, 702.114a)`
  (this commit; hash in `report-J2b.md`): the two red-first test extensions (both failed on the old
  code with the expected reasons: `702.16f/blocked` on the skimmer, and `Some([Black])` vs `Some([])`
  for the hand marker), then `Characteristics::with_layered` and its delegate, `from_printed`
  applying the card's own `Modification::Characteristic`s, and `with_effects` reduced to a loop.
  The old three `with_effects` tests still pass unchanged.
- Gate green once after a clippy fix (`.flat_map(vocabulary::logic::Keyword::abilities)` replaced a
  redundant closure): `just fmt`, `just clippy`, `just lint`, `just test` (1955 passed, 33 skipped).
  No new lint exemption in either banner.

### Touched outside the home area
- Shared vocabulary: `crates/vocabulary/src/keywords/r702_114a_devoid.rs` — `# Notes` only, removing
  the "not yet in effect" gap and naming the seam; no code or API change.
- Rule engine (owned by `verdigris-rule-engine`): `src/cards/characteristics.rs`,
  `mtds/characteristics/{from_printed,mod,with_effects}.rs`, the new
  `mtds/characteristics/with_layered.rs`, and the tests in
  `__rules__/r509_1a_declare_blockers.rs` and `__rules__/r613_1_r613_4c_layers.rs`. That branch
  should review the `__rules__/` test edits on merge.
- No `lele.toml`, justfile, hook or registration-list change.

### Heads-up for other branches
- New `pub(crate) fn Characteristics::with_layered(&effects::Layered)`; `from_printed` now applies
  every top-level `Modification::Characteristic` of a card's keywords to the card itself, in every
  zone, before continuous effects. `EffectiveColors`, Datalog `color` facts (`entity_facts.rs:40-52`)
  and `eval_color` need no change because they already read the marker.
- `with_effects` no longer runs PT deltas in a second pass; one ordered loop over `with_layered`
  gives the same saturating result, including the no-PT no-op.
- A devoid granted by an effect is still not applied to colour (604.3a(2), 613.3): it lands in layer
  6 after the layer-5 CDA. UI card frames still use the printed colour, not `EffectiveColors`.

## 2026-12-10

### Agreed with the user
- Job J3 applies plan-J3 Commits 1 and 2. The decided ArgRef shape is
  `TopCardOfLibrary { player: ArgId }`; `LIBRARY.of(player)` returns `terms::Zone`
  (`terms/owned_zone_name.rs:36`), so `top_card_of` takes that type and reads its player — no new
  public type was needed. The decided spelling is `top_card_of(LIBRARY.of(dealt.recipient()))`,
  with `dealt.recipient().do_(...)`, and the Culling Drone fixture is the complete printed card
  (`devoid(), ingest()`).
- Rules quoted before the edit: 702.115a/b (`docs/MagicCompRules-20250919.txt:4781-4785`),
  401.2 (`:1991`), 608.2h (`:2791`) and 400.7 (`:1945`). The top card is read at resolution.
- An empty library yields no object: Exile must not fall back to `context.source` for an unresolved
  `TopCardOfLibrary`, or the drone would exile itself. The fallback stays for every other object
  reference, so unearth's 400.7j hidden-zone path is unchanged. No datalog change.

### Changed
- `78973e02 feat(vocabulary): top card of a library as an object (608.2h)`: the Copy-safe
  `ArgRef::TopCardOfLibrary` variant, the `card_text::top_card_of` reference builder exported through
  the prelude, and the resolution seam. `Rules::resolve_top_card_of_library` (an atomic-delegate
  method, body in `mtds/rules/resolve_top_card_of_library.rs`) resolves the player as a trigger role
  (with a plain-arg fallback), finds their library and takes the first `ZoneContents` entry. The
  three exhaustive `ArgRef` matches in `mtds/rules/resolve.rs` and `mtds/rules/affected_player.rs`
  handle the new variant.
- This commit, `feat(keywords): ingest (702.115) and Culling Drone`: the `ingest()` keyword
  (`whenever(THIS.provided(DEAL_COMBAT_DAMAGE & player().of(recipient())), …)`), `ArgRef::do_`,
  the Culling Drone fixture and its four registration lists, and two red-first tests in
  `r510_3a_combat_damage_triggers.rs` (top card to exile; empty library leaves the drone). The
  Exile performer gained a narrow `names_unresolved_top_card` flag so only an empty
  `TopCardOfLibrary` skips the source fallback.
- Red was seen before the fixture existed (`CULLING_DRONE` unresolved), and again when the default
  MockGame library had 12 Bears; `P2.empty_library()` fixed the setup. Both ingest tests are green;
  the unearth tests still pass.

### Touched outside the home area
- Shared vocabulary (additive only): `terms/arg_ref.rs` (new variant and `ArgRef::do_`),
  `card_text/arg_refs.rs`, `card_text/mod.rs`, `card_text/keywords.rs`, `keywords/mod.rs`, and the
  new `keywords/r702_115a_r702_115b_ingest.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `src/keywords/mod.rs`, `src/prelude/mod.rs`, the
  `culling_drone` fixture and its four registration lists, `mtds/effect_performer/{perform,
  perform_destruction_effects}.rs`, `src/rules/effect_performer.rs`, and the test edits in
  `__rules__/r510_3a_combat_damage_triggers.rs`. That branch should review those on merge.
- No `lele.toml`, justfile, hook or datalog change.

### Heads-up for other branches
- New public names: `keywords::ingest` (both crates), `card_text::top_card_of`,
  `ArgRef::TopCardOfLibrary`, `ArgRef::do_`, and `Rules::resolve_top_card_of_library`.
- `EffectPerformer::perform_destruction_effects` has a new `names_unresolved_top_card: bool`
  parameter; every caller must pass it. Only `TopCardOfLibrary` with no top card sets it.
- `CULLING_DRONE` is a fully printed fixture (`{1}{B}`, Eldrazi Drone 2/2, Devoid / Ingest) and is
  in `ALL_CARDS`.
- Datalog treats the new reference as unresolved (no target, no restriction subject), matching the
  existing handling of non-`Arg` references; no legality path changed.

## 2026-12-10

### Agreed with the user
- Job J4a (B2 cumulative upkeep) lands plan-J4.md Commits 1–3, vocabulary only: `ScaledCost` and
  `Cost * Amount`, the `Pay` effect and `AGE` counter, and `Effect::split_at_may`. No keyword, card
  fixture or rule-engine file: the keyword, the 605.3a wait and the MockGame tests are later jobs.
- Rules quoted from `docs/MagicCompRules-20250919.txt` before editing: 702.24a (`:4098`, including
  "Partial payments aren't allowed"), 702.24b (`:4102`, count at resolution), 118.12 (`:1026`, the
  action is a cost paid when the ability resolves), 608.2h (`:2791`), 605.3a (`:2677`) and 117.2e
  (`:941`). Orchestrator §7 answers applied: `terms::ScaledCost { cost, times }` inside
  `EffectKind::Pay`, the user-decided `cost * counters_of(AGE, THIS)`, `split_at_may` +
  `pending_effect`; 117.2e priority suspension is J4d.
- Toolchain contradicted three plan guesses, each fixed in code: `#[atomic_delegates]` passes a
  by-value `self` to the delegate (`mtds/cost/times.rs` takes `logic::Cost`); clippy nursery
  `missing_const_for_fn` forced `pub const fn scaled_by`; `LELE045` bans tests in `src/terms`
  (`crates/vocabulary/lele.toml:148`), so the `ScaledCost` assertions live in `logic/cost.rs`.
  `LELECORE015` bans doc comments in `card_text/effects.rs` (only `filters.rs` is exempt), so the
  CR quote stays on `EffectKind::Pay` and `pay` has none.
- `split_at_may` exceeded three statements, so `LELECORE009` moved its body to
  `mtds/effect/split_at_may.rs` — exactly the fallback plan-J4 §6 names — behind an atomic shell;
  clippy `needless_pass_by_value` changed the receiver to `&self`. No `#[allow(clippy::…)]`, no
  `lele.toml`, lint config, justfile or hook change.

### Changed
- `f3a17571 feat(vocabulary): scaled costs (Cost * Amount)` — `terms/scaled_cost.rs` (new),
  `Cost::scaled_by`, `impl Mul<terms::Amount> for Cost`, the `Cost::times` delegate saturating every
  field, and its exports.
- `1aa4a928 feat(vocabulary): the Pay effect and the age counter` — `EffectKind::Pay(ScaledCost)`,
  `card_text::pay`, `constants::AGE` and their export lists.
- (this commit) `feat(vocabulary): a chain ending in a may belongs to the chain` — `Effect::bitand`
  propagates the last instruction's `may`; `Effect::split_at_may` returns `(before, may)`; tests for
  the chained may, the split and the `pay` builder. Gate green per commit, each run once in the
  foreground: `just fmt`, `just clippy`, `just lint`, `just test` (1963 passed, 33 skipped here).
  Filtered runs all green: `cost` (8), `scaled` (1), `pay` (0), `constants` (0), `effect` (16).

### Touched outside the home area
- Shared vocabulary (additive only): `src/terms/{scaled_cost,mod,effect_kind}.rs`,
  `src/logic/{cost,effect}.rs`, `src/card_text/{effects,mod}.rs`, `src/constants.rs`, `src/lib.rs`,
  `src/prelude.rs`, `mtds/cost/{times,mod}.rs`, `mtds/effect/{split_at_may,mod}.rs`. The only
  existing behaviour changed is `Effect::bitand` now keeping the last instruction's `may`.
- No rule-engine, parser, UI or Datalog file; no `lele.toml`, `clippy.toml`, justfile or hook change.

### Heads-up for other branches
- New public names: `terms::ScaledCost`, `Cost::scaled_by`, `Cost * terms::Amount`, `Cost::times`,
  `EffectKind::Pay`, `card_text::pay`, `constants::AGE`, `Effect::split_at_may(&self)`. Exhaustive
  `EffectKind` matches use a catch-all today; `can_pay` and the held-payment window are the next job.
- `Effect::split_at_may(&self)` returns owned halves; call it on an `Effect` (auto-ref) and store the
  may branch in `ResolutionMayState::pending_effect` as plan-J4 §3.2 specifies.
- `Cost::times` saturates each field; a multiplied Phyrexian cost cannot hold per-counter choices
  (702.24a "each choice is made separately"): record that gap in the keyword's `# Notes`.
- Flow of Maggots keeps its printed second line, needing a `WALL` subtype and a
  `THIS.cant_be(blocked()).except_by(creature() & subtype(WALL))` restriction; `docs/KEYWORDS.md` is
  left alone. Both belong to the keyword/doc jobs, not this one.

## 2026-12-10

### Agreed with the user
- Job J4b lands plan-J4.md Commits 4–6: the 702.24 keyword and Flow of Maggots fixture,
  `Rules::has_mana_source` (605.3a), and `EffectPerformer::can_pay` (118.3 / 118.12). Orchestrator §7
  keeps the fixture's printed Wall line; `WALL = 205.3m/wall` sits next to `INSECT`
  (`crates/vocabulary/src/constants.rs:128-129`). `docs/KEYWORDS.md` is untouched; 117.2e priority
  suspension stays with J4d; the plan's MockGame tests are a later commit, not this job.
- VRDG003 checks every rule id in the file stem, so 702.24a and 702.24b are both quoted verbatim in
  the keyword's leading doc paragraph (`crates/verdigris-lint/mtds/rule_doc_text/doc_problems.rs:91-103`).
  A blank doc line after `702.24a` satisfies clippy's `too_long_first_doc_paragraph` without changing
  the quote. The `# Notes` records the 702.24b multiple-instance gap and the 702.24a gap for
  multiplied cost choices (one `phyrexian: Option<Color>`, no per-counter Phyrexian/hybrid choice).
- `card!` has no `From<CantRestriction> for Ability`, so the requested restriction expression is
  wrapped in the fixture form `this().cant::<DeclareBlocker>(..)` (`crates/vocabulary/mtds/all/cant.rs:5`);
  the expression itself is unchanged. A one-line re-export in `src/testing/mod.rs` was needed for the
  fixture constant to be reachable under `-D warnings` (the plan's file list omitted that file).
- `Rules::has_mana_source` is `pub`, not the plan's `pub(crate)`: with no caller until Commit 6,
  `-D warnings` rejected the delegate's `dead_code`, and LELE032/LELE027 put `pub` shells in the
  first `#[atomic_delegates]` block (`crates/rule-engine/src/rules/rules.rs:161`). No `#[allow]`.
- `OnBattlefield` is derived by layers, not by `MockGame` setup, so the `has_mana_source` test plays
  a priority step and reads through `game.read_rules` (`mtds/rules/has_mana_source.rs:37-43`). The
  trace kept at `verdigris::605.3a` named that cause; log saved at
  `.local-run/orchestrator/2026-12-10-propose-next-keywords-2/J4b-has_mana_source.log`.

### Changed
- `2315c344 feat(keywords): cumulative upkeep (702.24)` — new keyword file with both CR quotes and
  the `# Notes` gaps, three export lists, `WALL`, and the Flow of Maggots reference card.
- `c1ae2926 feat(rule-engine): ask whether a player has a mana source` — `Rules::has_mana_source`
  shell and delegate: controlled by the player, on the battlefield, untapped, with a mana ability.
- (this commit) `feat(rule-engine): can_pay for the Pay effect` — `can_perform` dispatches `Pay` to
  `can_pay`; the count is read at resolution, the cost scaled with `Cost::times`, and payment is
  possible from the pool or an untapped mana source; debug log at `verdigris::118.12`. Gate green
  before each commit, each run once in the foreground: `just fmt`, `just clippy`, `just lint`,
  `just test` (1963 → 1964 → 1965 passed, 33 skipped). Filtered runs: `cumulative` (0),
  `all_cards` (1, definition builds), `has_mana_source` (1), `can_pay` (1).

### Touched outside the home area
- Shared vocabulary: `src/keywords/{r702_24a_r702_24b_cumulative_upkeep,mod}.rs`,
  `src/card_text/{keywords,mod}.rs`, `src/constants.rs`, `src/lib.rs`,
  `src/testing/cards/{flow_of_maggots,mod}.rs`, `src/testing/mod.rs`. All additive; the only existing
  behaviour changed here is none (the J4a commit already changed `Effect::bitand`).
- Rule engine (owned by `verdigris-rule-engine`): `src/rules/rules.rs`, `src/rules/effect_performer.rs`,
  `mtds/rules/{has_mana_source,mod}.rs`, `mtds/effect_performer/{can_pay,mod}.rs`. That branch should
  review these on merge. No `__rules__/` file, `lele.toml`, `clippy.toml`, justfile or hook change.

### Heads-up for other branches
- New public names: `keywords::cumulative_upkeep` (vocabulary), `vocabulary::AGE` (J4a),
  `vocabulary::WALL`, `vocabulary::testing::FLOW_OF_MAGGOTS`, `Rules::has_mana_source`.
- `EffectPerformer::can_perform` now special-cases `EffectKind::Pay`; every other kind still dry-runs
  `perform`. The 608.2d dry run passes the yes branch (`r608_2_r608_2c_resolve.rs:93-114`), so a
  split-off `Pay` is answered by pool-or-mana-source, not by `perform`.
- `Pay` has no `perform` arm: the held-payment window and the 118.12 sacrifice path are plan Commits 7–8,
  not landed here. Until then a `Pay` effect performs nothing.
- Flow of Maggots' Wall restriction is a `Continuous` on the card (not a keyword): it is untested in
  B2 and has no waivable CR rule id like fear's `BLOCKERS`.

## 2026-12-10

### Agreed with the user
- Job J4c lands plan-J4.md Commits 7–8: `ResolutionPayment` holds a cost chosen while an ability
  resolves (118.12), and the two cumulative-upkeep MockGame tests. Orchestrator §7 answers decide
  `terms::ScaledCost`/`Pay`, `cost * counters_of(AGE, THIS)`, `Effect::split_at_may` +
  `pending_effect`, Flow of Maggots' printed Wall line, KEYWORDS.md untouched, and tests in
  `r603_4_intervening_if.rs`. 117.2e priority suspension is J4d and is recorded in the system's
  `# Notes`.
- The plan's literal system order could not put the age counter before the question: `ask_for_may`
  runs before `resolve_effects` in the same frame, and the counter's `Counters` component is written
  by the settle pass on a later tick (trace at `verdigris::118.12`, saved in
  `.local-run/orchestrator/2026-12-10-propose-next-keywords-2/j4c-trace-no-mana.log`). The landed
  seam keeps the plan's order, re-announces the resolution so the held may is asked after its prefix,
  processes one `Resolution` per frame, and runs `wait_for_payment` after `resolve_effects` so the
  held cost is paid in the same tick. `MessageMutator` replaces `MessageReader` + `MessageWriter`
  in one system (Bevy B0002).
- `ResolutionPayment` is a single-field tuple newtype with `Deref`/`DerefMut` (LELECORE010), and the
  system file carries no comments outside the system's CR doc comment (VRDG007). One structural
  count in `mtds/rules_plugin/resolution_pipeline.rs:30` moves 76 → 77 for the added system; that
  file is outside the plan's list but is required for `just test` to pass.
- The pay test starts with a Forest and activates it for `{G}` before answering (the plan's extra
  pass would end the step and empty pools before the deferred question); the cannot-pay test keeps
  the plan's pass sequence plus one extra pass to give the deferred ask a tick. Both still assert
  the same CR behaviour.

### Changed
- (this commit) `feat(rule-engine): pay a held cost while an ability resolves (118.12)` — new
  `stack::ResolutionPayment` resource, `pending_effect` on `ResolutionMayState`, a `wait_for_payment`
  system, chain splitting in `r608_2_r608_2c_resolve`, and debug logs at `verdigris::118.12` for the
  ask, the paid cost and the 118.3 otherwise branch. The system-count test was updated to 77.
- (this commit) `test(rule-engine): cumulative upkeep pays and sacrifices` — the rule-engine
  Flow of Maggots fixture and its five export lists, plus the two MockGame tests. RED run before the
  seam: `cumulative_upkeep_pays_when_accepted_and_keeps_the_permanent` failed at the age-counter
  assert (`left: 0, right: 1`) and `cumulative_upkeep_sacrifices_without_a_question_when_it_cant_pay`
  failed at "nothing can pay, so no question"; both logs are in the work dir. Gate green before each
  commit, each run once in the foreground: `just fmt`, `just clippy`, `just lint`, `just test`
  (1967 passed, 33 skipped). Filtered `cumulative|fabricate|graft`: 6 passed.

### Touched outside the home area
- Rule engine (owned by `verdigris-rule-engine`): `__rules__/{r608_2_r608_2c_resolve,
  r603_4_intervening_if}.rs`, `src/stack/{mod.rs,__basic__/resources.rs}`,
  `mtds/rules_plugin/{register_messages_and_resources,resolution_pipeline}.rs`, and the five
  `src/testing/__fixtures__` / `src/testing/mod.rs` paths. That branch should review these on merge.
  No vocabulary file, `lele.toml`, `clippy.toml`, justfile or hook change.

### Heads-up for other branches
- New public name: `stack::ResolutionPayment`; `stack::ResolutionMayState` gains `pending_effect`.
- `r608_2_r608_2c_resolve` now reads one `Resolution` per frame and may re-announce it to ask a may
  after its earlier instructions. `r608_2n_graveyard` keeps skipping while `may.pending` is set.
- `Pay` is still a no-op in the performer: the cost is spent only by `wait_for_payment` through
  `ManaPool::pay`. The 117.2e gap (other actions possible during payment) is J4d.

## 2026-12-10

### Agreed with the user
- Job J4d closes plan-J4 §7 Q4/Q6: no player has priority while a spell or ability resolves
  (117.2e, `docs/MagicCompRules-20250919.txt:941`), and the active player receives it after the
  ability finishes (117.3b, `:947`). The payer may still activate mana abilities when a rule or
  effect asks for a payment (605.3a, `:2677`). No new building block, event, definition or card.
- `answer_asks.rs:75` resumed the holder as soon as the may answer cleared the pending choice. It
  now also checks `ResolutionMayState.pending` and `ResolutionPayment`, so priority stays suspended
  through the whole wait; `r117_4_priority.rs:12-41` already returns when there is no holder, which
  closes Q6's re-announcement without touching that system. 608.2n restores priority when the
  ability actually finishes (117.3b), via a new `pub(crate) GameMut::resume_priority`.
- The proposal's `r605_3a` pointer was confirmed but incomplete: `r605_3a_mana_abilities.rs:66-76`
  skips basic-land mana abilities, which `r305_6_basic_land_mana_ability.rs:87` owns and rejected on
  the missing holder. Both rules now take `ResolutionPayment` and admit the payer. The trace that
  named `r305_6` is `.local-run/orchestrator/2026-12-10-propose-next-keywords-2/j4d-green-run1.log`.
- Keeping priority suspended in `answer_asks` alone first broke the plain-"may" Goblin Arsonist test,
  which asserts priority in the answer frame (`j4d-regression-trace.log` showed `resolution_is_waiting
  =true` after the decline). Restoring at 608.2n instead of one frame later keeps that test green
  without weakening 117.2e.
- The harness drives an action through the current holder, so "P2 acts while P1 pays" is expressed
  as the nearest real scenario: P1's pass and P2's cast are both attempted while the cost is held;
  before the fix the cast was Legal (`j4d-red-run2.log`), after it is `CannotCast`.

### Changed
- (this commit; hash in `report-J4d.md`) `fix(rules): no priority while a resolving ability waits
  for a choice or payment (117.2e)` — `answer_asks` keeps priority suspended while a resolution
  waits, `r608_2n` restores it when the ability leaves the stack (117.3b), the two mana-ability
  rules admit the payer from `ResolutionPayment`, debug logs at `verdigris::117.2e` name each
  rejected pass/cast/activation and `verdigris::605.3a` names the mana decision, the J4c pay test
  covers the held window and 117.3b, and the `# Notes` gap in `r608_2_r608_2c_resolve` is removed.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1967 passed, 33 skipped).

### Touched outside the home area
- Rule engine (owned by `verdigris-rule-engine`): `src/{actions/__bevy_systems__/answer_asks,
  game_mut}.rs` and `__rules__/{r117_3a_r117_3c_r117_3d_priority, r305_6_basic_land_mana_ability,
  r601_2a_cast, r602_2_activate_ability, r603_4_intervening_if, r605_3a_mana_abilities,
  r608_2_r608_2c_resolve, r608_2n_graveyard}.rs`. That branch should review these on merge. No
  vocabulary file, `lele.toml`, `clippy.toml`, justfile or hook change. No new system: the pipeline
  count stays 77.

### Heads-up for other branches
- `answer_asks` now reads `stack::ResolutionMayState` and `stack::ResolutionPayment`; a system
  that leaves `may.pending` or a payment set after the resolution actually finishes would keep
  priority suspended. Both resources are cleared by `wait_for_payment` / `apply_decision`, and
  `r608_2n` calls `GameMut::resume_priority` as the final part of resolution.
- `GameMut` has one new `pub(crate)` method, `resume_priority`, wrapping `TurnState::resume_priority`.
- `r305_6_basic_land_mana_ability` and `r605_3a_mana_abilities` now grant 605.3a from
  `ResolutionPayment` for that player only; the opponent's mana abilities remain rejected during
  a resolution.

## 2026-12-11

Job J1a, plan-J1.md §5 commits C1 and C2 (subtypes as a characteristic, layer 4 only; the
changeling keyword and its consumers are C3/C4 of another job).

### Agreed with the user
- Orchestrator answers to the plan's open questions: `Subtypes` lives in `logic/subtypes.rs`;
  keep `{ listed, is_every_creature_type }`; `eval_subtype` reads the marker strictly (C4);
  granted changeling and the const-only creature-type list are recorded in C3's `# Notes`;
  `eval_card_type` is unchanged. `SHAPESHIFTER` (`"205.3m/shapeshifter"`) is added in C1 and
  listed in `CREATURE_TYPES`.
- CR rules quoted before editing: 702.73a (`:4495`), 604.3/604.3a (`:2652`, `:2654`), 613.1d
  (`:2949`), 613.3 (`:2965`) and 205.3m (`:1434`) in `docs/MagicCompRules-20250919.txt`.
  Changeling is a CDA that adds creature types, applied before ordinary layer-4 effects and
  functioning in every zone.
- The plan's `subtype.is_creature_type()` does not exist (`terms/subtype_id.rs:1-7` is a bare
  newtype); `Subtypes::contains` checks `CREATURE_TYPES.contains(&subtype)`, the same universe
  `iter_known` enumerates. One structural fix: LELECORE009 moved `contains` to an
  `mtds/subtypes/contains.rs` delegate. `#[must_use]` was removed from `iter_known` (clippy
  `double_must_use`). No `#[allow]`, no `lele.toml`/justfile/hook change.

### Changed
- (hash in `report-J1a.md`) `feat(vocabulary): subtypes as a characteristic (205.3m, 604.3)` —
  `logic::Subtypes`/`EffectiveSubtypes`, the `CreatureType` marker, `CurrentMarkers::subtypes`,
  `SHAPESHIFTER`, a 46-entry `CREATURE_TYPES` with its `include_str!` drift test, and the root
  re-exports. Focused tests: `subtypes` (4), `creature_types_lists_every_subtype_constant` (1).
- (this commit) `feat(rules): write effective subtypes in layer 4 (613.1d)` — `Layered::
  BecomeEveryCreatureType`, `Characteristics::subtypes`, `from_printed` seeding it from the
  printed type line, `with_layered` setting the CDA flag, and `write_markers` writing
  `EffectiveSubtypes` (added to the identity test's snapshot/removal tuple). Focused tests:
  `with_layered`, `write_markers`, `characteristics` (14). Gate green: `just fmt`, `just clippy`,
  `just lint`, `just test` (1971 passed, 33 skipped). No existing test changed behaviour.

### Touched outside the home area
- Shared vocabulary (additive): `src/logic/{subtypes,effective_subtypes,mod}.rs`,
  `mtds/subtypes/{mod,contains}.rs`, `mtds/mod.rs`, `src/terms/{creature_type,current_markers,
  layered,mod}.rs`, `constants.rs`, `lib.rs`.
- Rule engine (owned by `verdigris-rule-engine`): `src/cards/{characteristics,mod}.rs`,
  `mtds/characteristics/{from_printed,with_layered,write_markers}.rs`,
  `mtds/rules/characteristics.rs`. That branch should review these on merge. No `__rules__/`
  file changed. No `lele.toml`, `clippy.toml`, justfile or hook change.
- Root `Cargo.toml` carries an uncommitted, temporary alias for the renamed sibling crate
  `freenet-libp2p-bevy-core` (the sibling repo is being renamed by another session). It is not
  staged or committed and is left in the working tree for the orchestrator.

### Heads-up for other branches
- New public vocabulary names: `vocabulary::logic::{Subtypes,EffectiveSubtypes}`,
  `vocabulary::terms::CreatureType`, `vocabulary::{CREATURE_TYPES,SHAPESHIFTER}`, and
  `rule_engine::cards::{Subtypes,EffectiveSubtypes}`. `Characteristics` and `CurrentMarkers`
  gained a `subtypes` field, so exhaustive literals need it.
- `Layered` gained `BecomeEveryCreatureType`; `with_layered.rs:8` is the only exhaustive match.
- C3 adds `THIS.is_every(CREATURE_TYPE)`, `changeling()` and the keyword `# Notes`; C4 switches
  `eval_subtype`/`entity_facts` to the marker and lands the Woodland Changeling red tests.
  Until then `EffectiveSubtypes` only carries printed subtypes: no behaviour change.

## 2026-12-11

### Agreed with the user
- Job J1b completes approved plan-J1 C3/C4: `THIS.is_every(CREATURE_TYPE)`, the `changeling()` keyword
  (702.73a), and the two consumer switches. The orchestrator decided the keyword `# Notes` records
  both CR gaps: a granted changeling (layer 6) does not change subtypes (604.3a criterion 2), and
  `CREATURE_TYPES` knows only the creature-type constants that exist, not the full 205.3m list.
  `eval_subtype` reads `EffectiveSubtypes` strictly; `entity_facts` reads subtypes from `LastKnown`
  first, exactly as colours are read at `entity_facts.rs:40-47`.
- CR quoted before editing in `docs/MagicCompRules-20250919.txt`: 702.73a (`:4495`), 604.3 (`:2652`),
  604.3a (`:2654`), 613.3 (`:2965`) and 205.3m (`:1434`). `SHAPESHIFTER` and `CREATURE_TYPES`
  already landed in C1; only the `CREATURE_TYPE` marker const was added in C3.

### Changed
- `feat(keywords): changeling (702.73, 604.3)` — 6 files: the `is_every` shell, the keyword file and
  its mounts, the `CREATURE_TYPE` const, and the rule-engine keyword/prelude exports. Focused tests:
  `creature_types_lists_every_subtype_constant` (1), the r613 layer test (5).
- `feat(rules): read effective subtypes in subtype questions and facts (604.3)` — consumers,
  Woodland Changeling fixture and its mounts/`ALL_CARDS`, and the two extended red tests. The r613
  test went red with the keyword body stubbed (`j1b-r613-red.log:...`, panic "604.3: changeling works
  in every zone") and green once the CDA landed (`j1b-r613-green.log`). The r510 test went red with
  no changeling poisonous trigger (`j1b-r510-red.log`) and green after the consumer switch and the
  603.3b trigger-order answer (`j1b-r510-green.log`). Trace: `j1b-r510-trace.log`.
- Plan deviations with evidence: LELECORE014 rejected the `mtds/this/is_every.rs` one-liner, so
  `is_every` is a `pub const fn` under `#[rustfmt::skip]` in `terms/this.rs:40` (the plan §6 fallback);
  `all_cards.rs:200-215` asserts every fixture export is in `ALL_CARDS`, so the fixture is listed there;
  `SLIVER` is not re-exported at `vocabulary::` root, so the test uses `vocabulary::prelude::SLIVER`;
  `LastKnown` derefs to `cards::Characteristics`, so `last_known.subtypes` needs no new field;
  CR 603.3b needs `p1.order_triggers(..)` once both attackers are Slivers, plus a second priority
  round for the second poison trigger. No `lele.toml`, clippy config, justfile or hook change.

### Touched outside the home area
- Shared vocabulary (additive): `src/constants.rs`, `src/keywords/{mod,r702_73a_changeling}.rs`,
  `src/terms/this.rs`. Rule engine (owned by `verdigris-rule-engine`): `src/keywords/mod.rs`,
  `src/prelude/mod.rs`, `src/testing/**`, and the two `__rules__/` test files. Those branches should
  review the test changes on merge. No rule system body changed.

### Heads-up for other branches
- New public name: `keywords::changeling()`; `THIS.is_every(CREATURE_TYPE)` is a new card-text verb.
  `eval_subtype` now requires an `EffectiveSubtypes` marker, so a rule evaluated outside the layer
  pass returns false; tests need one `pass_priority` after setup. Datalog subtype facts now come from
  `LastKnown`/`EffectiveSubtypes` instead of the printed type line.
- Known CR gaps recorded in changeling's `# Notes`: granted changeling does not change subtypes;
  the creature-type universe is the existing constants only. `eval_card_type` is unchanged.

## 2026-12-11

### Agreed with the user
- Job J2a (approved `plan-J2.md`) is the **vocabulary side of ward only**; J2b (BecomeTarget emission,
  trigger detector, bare-MayOrElse split, payer, `Did<BecomeTarget>`, `r701_6a` and the ward tests) is
  another job. CR rules quoted from `docs/MagicCompRules-20250919.txt`: 702.21a (`:4057`), 702.21b
  (`:4059`), 601.2c (`:2448`), 118.12a (`:1030`).
- User-fixed ward body: `whenever(THIS.provided(BECOME_TARGET & spell_or_ability().controlled_by(OPPONENT)),
  move |targeted| { let that_player = targeted.spell_or_ability().controller();
  counter(targeted.spell_or_ability()).unless(that_player.pay(cost)) })`.
- User-approved fold: `ArgId::controlled_by(impl Into<logic::Controllers>)` replaces
  `is_controlled_by` (3 call sites). `Controllers::Players` builds `Condition::ControlledBy`;
  `Controllers::Role` keeps `PointsTo(Controller, role)` — both old meanings preserved. Names:
  `Controllers`, `ArgRef::ControllerOfTriggerArg`, `ArgRef::controller()`, `Effect::unless`,
  `You::pay`, `ArgRef::pay`, `BECOME_TARGET`, `spell_or_ability()`.
- User confirmed 2026-12-11: `ArgRef::controller()` has explicit arms for **every** variant —
  `TriggerArg -> ControllerOfTriggerArg`, `Arg -> ControllerOf`, `self` for the other eight (no
  wildcard); and keyword files under `src/keywords` need no `test_usage` (`crates/vocabulary/lele.toml:145-148`,
  the linter wins).
- In `mtds/rules/resolve.rs` the J2a version of `ControllerOfTriggerArg` returns `None` with a trace
  log marked `reason = "J2b"`; J2b implements resolution. No `# Notes` CR gap: the vocabulary is
  complete, the missing engine behaviour is J2b's scope.

### Changed
- `feat(vocabulary): add BECOME_TARGET and controlled_by fold (702.21)` (`f346a02e`): named definition
  `BECOME_TARGET` + `DEFINITIONS` entry, `logic::Controllers`, `ArgId::controlled_by` rename at the
  three confirmed call sites, `spell_or_ability()` role fn, mounts/re-exports, and `test_usage` on
  both new vocabulary files.
- `feat(vocabulary): add ward keyword and unless/pay syntax (702.21)` (this commit; hash in
  `report-J2a.md`): `Effect::unless`, `You::pay`, new `ArgRef::ControllerOfTriggerArg` variant with
  `controller()`/`pay()`, exhaustive-match fixes, the `ward` keyword with the decided `abilities()`,
  and the Tomakul Honor Guard fixture registered in `ALL_CARDS`. Gate green: `just fmt`, `just clippy`,
  `just lint`, `just test` (1973 passed, 33 skipped). No new lint exemption in the banner.

### Touched outside the home area
- Shared vocabulary (additive): `crates/vocabulary/src/definitions/{mod,become_target}.rs`,
  `logic/{mod,controllers,effect,you}.rs`, `terms/{arg_id,arg_ref}.rs`,
  `card_text/{mod,keywords,replacements,arg_refs}.rs`, `keywords/{mod,r702_21a_ward}.rs`,
  `constants.rs`, `lib.rs`, `prelude.rs`.
- Rule engine (owned by `verdigris-rule-engine` except the legality paths): `__legality_rules__/`
  call-site rename (home area); compile fixes for the new `ArgRef` variant in `mtds/rules/resolve.rs`
  and `affected_player.rs`; `src/keywords/mod.rs`, `src/prelude/mod.rs` and `src/testing/**` fixture
  registration. `resolve.rs` also got behaviour-preserving line compaction to stay under
  `clippy::too_many_lines` after the J2a trace arm. Those branches should review on merge.
- No `lele.toml`, `clippy.toml`, justfile, hook or config change. The temporary uncommitted `Cargo.toml`
  alias was left exactly as found (orchestrator-set `skip-worktree` bit untouched; never staged).

### Heads-up for other branches
- Breaking name change: `ArgId::is_controlled_by` is gone — use `controlled_by`. It still accepts an
  `ArgId`/`ArgRef` role (same `PointsTo(Controller, role)` result) and now also a relative player set
  (`YOU`/`OPPONENT`/`PLAYER`), which produces `Condition::ControlledBy`.
- New `ArgRef::ControllerOfTriggerArg` variant breaks every exhaustive `ArgRef` match; known arms
  updated in `card_text/arg_refs.rs`, `mtds/rules/resolve.rs`, `mtds/rules/affected_player.rs`.
  `resolve.rs` returns `None` for it until J2b — ward cannot resolve "that player" yet.
- New public names: `keywords::ward()`, `crate::BECOME_TARGET`, `logic::Controllers`,
  `ArgRef::controller()`, `ArgRef::pay()`, `You::pay()`, `Effect::unless()`,
  `card_text::spell_or_ability()`. New fixture `TOMAKUL_HONOR_GUARD` (real Oracle text, Human Soldier
  3/1, ward {2}) is in `ALL_CARDS`.
- J2b must emit `Did<BecomeTarget>` on target choice, implement `ControllerOfTriggerArg` in `resolve.rs`
  (snapshot-first), hold a bare `MayOrElse` payment from the chooser (not the controller), and let
  `r701_6a` counter an ability on the stack. Until then the fixture only builds a definition.

## 2026-12-11

### Agreed with the user
- Job J4a = `plan-J4.md` J-B4-1..3 only (event, definition, layer-2 vocabulary); J4b..J4d are separate
  jobs. Orchestrator answers `answers-J4.md` override the plan where they differ: `GainControl`'s
  HOLDER is OBJECT (the permanent, the subject of "came under control"), `Layered::GainControl`
  carries `terms::PlayerId` (resolved when the effect is created, 608.2h), and the definition id is
  `110.2/come-under-control`. The untap *verb* is `Target::untap(self)` (J4b), not a free fn:
  `card_text::untap` is the {Q} symbol.
- CR quoted from `docs/MagicCompRules-20250919.txt`: 110.2 (`:615`), 613.1b (`:2945`), 613.5
  (`:2980`), 603.10d (`:2630`), 506.4 (`:2209`), 302.6 (`:1625`), 514.2 (`:2425`), 701.26b
  (`:3503`), 702.30a (`:4171`).
- `GainControl` has no `cause` yet (accepted plan §6 Q3): 613.5 applies the change automatically
  and `effects::ContinuousEffect` does not store the producing event. `duration` is not an `#[arg]`.
- Staged on purpose: J4a adds vocabulary only. Nothing announces or applies a control change yet —
  no event is emitted, no effect kind has a performer, and `with_layered`'s `GainControl` arm is a
  no-op until `Characteristics` gains a controller field in J4c.

### Changed
- `feat(vocabulary): add GainControl event for control changes (613.1b)` (`57e9234d`): new
  `events::GainControl` (object + player args, HOLDER = OBJECT, id `613.1b/gain-control`), mount,
  registration, event-id/restriction lists and the `event_args_tests` binding test.
- `feat(vocabulary): define COME_UNDER_CONTROL from enter and gain control (110.2, 613.1b)`
  (`7d3ae5ec`): new `COME_UNDER_CONTROL` definition (`ENTER | GainControl::OBJECT`), its
  `test_usage`, root re-export and `DEFINITIONS` entry. `Definition::<NoRoles>::event_by` is spelled
  out because `|` gives no expected type; the already-erased definition needs no `.into()`.
- `feat(vocabulary): add layer-2 control and untap vocabulary (613.1b, 701.26b)` (this commit; hash
  in `report-J4a.md`): `EffectKind::{GainControl, Untap}`, `Layered::GainControl(PlayerId)` and an
  exhaustive but behaviour-preserving no-op match arm in `with_layered`.
- Gate green before each commit: `just fmt`, `just clippy`, `just lint`; full `just test` once before
  this commit. No `#[allow]`, no `lele.toml` change.

### Touched outside the home area
- Shared vocabulary (additive): `crates/vocabulary/src/events/{mod,gain_control}.rs`,
  `definitions/{mod,come_under_control}.rs`, `constants.rs`, `lib.rs`,
  `terms/{effect_kind,layered}.rs`. Every branch builds on it; review on merge.
- Rule engine (owned by `verdigris-rule-engine` except the legality paths):
  `__legality_rules__/event_args_tests.rs` (home area), plus compile/registry fixes in
  `mtds/rules_plugin/register_messages_and_resources.rs`,
  `mtds/rule_registry/engine_ids_and_lists.rs` and the no-op arm in
  `mtds/characteristics/with_layered.rs`. Those branches should review on merge.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The temporary uncommitted `Cargo.toml`
  alias (orchestrator-set `skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- New public names: `events::GainControl`, `vocabulary::COME_UNDER_CONTROL`,
  `terms::EffectKind::{GainControl, Untap}`, `terms::Layered::GainControl(PlayerId)`.
  `GainControl::ID = "613.1b/gain-control"` and `COME_UNDER_CONTROL`'s id is
  `110.2/come-under-control` — both are registered.
- `Layered` gained a variant: every exhaustive match needs an arm. `with_layered.rs` has a no-op
  arm; J4c replaces it with the `cards::Controller` write. Do not treat that no-op as the CR model.
- `EffectKind` gained two variants; all engine matches have `_ => {}` catch-alls, so nothing
  performs them until J4b. `GainControl` is announced as `Did` by the layer diff in J4d, not by
  `r611_2a`; `Untap` reaches the existing `r701_26b` through J4b's performer.
- Known CR gaps, recorded in the new files' `# Notes`: no `cause` on `GainControl`; no controller
  write in layer 2 until J4c; no `Did` until J4d; echo's gain half needs `GainControl::PLAYER` in
  B3. No Datalog arm for the new definition (already unsupported).

## 2026-12-11

### Agreed with the user
- J2c: rename `BecomeTarget.spell_or_ability` → `targeted_by` (const `TARGETED_BY`) to end the
  ArgId collision with `AbilityContext::SPELL_OR_ABILITY`; card text and the ward closure accessor
  stay unchanged. The orchestrator approved the rename and, after the first diagnosis, approved a
  608.2n guard — then replaced that plan: revert the guard and instead reorder the resolution chain
  so the paid yes-branch runs (608.2c) before 608.2n removes the object from the stack.

### Changed
- `refactor(vocabulary): rename BecomeTarget role to targeted_by` (`66e67659`): 19 files across
  vocabulary and the rule engine's legality paths; all 29 const references and 8 field initializers
  renamed. `is_legal_target` now views the event through `EventWithSource` so `THIS`/`YOU` in target
  filters still resolve. Gate green before commit: 1975 passed, 33 skipped.
- `feat(rules): trigger ward on becoming a target and resolve its unless cost (702.21, 601.2c)`
  (this commit; hash in `report-J2c.md`): emit `Did<BecomeTarget>` on both target-choice paths, detect
  it inside `r601_2c_targets.rs`, despawn countered abilities, register the event, and add two
  MockGame ward tests. `r608_2_r608_2c_resolve` chains `wait_for_payment` before `resolve_effects`
  with a 608.2c/608.2n doc note; `r608_2n_graveyard` keeps the original condition plus a decision
  trace. Gate green before commit: 1977 passed, 33 skipped.
- Requested targeted runs green: `r603_4` (6), `fabricate` (3), `r608` (21), both ward tests.
  A proposed 2-line extension of the cumulative-upkeep pays test was tried and reverted: P2's pool
  is empty after the step change (`CannotPay`), so a faithful extension needs a mana source.

### Touched outside the home area
- Shared vocabulary (committed in the refactor): `events/become_target.rs`,
  `card_text/{replacements,restrictions}.rs`, `logic/{event_rule,restriction_filter}.rs`. Every
  branch builds on it; review on merge.
- Rule engine (owned by `verdigris-rule-engine` except legality paths): `__rules__/r601_2c_targets.rs`,
  `r603_3d_trigger_targets.rs`, `r701_6a_counter.rs`, `r608_2_r608_2c_resolve.rs`,
  `r608_2n_graveyard.rs`, `mtds/rules_plugin/{add_priority_action_systems,register_messages_and_resources}.rs`.
  Those branches should review on merge.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The orchestrator-set uncommitted
  `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- `BecomeTarget`'s role arg is now `ArgId("targeted_by")` (`TARGETED_BY`) and the derived closure
  accessor is `targeted_by()`; a hand-written `BecomeTargetRoles::spell_or_ability()` returns
  `TriggerArg(TARGETED_BY)` so printed ward text is unchanged. Any branch keying on the old
  `"spell_or_ability"` ArgId for this event must update.
- `Did<BecomeTarget>` is now written by both target-choice paths and registered as a message.
  A new private detector in `r601_2c_targets.rs` reads it; it is not a new `__rules__` file.
- `r608_2_r608_2c_resolve()` system order changed: `wait_for_payment` now precedes
  `resolve_effects`. Branches that patch this chain must rebase their hunks.
- Countering an `AbilityOnStack` now despawns it (608.2n); spells still go to their owner's graveyard.

## 2026-12-11

### Agreed with the user
- J4b follows `answers-J4.md`: the untap builder is the subject-first `Target::untap(self)` (the free
  `card_text::untap` name stays the `{Q}` symbol), the new controller is resolved to a
  `terms::PlayerId` when the effect is created, and `r611_2a` deliberately writes no
  `Did<GainControl>` — the J4d layer diff will own the announcement. No new user decision was needed.

### Changed
- `feat(effects): perform gain-control and untap effects and add their builders (613.1b, 701.26b)`
  (this commit; hash in `report-J4b.md`): `gain_control_of(..)` returns a `Lasting` whose duration is
  set by `.until_end_of_turn()`; `Target::untap(self)` returns an `Effect`; the performer resolves
  both kinds through `AnyEvent` (`Attempt<GainControl>` / `Attempt<Untap>`), GainControl passes the
  replacement pipeline, and `r611_2a` spawns a `ContinuousEffect` with
  `Layered::GainControl(player)` and no layer write yet. The pipeline system-count assertion moved
  77 → 78 for the added replacement system. Red first: the new performer test failed `0` vs `1`
  before the arms; full `just test` green afterwards (1980 passed, 33 skipped).

### Touched outside the home area
- Shared vocabulary (additive): `crates/vocabulary/src/card_text/{effects,mod}.rs`,
  `crates/vocabulary/src/logic/target.rs`; `gain_control_of` is also mounted in the rule engine's
  `src/effects/mod.rs` and `src/prelude/mod.rs` so fixture cards can use the bare builder. Both
  branches build on vocabulary; review on merge.
- Rule engine (owned by `verdigris-rule-engine` except legality paths):
  `__rules__/r611_2a_continuous_effects.rs`, `mtds/effect_performer/{perform,perform_continuous_effects}.rs`,
  `mtds/rules_plugin/{resolution_setup_pipeline,resolution_pipeline}.rs`, `src/rules/{any_event,effect_performer}.rs`.
  Those branches should review on merge. No legality path was touched.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The orchestrator-set uncommitted
  `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- New public builders: `vocabulary::card_text::gain_control_of`, `vocabulary::logic::Target::untap`.
  `AnyEvent` gained `GainControl` and `Untap`; both announce `Attempt` (the pipeline and `r701_26b`
  perform them). The GainControl replacement system is one extra system in the resolution chain.
- `r611_2a` now reads `Resolve<GainControl>` and spawns the `ContinuousEffect`, but writes no `Did`.
  `with_layered`'s no-op `GainControl` arm stays until J4c adds the `cards::Controller` write; do
  not treat the no-op as the CR model.
- The doc comments in `__rules__/r611_2a_continuous_effects.rs` now quote 613.1b, 613.5 and 514.2.
  CR doc comments in `card_text/effects.rs` and `logic/target.rs` were rejected by LELECORE015, so
  those files carry no comments; the CR quotes stay in the event and rule files.

### Agreed with the user
- J-B4-5 follows `answers-J4.md`: `cards::EnteredUnder` is the immutable 110.2 default; the
  layer pass (J-B4-6) starts from it so control returns when a control effect ends (514.2). No new
  user decision was needed.

### Changed
- `feat(cards): record the controller a permanent entered under (110.2)` (this commit):
  `vocabulary::terms::EnteredUnder(PlayerId)` is written alongside `Controller` on every permanent
  that enters the battlefield (`mtds/zone_lookup/enter_battlefield.rs`, both mock battlefield spawn
  sites). The `enter_battlefield` test asserts it. `just fmt`, `just clippy`, `just lint` clean;
  `just tp verdigris-rule-engine enter_battlefield`: 2 passed.

### Touched outside the home area
- Shared vocabulary (additive): `crates/vocabulary/src/terms/entered_under.rs` and `terms/mod.rs`;
  both branches build on vocabulary, review on merge.
- Rule engine (owned by `verdigris-rule-engine` except legality paths):
  `src/cards/mod.rs`, `mtds/zone_lookup/enter_battlefield.rs`,
  `mtds/mock_game_builder/spawn_game.rs`, `src/testing/__app__/mock_game_builder.rs`.
  Those branches should review on merge. No legality path was touched.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The orchestrator-set uncommitted
  `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- New public type `vocabulary::terms::EnteredUnder`, re-exported as `cards::EnteredUnder`. It is the
  110.2 default, not the current controller: read `Controller` for who controls a permanent now.
  Any permanent spawned directly with `Controller` but without `EnteredUnder` (spells on the stack,
  triggered objects) keeps its current behaviour; J4c's layer write only inserts `Controller` when
  it has a derived value, so those are unaffected.

### Agreed with the user
- J-B4-6 follows `answers-J4.md`: the layer pass starts from `EnteredUnder` (110.2), applies
  `Layered::GainControl(PlayerId)` in layer 2 (613.1b), and writes `cards::Controller` only when the
  derived value differs; `with_layered` replaces J4a's deliberate no-op. Per the orchestrator's
  608.2c answer, `Attempt<Untap>` from a resolving spell is resolved in the resolution pipeline as
  well as by the untap-step registration. No new user decision was needed.

### Changed
- `feat(rules): apply layer-2 control changes and add Act of Treason (613.1b, 701.26b)` (this
  commit; hash in `report-J4c.md`): `Characteristics` carries a derived `controller`, filled from
  `EnteredUnder` by `with_default_controller`; `r613_1_r613_4c_layers` inserts `Controller` when it
  differs, so control returns at 514.2. The real-card fixture `ACT_OF_TREASON` reads as its Oracle
  text and the new rule test asserts Controller P1 / EnteredUnder P2 / untapped while P1 still has
  priority, haste attack, and Controller P2 after cleanup. `Attempt::<Untap>::resolved_by(r701_26b)`
  is registered in `resolution_actions_pipeline`; the pipeline count assertion moved 78 → 82.
  Red first: the test failed with `Controller(P2)` before the layer write; full `just test` green
  afterwards (1981 passed, 33 skipped).

### Touched outside the home area
- Shared vocabulary (additive, already mounted by J4a): no vocabulary file changed in this job.
- Rule engine (owned by `verdigris-rule-engine` except legality paths):
  `src/cards/characteristics.rs`, `mtds/characteristics/{from_printed,with_layered}.rs`,
  `mtds/rules/characteristics.rs`, `__rules__/r613_1_r613_4c_layers.rs`,
  `mtds/rules_plugin/{resolution_actions_pipeline,resolution_pipeline}.rs`,
  `src/testing/mod.rs`, `src/testing/__fixtures__/cards/{act_of_treason.rs,mod.rs,all_cards.rs}`.
  Those branches should review on merge. No legality path was touched.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The orchestrator-set uncommitted
  `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- `cards::Characteristics` has a new `controller: Option<PlayerId>` field: every struct literal
  (`mtds/characteristics/from_printed.rs`, `mtds/rules/characteristics.rs`) sets it to `None` and the
  layer pass fills it. `rules::characteristics` also fills it from `EnteredUnder`, so callers asking
  for a permanent's controller get the current value. J4d must add the `Did<GainControl>` diff, 302.6
  and 506.4; this job deliberately writes no event for the change.
- `Layered::GainControl` now applies in `with_layered`; the J4a no-op and its "unchanged" assertion
  were replaced. The doc comment planned for the new field was rejected by LELECORE015 (comments are
  banned in `src/`), so the field name and the test carry its meaning.
- A resolving spell's `Attempt<Untap>` now reaches `r701_26b` in the `Resolution` set (the existing
  `StepStarted` registration remains). The untap is idempotent: only tapped permanents are untapped.
  `r701_26b`'s doc still records that `{T}`/`{Q}` costs bypass this pipeline.
- The Act of Treason test needs two `game.tick()` calls after the last pass: `r611_2a` spawns the
  continuous effect one frame after the spell resolves, and the layer pass writes `Controller` on the
  next frame. No player action or step change happens in those ticks.

### Agreed with the user
- Orchestrator follow-up on open question 1: one untap is one game event. The two `resolved_by`
  registrations were a defect; one resolver must serve both the 502.3 and 608.2c producers so one
  `Attempt<Untap>` yields exactly one `Did<Untap>`. No new user decision was needed.

### Changed
- `fix(rules): one untap resolver for both producers (701.26b, 502.3, 608.2c)` (this commit; hash in
  `report-J4c.md`): removed the `Attempt<Untap>` resolver from `resolution_actions_pipeline` and from
  the 502.3 chain, and registered it once with `.after(RuleSet::StepStarted).before(RuleSet::Cleanup)`,
  where both announcements reach the same reader. Pipeline count returned 82 → 78. Both the Act of
  Treason and 502.3 tests now assert exactly one `Did<Untap>` history row for the permanent. Trace
  evidence: before the fix one `Attempt` produced four `Resolve` reads; after it, one `Resolve` and
  one `Did`. Full `just test`: 1981 passed, 33 skipped.

### Touched outside the home area
- No shared vocabulary change in this fix.
- Rule engine (owned by `verdigris-rule-engine` except legality paths):
  `__rules__/{r613_1_r613_4c_layers,r502_3_untap,r701_26b_untap}.rs`,
  `mtds/rules_plugin/{add_step_started_systems,resolution_actions_pipeline,resolution_pipeline}.rs`.
  Those branches should review on merge. No legality path was touched.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The orchestrator-set uncommitted
  `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- `r701_26b_untap` now has one resolver registration, after `RuleSet::StepStarted`, serving both the
  untap step and resolving spells. Its doc comment no longer says the pipeline is "registered only
  for the untap step". Two trace lines (`untap resolved`, `untap did written`) stay in the rule.
- Branches that add another `Attempt<Untap>` producer need no new resolver: announce the attempt in
  any set before `Cleanup`; the single reader in `add_step_started_systems` will perform it.

## 2026-12-11

### Agreed with the user
- J4d is plan-J4's J-B4-7 only. Orchestrator answers override §6: `HOLDER = OBJECT`,
  `Layered::GainControl(terms::PlayerId)`, `DefinitionId("110.2/come-under-control")` and
  `victim.untap()` as `Target::untap(self)` (the last three landed in J4a–J4c). The accepted model is
  one `Did<GainControl>` written by the layer diff (613.5), not by `r611_2a`; no `cause` on the
  event. Two changes to one object in one tick collapse into the last one; the 514.2 revert is
  recorded at the next Cleanup (accepted).
- VRDG003 forbids a rule id in the leading doc paragraph unless the file name lists it, so 613.5
  and every cross-reference sit under `# See also` in `r613_1b`. VRDG004 cannot order against
  `r613_1_r613_4c_layers` by system type: eight instances in `Update` make a `SystemTypeSet`
  ambiguous and Bevy panics at schedule init, so the announcer is registered
  `.after(RuleSet::TurnEnd)` and reads the `Changed<Controller>` tick on the following frame. No
  lint config change.

### Changed
- `feat(rules): announce real control changes from the layer pass (613.1b, 613.5)` (`4a019285`):
  new `__rules__/r613_1b_control_changing_effects.rs` diffs `Changed<Controller>` after the layer
  pass, writes one `Did<GainControl>` per real change with the latest matching effect's duration,
  skips added controllers (110.2), logs at trace, and tests both directions with Act of Treason
  (one row for P1, one for P2 after cleanup). Mounted in `__rules__/mod.rs`, registered in
  `add_layers_systems.rs` (16 → 17 systems). `just fmt`, `just clippy`, `just lint` clean in hooks.
- `fix(rules): re-sicken and remove from combat on control change (302.6, 506.4)` (this commit):
  `r302_6` chains a reader of `Did<GainControl>` that inserts `SummoningSick`; `r506_4` chains
  gained permanents into its removal-from-combat list. The 302.6 test went red first (no
  `SummoningSick`) and is now green. The 506.4 test is
  `#[ignore = "needs an instant-speed control effect: 506.4"]` because Act of Treason is a sorcery
  (AGENTS rule 7). The registration-count test in `add_step_started_systems.rs` went 23 → 24 when
  302.6 became two chained systems. Full `just test`: 1983 passed, 34 skipped.

### Touched outside the home area
- Rule engine (owned by `verdigris-rule-engine` except legality paths): `__rules__/mod.rs`,
  `__rules__/{r613_1b_control_changing_effects,r302_6_summoning_sickness,r506_4_leaves_the_battlefield}.rs`,
  `mtds/rules_plugin/{add_layers_systems,add_step_started_systems}.rs`. No legality or datalog path
  touched; that branch should review on merge.
- No shared vocabulary change in this job. No `lele.toml`, `clippy.toml`, justfile or hook change.
  The orchestrator-set uncommitted `Cargo.toml` alias (`skip-worktree`) was never touched,
  staged or committed.

### Heads-up for other branches
- `Did<GainControl>` is now written once by `r613_1b` after the layer pass, for both taking and
  returning control; `r611_2a` still writes none. Triggers and definitions can read it.
- `r302_6` and `r506_4` read that message in the `StepStarted` set, so another producer of
  `Did<GainControl>` reaches both without edits.
- The announcer is `.after(RuleSet::TurnEnd)`, unordered against the last layer pass (ordering by
  system type panics with eight layer instances), so `record_did` sees its row one frame later.
- 506.4's ignored test waits for an instant-speed control effect; the production arm is written.

## 2026-12-11

### Agreed with the user
- Job J3a is B3-1..B3-3 of plan-J3 only; B3-4/B3-5 (echo keyword, fixture, echo tests) are the next
  job. plan-J3 §6 answers 1-6 accepted as written: `remember_step_start` lives in
  `history/__bevy_systems__/` and is registered in `add_step_started_systems`; `StepStart`/`Now` are
  `pub(crate)` at the crate boundary. "Your last upkeep" while your upkeep is going on is the
  previous one, keyed by turn number, not by skipping the newest record (order-independent).
- B1 (ward) and B4 (control change) landed before this job (HEAD `c7084d6a`); plan-J3's pointers
  were confirmed against the current tree. The `add_step_started_systems` count was 24 (B4's 302.6
  chain had already moved it from 23), so B3-3 takes it to 25.
- CR quotes: 702.30a (`docs/MagicCompRules-20250919.txt:4171`) and 603.4 (`:2577`). No CR difference
  recorded: this job adds vocabulary/history/wiring only; no card or keyword behaviour changed.

### Changed
- `feat(vocab): add the since-your-last-step window (702.30a)` (`8c4f662e`): new
  `Window::SinceBeginningOfYourLast(logic::Step)` and `Happened::since_the_beginning_of_your_last`.
  Includes a temporary compile-fix arm in `GameHistory::window_start` so the enum change compiles
  before the history model lands.
- `feat(history): remember step starts for last-step windows (702.30a)` (`762733ad`): `StepStart`
  and `Now`, `GameHistory.step_starts`, a turn-keyed `window_start` in the new delegate
  `mtds/game_history/window_start.rs`, and the `remember_step_start` `StepStarted` reader. Three new
  `window_start` unit tests in `game_history.rs` (in-your-upkeep vs not; no previous upkeep; another
  player's upkeep ignored). No existing test changed.
- `feat(rules): span the last-step window across turns (702.30a, 603.4)` (this commit):
  `eval_happened` resolves the controller as "you" and uses a `spans_turns` flag so Cast/Died/
  Provided scan earlier turns; `seqs_in_window` takes an optional turn; Datalog returns an explicit
  `Untranslatable`; `remember_step_start` is registered in `RuleSet::StepStarted` (count 24 → 25).
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1987 passed, 34 skipped). No new
  lint exemption in the banner.

### Touched outside the home area
- `crates/vocabulary/src/terms/{window,happened}.rs` — shared vocabulary, additive only (the `Window`
  enum gained one variant and `Happened` one builder). Every branch builds on vocabulary; no
  existing item changed.
- Rule-engine history/mtds/rules_plugin paths are as planned. Two lint-mandated shape fixes beyond
  the plan's literal diff: `window_start` moved to an `mtds/game_history/window_start.rs` delegate
  (LELECORE009), and the plan's `remember_step_start` test was omitted (LELEBEVYTEST001 forbids
  `#[cfg(test)]` under `__bevy_systems__/`). `Now`/`StepStart` live in `history/__basic__/structs.rs`
  (LELE020) as `pub` items in a private module, re-exported `pub(crate)`.
- No `lele.toml`, `clippy.toml`, justfile or hook change. The orchestrator-set uncommitted
  `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- `Window` gained a variant: any exhaustive match outside `game_history.rs::window_start` and
  `happened_holds.rs` must add an arm (both already updated).
- `RecordedEvent::seqs_in_window` now takes `Option<u32>` (`None` = all turns); callers passing a
  `u32` must wrap it in `Some(..)`.
- A `StepStart` is recorded for every step, including steps with no priority. The window is keyed
  by turn number, so recording order within a turn does not change "your last upkeep".
- Echo vocabulary/engine are not yet wired: B3-4 (keyword + fixture) and B3-5 (red tests) remain.
  Datalog legality does not model this window (explicit `Untranslatable`); intervening-if uses
  `eval`.

## 2026-12-11

### Agreed with the user
- Job J3b finishes echo: B3-4 (keyword + Pouncing Jaguar fixture) and B3-5 (three `MockGame`
  tests). The orchestrator settled the intervening-if body: `happened(THIS.provided(COME_UNDER_CONTROL)).since_the_beginning_of_your_last(UPKEEP)`,
  with no `controlled_by(YOU)`/`Filter::source()` subject. Reason (603.4): at both checks echo's
  `YOU` is `THIS`'s controller, so "controlled by you" is always true; 702.30a's "came under your
  control" is satisfied by the current controller. Recorded in the keyword's `# Notes`.
- The approved body's first spelling `(THIS & controlled_by(YOU))` cannot compile (`THIS` is a
  unit struct; the prelude's `controlled_by` is a `Filter`); the replan removed both instead of
  inventing another spelling. No new vocabulary block was added beyond B3a/B4.
- The gain-half test's P1 tail was dropped: test 1 already covers "no trigger at the next upkeep",
  and P1 never controls the Jaguar at P1's upkeep. 702.30a/603.4/118.12a/608.2d/514.2/613.1b/
  110.2 quoted from `docs/MagicCompRules-20250919.txt`.

### Changed
- `feat(vocab): add echo and the Pouncing Jaguar fixture (702.30a)`: new
  `keywords/r702_30a_echo.rs` (doc quotes 702.30a, `# See also` the two Karmic Guide rulings and
  702.30b under `# Errata`, `# Notes` the controller reasoning), `echo` re-exported through
  `keywords/mod.rs`, `card_text/keywords.rs` and `card_text/mod.rs`; the fixture lives in
  `vocabulary::testing::cards` and is re-exported through its mod/ALL_CARDS, with a `Card::from_reference`
  wrapper mounted in the rule-engine fixture tree (mod, re-exports, ALL_CARDS).
- `test(rules): cover echo's upkeep window, no-pay sacrifice and control return (702.30a)`:
  three new tests in `__rules__/r603_4_intervening_if.rs`. Test 1 casts Pouncing Jaguar, pays
  `{G}` by tapping a Forest at P1's first upkeep and asserts no trigger at a later upkeep; test 2
  checks 608.2d (no question, Jaguar sacrificed); test 3 uses Act of Treason, asserts the
  `Did<GainControl>` row for P2, then P2's upkeep trigger and payment. Gate green: `just fmt`,
  `just clippy`, `just lint`, `just test` (1990 passed, 34 skipped).
- Lint/clippy shape fixes: the 702.30a title and its quote are separate paragraphs
  (`too_long_first_doc_paragraph`), `GainControl` is backticked (`doc_markdown`), and 702.30b sits
  under `# Errata` with its own heading so VRDG003 checks its CR text verbatim (it otherwise
  swallowed the following Karmic Guide rulings). No `#[allow]`, no `lele.toml` change.

### Touched outside the home area
- `crates/vocabulary/src/keywords/`, `card_text/`, `testing/cards/` and their mod/ALL_CARDS files
  are shared: additive only (one new keyword fn, one new reference card, re-export lists). No
  existing item changed; every branch builds on vocabulary.
- `crates/rule-engine/src/testing/` fixture mounts are additive (`POUNCING_JAGUAR` wrapper plus
  mod/re-export/ALL_CARDS entries).
- No `lele.toml`, `clippy.toml`, justfile, hook or `Cargo.toml` change. The orchestrator's
  uncommitted `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- `keywords::echo(cost)` is a new keyword fn re-exported from `vocabulary::keywords` and
  `vocabulary::card_text::keywords`; a card fixture can now write `echo(cost![G])`.
- `POUNCING_JAGUAR` is a real test card in both fixture trees; `ALL_CARDS` counts its exports, so
  both lists were updated together.
- The gain-half test asserts a `Did<GainControl>` row for the returning controller before the
  next upkeep; if B4 changes the announcement frame, that assertion is the tripwire.
- Datalog legality still returns `Untranslatable` for the last-step window; 603.4 is checked by
  `eval`. No engine logic changed in this job.

### Gate evidence
- `just fmt` PASS (after `cargo fmt --all`), `just clippy` PASS, `just lint` PASS,
  `just test` PASS (1990 passed, 34 skipped). Pre-commit hooks (fmt/clippy/lint/no-Co-Authored-By/
  lele-config-guard) must pass on each commit. No background runs; no test over 60 s.

## 2026-12-11

### Agreed with the user
- Job R1 (user decision): a condition on an event role reads subject first, like the Oracle words
  ("deals combat damage to a player" -> the recipient is a player). Spelling:
  `recipient().is_a(player())`, with `ArgId::is_a` widened from `terms::CardType` to
  `impl Into<logic::Filter>`.
- Behaviour-preserving refactor: `impl From<terms::CardType> for logic::Filter` produces the same
  `logic::Condition` as the old `card_text::card_type(..).of(..)`. The six `.is_a(CardType)` call
  sites and the `is_a` assertion in `arg_id_tests.rs` stay unchanged; no CR rule, keyword behaviour
  or test scenario changed.

### Changed
- `refactor(vocabulary): read role conditions subject-first with is_a` (this commit; hash in
  `report-R1.md`): `ArgId::is_a` now takes `impl Into<logic::Filter>` and builds `what.into().of(self)`
  (`terms/arg_id.rs:31-34`); `impl From<terms::CardType> for logic::Filter` added beside the other
  `From` impls (`logic/filter.rs:43-47`); five sites now write `recipient().is_a(player())`
  (`keywords/r702_70a_poisonous.rs:26`, `r702_115a_r702_115b_ingest.rs:16`, `r702_112a_renown.rs:25`,
  `r702_164a_toxic.rs:26`, `testing/cards/scroll_thief.rs:8`). One equality assert added to
  `arg_id_tests.rs::test_usage`. Gate green: `just fmt`, `just clippy`, `just lint`, `just test`
  (1990 passed, 34 skipped).

### Touched outside the home area
- `crates/vocabulary/src/terms/arg_id.rs`, `src/logic/filter.rs`, four `src/keywords/` files and
  `src/testing/cards/scroll_thief.rs` are shared vocabulary (no branch owns it): one widened method
  signature, one additive `From` impl and five one-line spellings, no behaviour change.
- `crates/rule-engine/__legality_rules__/arg_id_tests.rs` (this branch's home): one assert added to
  `test_usage`; the assertion at `:47` in `builders_name_the_condition_on_the_argument` is unchanged.
- No `lele.toml`, `clippy.toml`, justfile, hook or `Cargo.toml` change. The orchestrator's
  uncommitted `Cargo.toml` alias (`skip-worktree`) was never touched, staged or committed.

### Heads-up for other branches
- `ArgId::is_a` is generic now (`impl Into<logic::Filter>`): `X.is_a(CardType::Land)` still compiles
  through the new `From` impl, and a role filter such as `player()` can be passed directly. No caller
  update is needed.
- The five keyword/card definitions spell the condition `recipient().is_a(player())`. The equality
  assert added to `arg_id_tests.rs::test_usage` is the tripwire if that spelling ever diverges from
  `player().of(recipient())`.

### Gate evidence
- `just fmt` PASS, `just clippy` PASS, `just lint` PASS, `just test` PASS (1990 passed, 34 skipped).
  Filtered run `just tp verdigris-rule-engine arg_id_tests`: 2 passed. No background runs; no test
  over 60 s. The `lele-rust-linter` fixture-Cargo.toml warnings in every command are pre-existing.

## 2026-12-12

### Agreed with the user
- Job A (decided with the user, behaviour-preserving refactor): `TypedTrigger::new` takes
  `impl Into<terms::Trigger>` and converts once inside; callers drop the redundant `.into()`.
  No new tests: the conversion site moved, the values produced are unchanged.

### Changed
- `refactor(vocabulary): TypedTrigger::new takes impl Into<Trigger>` (this commit; hash in
  `A-report.md`): `new` takes `impl Into<terms::Trigger>` and stores `trigger.into()`
  (`crates/vocabulary/src/terms/typed_trigger.rs:18`); the redundant outer `.into()` is removed
  at `typed_trigger.rs:49`, `:55` and `:61`, at `crates/vocabulary/src/terms/beginning_of.rs:14`
  (inner `players.into()` kept — that is the `impl Into<Players>` parameter's conversion), at
  `crates/vocabulary/mtds/filter/provided.rs:9`, and `crates/vocabulary/src/card_text/statics.rs:66`
  passes `filter` straight to `all`. `impl From<terms::TriggerEvent> for terms::Trigger` at
  `crates/vocabulary/src/terms/trigger.rs:11` makes every conversion unambiguous; no turbofish
  was added. Gate green: `just fmt`, `just test` (1990 passed, 34 skipped); commit hooks ran
  clippy/lint.

### Touched outside the home area
- All four edited Rust files are shared vocabulary (no branch owns it): one widened constructor
  signature plus four call-site spellings, no API removal and no behaviour change.
- `docs/branch-notes/verdigris-datalog.md` (this branch's record) gets this entry.
- No `lele.toml`, `clippy.toml`, justfile, hook or `Cargo.toml` change.

### Heads-up for other branches
- `TypedTrigger::new` accepts both `terms::Trigger` and `terms::TriggerEvent` directly; existing
  calls keep compiling. A caller that still passes `event.into()` compiles, but the explicit
  conversion is now redundant and can be dropped when that file is next touched.
- `statics::if_` still takes `impl Into<logic::Filter>`; only its body changed. No caller update.

### Gate evidence
- `just fmt` PASS, `just tp vocabulary provided` PASS (1 passed, 216 skipped), `just test` PASS
  (1990 passed, 34 skipped). No background runs; no test over 60 s. The `lele-rust-linter`
  fixture-Cargo.toml warnings in every command are pre-existing.

## 2026-12-12

### Agreed with the user
- Job B (decided with the user, behaviour-preserving refactor): `terms::ProtectionQuality::new`
  takes `impl Into<logic::Filter>` and converts once inside; the two keyword builders call it
  instead of wrapping by hand. No new tests: the conversion site moved, the values are unchanged.

### Changed
- `refactor(vocabulary): ProtectionQuality::new takes impl Into<Filter>` (this commit; hash in
  `B-report.md`): `new` at `crates/vocabulary/src/terms/protection_quality.rs:9-12` stores
  `quality.into()`; the explicit `.into()` is dropped at
  `crates/vocabulary/src/keywords/r702_11b_r702_11d_hexproof.rs:42` and
  `crates/vocabulary/src/keywords/r702_16b_r702_16c_r702_16d_r702_16e_r702_16f_protection.rs:111`.
  No `mtds/protection_quality/new.rs`: `new` stays inline (LELE032) and `src/terms` is a
  `no_tests` folder (`crates/vocabulary/lele.toml:145-148`), so no `test_usage` was added.
  `lele.toml` unchanged; the lint banner listed no new relaxations.

### Touched outside the home area
- All three edited Rust files are shared vocabulary (no branch owns it): one additive constructor
  plus two call-site spellings, no API removal, no behaviour change.
- `docs/branch-notes/verdigris-datalog.md` (this branch's record) gets this entry.
- No `lele.toml`, `clippy.toml`, justfile, hook or `Cargo.toml` change.

### Heads-up for other branches
- `ProtectionQuality::new` accepts both `logic::Filter` and anything `Into<logic::Filter>`; the
  tuple constructor still compiles, but passing `quality.into()` to `new` would now be redundant.
- No change to keyword behaviour, card output or the CR text quoted in the keyword files
  (702.11d at `docs/MagicCompRules-20250919.txt:3930`, 702.16a at `:3986`).

### Gate evidence
- `just fmt` PASS, `just tp vocabulary keyword_params` PASS (1 passed, 216 skipped),
  `just clippy` PASS, `just lint` PASS (no LELE diagnostics), `just test` PASS (1990 passed,
  34 skipped). No background runs; no test over 60 s (slowest 13.093 s). The pre-existing
  `lele-rust-linter` fixture-Cargo.toml warnings appear in every command.

## 2026-12-12

### Agreed with the user
- Job C (decided with the user, behaviour-preserving refactor): add an inline
  `terms::Continuous::new(all, modification)` and have the `mtds/all/*` builders call it instead of
  repeating the struct literal; the struct values are unchanged and no test is added.
- One builder was kept as an exception inside the leash: `counts_as` still builds the literal,
  because converting it makes its delegate body a rustfmt one-liner and LELECORE014 then requires
  inlining the method into `src/terms/all.rs` — outside this job's leash.

### Changed
- `refactor(vocabulary): Continuous::new for the all.* builders` (this commit; hash in
  `C-report.md`): `crates/vocabulary/src/terms/continuous.rs:13-24` gains `new`, using the existing
  `From<&terms::All> for logic::Filter` at `crates/vocabulary/src/logic/filter.rs:29-31`; 25 of the
  26 `mtds/all/*.rs` builders now call it. `mtds/all/counts_as.rs` is unchanged.
- No `test_usage` added: `crates/vocabulary/lele.toml:50-57` scopes that rule to `src/logic`, and
  `src/terms` is a `no_tests` folder (job B, `B-report.md:42-46`). No config file changed; the
  vocabulary "lele.toml relaxes rules (4)" lint banner is unchanged.

### Touched outside the home area
- All edited Rust files are shared vocabulary (no branch owns it): one additive constructor and
  25 call-site spellings; no API removed, no behaviour change.
- `docs/branch-notes/verdigris-datalog.md` (this branch's record) gets this entry.
- `DATALOG.md` and `docs/KEYWORDS.md` were already modified in the shared tree by other work (a
  Datalog reference-section rewrite and a keyword-checklist migration to the generated
  `.opencode/skills/propose-next-keywords/KEYWORDS.md`), not by this job or by `just test`; they
  were restored to HEAD with `git checkout --` and not committed.

### Heads-up for other branches
- `Continuous::new` is additive: any builder that wants an `all` filter with `as_long_as: None` may
  use it. The struct literal and `Continuous::as_long_as` are unchanged.
- Follow-up: inline `All::counts_as` in `src/terms/all.rs` under `#[rustfmt::skip]`, delete
  `mtds/all/counts_as.rs`, then switch the last builder to `new` — that job needs a leash including
  `src/terms/all.rs`.
- No change to card output, keyword behaviour or CR-quoted text.

### Gate evidence
- `just tp vocabulary all` PASS (29 passed, 188 skipped; run before the edits and on the final
  state), `just fmt` PASS, `just clippy` PASS, `just lint` PASS, `just test` PASS (1990 passed,
  34 skipped; 42.618 s total). No background runs; no test over 60 s. The pre-existing
  `lele-rust-linter` fixture-Cargo.toml warnings appear in every command.

## 2026-12-12

### Agreed with the user
- Job E is the follow-up recorded in job C's entry: inline `All::counts_as` in
  `crates/vocabulary/src/terms/all.rs` under `#[rustfmt::skip]` as a one-liner on
  `terms::Continuous::new`, delete `mtds/all/counts_as.rs`, and keep behaviour unchanged.
  `src/terms` is a `no_tests` folder, so the old `test_usage` cannot move with the method.

### Changed
- `refactor(vocabulary): inline All::counts_as on Continuous::new` (this commit; hash in
  `E-report.md`): `crates/vocabulary/src/terms/all.rs:108-114` drops the delegate shell from the
  `#[atomic_delegates] impl All` block and adds a `#[rustfmt::skip] impl All` block whose
  `counts_as` body is
  `terms::Continuous::new(self, definition.into().widened(logic::Condition::True))`;
  `crates/vocabulary/mtds/all/counts_as.rs` and its two lines in `mtds/all/mod.rs` are deleted.
  The old `test_usage` goes because the existing rule test
  `exalted_pumps_a_creature_that_attacks_alone_once_per_instance`
  (`crates/rule-engine/__rules__/r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs:268`) already
  asserts the resulting ability: TEST_ATTACK_ALONE
  (`all(creature() & controlled_by(YOU) & attacking()).counts_as(ATTACK_ALONE)`) gives each Bear
  attacking alone four exalted triggers. No new test (refactor).
- Gate green: `just fmt`, `just check-crate vocabulary` (clippy + lint), `just lint`, `just test`
  (1989 passed, 34 skipped; 42.790 s). The suite is one test fewer than job C's 1990 because the
  deleted `mtds/all/counts_as.rs` test_usage is gone. No `#[allow(clippy::…)]`, no `lele.toml`
  change.

### Touched outside the home area
- All edited Rust files are shared vocabulary (no branch owns it): one method inlined, one delegate
  file and its index lines removed. No API removed (`All::counts_as` keeps its path and signature),
  no behaviour change.
- `docs/branch-notes/verdigris-datalog.md` (this branch's record) gets this entry.
- No `lele.toml` / `clippy.toml` / justfile / hook / `Cargo.toml` change.

### Heads-up for other branches
- `mtds/all/` has no builder left with a `Continuous` struct literal: every `All` continuous
  builder goes through `terms::Continuous::new` now.
- `exalted_pumps_a_creature_that_attacks_alone_once_per_instance` is the coverage for
  `All::counts_as`; a future change to it should keep that test green.

## 2026-12-12

### Agreed with the user
- Job P1 makes the Datalog legality layer's Rust-evaluator fallback visible: one
  `bevy::log::trace!` per fallback (target `verdigris::datalog::fallback`, fields: restriction id,
  bound condition, produced fact `ADDED` or `WAIVED`) and one `debug!` summary per fact projection
  (counts and restriction ids, only when the count is > 0). Logging only, no behaviour change.

### Changed
- `chore(rule-engine): log Datalog legality fallbacks to the Rust evaluator` (this commit; hash in
  `report-P1.md`): `WAIVED` trace in `mtds/datalog_legality/untranslated_waiver.rs:38-46` (the
  untranslatable `Allow` condition answered by Rust), `ADDED` trace in
  `mtds/datalog_legality/pair_facts_for.rs:89-107` (the untranslatable restriction answered by
  Rust), and a summary at the end of `project_facts` (`project_facts.rs:94-108`) and of
  `pick_candidate_facts` (`pick_candidate_facts.rs:48,75,104,108-110`).
- Gate green, each run once in the foreground: `just fmt`, `just clippy`, `just lint`, `just test`
  (1989 passed, 34 skipped). No `#[allow(clippy::…)]`, no `lele.toml` change.

### Touched outside the home area
- None: only `crates/rule-engine/mtds/datalog_legality/` files and this note. No `lele.toml` /
  `clippy.toml` / justfile / hook / `Cargo.toml` change.

### Heads-up for other branches
- `RUST_LOG=verdigris::datalog::fallback=trace` (MockGame adds `LogPlugin` only when `RUST_LOG`
  is set) prints every fallback; `=debug` prints the per-projection summary. Both are off by
  default.
- No existing test produces a `WAIVED`/`ADDED` fallback fact through a projection, so the summary
  is not exercised by the suite; `untranslated_waiver::tests::test_usage` covers the trace. The
  summary reads the restriction id from the last tuple column of `WAIVED`/`ADDED` in the projected
  `Facts` (the only two fact producers are `pair_facts_for` and `pick_candidate_facts`).

## 2026-12-12

### Agreed with the user
- Job P1 follow-up, after the user accepted the first commit: guard the fallback summaries so the
  fact scan runs only when `verdigris::datalog::fallback` is enabled at DEBUG (a hot path
  otherwise). Open questions 1-3 of the first report stay as they are.

### Changed
- `perf(rule-engine): build the fallback summary only when debug is enabled` (this commit; hash in
  `report-P1.md`): `project_facts` wraps the `WAIVED`/`ADDED` scan and summary in
  `bevy::log::tracing::enabled!(target: "verdigris::datalog::fallback", bevy::log::Level::DEBUG)`
  (`project_facts.rs:94-111`); `pick_candidate_facts` computes the same check once
  (`pick_candidate_facts.rs:48`) and uses it in the summary condition (`:109`).
- Gate green: `just fmt`, `just test` (1989 passed, 34 skipped); `just check-crate
  verdigris-rule-engine` (clippy + lint) passed before the commit. No `#[allow(clippy::…)]`, no
  `lele.toml` change.

### Touched outside the home area
- None: only `crates/rule-engine/mtds/datalog_legality/{project_facts,pick_candidate_facts}.rs` and
  this note.

### Heads-up for other branches
- The `enabled!` path in this bevy version is `bevy::log::tracing::enabled!` with
  `bevy::log::Level::DEBUG`: `bevy_log-0.20.1/src/lib.rs:47-50` re-exports `tracing::{self, …, Level}`.
- In `pick_candidate_facts` the guard skips only the summary emission; its id pushes happen on an
  actual fallback, not per fact, so there is no hot-path iteration to skip there.

## 2026-12-12

### Agreed with the user
- Job P2 of the Datalog draft line (plan.md P2): one registry of every keyword constructor with a
  sample instance, plus a drift test. The list is a callback macro so P3 can generate one test per
  keyword from it.

### Changed
- `test(vocabulary): list every keyword with a sample instance` (this commit; hash in
  `report-P2.md`): new `crates/vocabulary/src/keyword_samples.rs` with the exported
  `for_each_keyword_sample!` callback macro (80 entries over the 79 `r702_*` modules; hexproof
  and hexproof_from are two entries), `all_samples()`, and the drift test comparing distinct
  `KeywordId`s in `all_samples()` against the `pub mod r702_` lines of `keywords/mod.rs`.
  Mounted as `pub mod keyword_samples;` in `lib.rs`. Gate green: `just fmt`, `just clippy`,
  `just lint`, `just test` (1992 passed, 34 skipped).

### Touched outside the home area
- `crates/vocabulary/src/lib.rs` (one mount line) and the new `keyword_samples.rs`; vocabulary is
  shared and owned by no branch. No keyword file body, `lele.toml`, justfile, hook or other crate
  touched.

### Heads-up for other branches
- P3 can write `for_each_keyword_sample!(callback);` in a test module of another crate: each entry
  expands to `name => logic::Keyword` with paths through `$crate`, verified from an external
  scratch crate (80 generated tests + registry test passed).
- A new keyword constructor must add one entry or `every_keyword_module_has_a_sample` fails:
  each `r702_*` file has exactly one `KeywordId`, so the count of distinct ids must stay at least
  the module count. `hexproof` and `hexproof_from` share `702.11/hexproof` (702.11d), so the check
  counts ids, not entries.



## 2026-12-12

### Agreed with the user
- Job P3 of the Datalog draft line (plan-P3.md): one generated test per keyword, from P2's
  single keyword list, asserting that every legality change a keyword makes translates to
  Datalog through the real compile path. No second keyword list, no new production delegate:
  the test helper calls `DatalogLegality::compile_card::<E>` directly.

### Changed
- `test(rule-engine): every keyword's legality changes translate to Datalog` (this commit; hash in
  `report-P3.md`): new `crates/rule-engine/__legality_rules__/keyword_translation_compile_tests.rs`,
  mounted in `__legality_rules__/mod.rs`. `vocabulary::for_each_keyword_sample!` drives a
  tt-muncher that emits one `#[test]` per sample (80); each builds a probe creature bearing the
  keyword and compiles it for 8 events (`Activate`, `Play`, `Cast`, `Attack`, `DeclareBlocker`,
  `MoveToZone`, `BecomeTarget`, `Destroy`), failing on `TranslationError::Untranslatable` instead
  of falling back to Rust. All 80 pass with no `#[ignore]`; the suite runs in 0.749 s (slowest
  single test 0.165 s). A temporary synthetic-keyword probe (an untranslatable
  `step_is(Upkeep)` restriction) confirmed the helper really fails on an untranslatable
  condition; it was removed before the commit. Gate green: `just fmt`, `just clippy`, `just lint`,
  `just test` (2072 passed, 34 skipped).

### Touched outside the home area
- None: only `__legality_rules__/keyword_translation_compile_tests.rs`,
  `__legality_rules__/mod.rs` (one mount line) and this note. No `lele.toml`, `clippy.toml`,
  justfile, hook or `Cargo.toml` change.

### Heads-up for other branches
- Adding a keyword to vocabulary auto-adds its test through P2's registry; a keyword whose
  legality cannot translate yet must get a debt arm above the default arm in
  `keyword_translation_tests!` with `#[ignore = "needs datalog: <untranslatable condition> rejected
  by <translator>.rs"]`, and that debt is paid by fixing the translator and deleting the arm.
- Only the 8 compiled events are guarded. A keyword that changes legality on another event is not
  seen by this suite until that event is added to the helper.

## 2026-12-12

### Agreed with the user
- Job P5-C1a (plan-P5.md Commit 1, first half): the Activate Datalog candidate becomes
  4-ary, `candidate(602.2/activate-ability, Permanent, Player, Ability)`; every other event keeps
  the 3-ary candidate. Plan §9 answer 2: Activate-only, not a general selector term.
- Per-ability waived/added facts go into Activate-specific relations
  `waived_activate(C, P, Ab, I)` and `added_activate(C, P, Ab, I)` (plan §4's recommended
  least-invasive option): the 3-term consumers (`waived/4`, `added/3`) and the Activate program
  that reads them stay unchanged, so this commit changes no verdict. Switching the program to the
  keyed relations is the next job (it touches `mtds/ruleset/base_rules.rs`).
- CR basis for keying by ability: 602.2 ("Only an object's controller (or its owner, if it doesn't
  have a controller) can activate its activated ability unless the object specifically says
  otherwise."), 602.5b ("If an activated ability has a restriction on its use (for example,
  "Activate only once each turn"), the restriction continues to apply to that object even if its
  controller changes.") and 602.5c ("If an object acquires an activated ability with a
  restriction on its use from another object, that restriction applies only to that ability as
  acquired from that object. It doesn't apply to other, identically worded abilities.").

### Changed
- `refactor(rule-engine): Datalog Activate candidates carry the ability index` (this commit):
  `candidate_for::<Activate>` emits the 4-ary head over `activated_ability(C, Ab)`;
  `DatalogLegality::activation_facts` projects `activated_ability`,
  `activation_permanent_symbols`, `activation_timing` and `activation_zone` for every visible
  object's zone-matching activated abilities (same ordered list and zone filter r602_2 uses);
  `pair_facts` projects Activate waivers per ability; `pair_facts_for` keys Activate waived/added
  rows by ability; `DatalogLegality::ordered_activated_abilities` is the one ability lookup now
  shared by r602_2 and the projection. Refactor, so no existing test changed and no behaviour test
  was added; the new `activation_facts` file has its required `test_usage`.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (2073 passed, 34 skipped).

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` (owned by `verdigris-rule-engine`):
  only the private `ordered_activated_abilities` helper is deleted and its single call site now
  calls `legality::DatalogLegality::ordered_activated_abilities`. No logic change.
- No vocabulary, `lele.toml`, `clippy.toml`, justfile, hook or `Cargo.toml` change.

### Heads-up for other branches
- The Activate candidate is now 4 terms. Code that matches `candidate` rows with a fixed 3-term
  pattern silently sees no Activate rows (frogmyr `Facts::matching` requires equal arity):
  `legal_actions` is the only such reader today and has no Activate branch yet; the next job adds
  it. Other events are unchanged.
- `waived_activate`/`added_activate` are projected but no program reads them yet; the Activate
  base program still consumes `waived/4` and `added/3`.

## 2026-12-12

### Agreed with the user

- The Activate legality program is keyed by ability: `violates(602.2/activate-ability, C, P, Ab, I)`, reading the Activate-specific `waived_activate(C, P, Ab, I)` and `added_activate(C, P, Ab, I)` projected by the previous job (plan P5, per-ability candidate). No verdict changes: this is still plumbing.
- `LegalActions` keeps not listing `ActivateAbility` (orchestrator order decision: it is listed in the last P5 job, after the Rust checks move to Datalog).
- The keyed card-side veto (an untranslatable card restriction evaluated in Rust) is appended in `legality_with_facts`, the one place that knows the 5-term verdict key, so it covers both the cached and the uncached Activate program without branching two program builders.

### Changed

- `refactor(rule-engine): Activate legality verdicts are per ability` (this commit): for `events::Activate` the `violates` head carries the ability index (`violates(E, C, P, Ab, I)`) and the waiver negation reads `waived_activate(C, P, Ab, I)` instead of `waived(E, C, P, I)`; `waiver_rules`, `compile_card_waivers` and `pair_facts_for`'s keyed rows are the only Activate waiver producers. `legality_with_facts` looks the verdict up by the event's ability argument and appends the keyed `added_activate`/`waived_activate` veto. Other events keep the 4-term `violates`/`waived` and 3-term `added`.
- `registry_base`'s `test_usage` now asserts the 5-term head and the `waived_activate` negation, and a new `activation_verdicts_are_keyed_by_ability` proves the {T} ability violates 602.5a while the non-tap ability does not, and that waiving ability 0 does not waive ability 1.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area

- Nothing outside the branch's home area; only `crates/rule-engine/mtds/datalog_legality/*` and this note changed.

### Heads-up for other branches

- Activate `violates` rows are now 5 terms; a reader matching the old 4-term pattern silently sees none (frogmyr `Facts::matching` requires equal arity). `legality_with_facts` is the only Activate verdict reader and reads the ability argument.
- `waived/4` and `added/3` no longer receive Activate rows. The generic card-side veto rules in `mtds/ruleset/base_rules.rs` and `build_program.rs` stay (shared by every event) but derive nothing for Activate; removing them would mean branching two more files for no verdict change.

## 2026-12-12

### Agreed with the user
- Job P5-C2 (plan-P5.md §3 and §6, plus the user decision that tap/untap state also moves):
  r602_2's yes/no activation checks become Datalog restrictions on `Activate`, each with its own
  `RestrictionId` in `events::activate`; the ability lookup, `permission` and `instructions_hold`
  (use limits, `only_if`) stay Rust. Mana payment stays Rust.
- Whether an ability is sorcery-speed, has {T} or {Q}, or is a mana ability is per-ability data
  (`activation_timing`, `activation_permanent_kind`, `activation_is_mana_ability`), not an event
  argument, so no `Condition` can read it. The four restrictions are written as hand-written
  `frogmyr::Rule`s with the per-ability verdict key `violates(602.2/activate-ability, C, P, Ab, I)`
  (the r601_2c precedent), not as `Restriction` conditions; card text is untouched.

### Changed
- `refactor(rule-engine): activation priority and controller checks are Datalog restrictions`
  (`644e7edd`): `r117_1b_activate_ability` (117.1b/117.2e, exempting mana abilities per 605.3a)
  and `r602_2_activate_ability` (602.2/108.4/108.4a: controller on the battlefield, owner
  elsewhere); `activation_is_mana_ability` is projected, `extend_activation_program` appends the
  hand-written rules to the Activate program and returns the ability index, and
  `legality_with_facts` turns derived verdicts into `Why::Restriction` reasons. The wrong 400.3
  citation in r602_2 is replaced by 108.4/108.4a.
- (this commit) `refactor(rule-engine): activation timing and tap/untap state are Datalog
  restrictions`: `r602_5d_activate_ability` (602.5d/307.5: main phase, empty stack, active player,
  sorcery-speed abilities only) and `r107_5_r107_6_permanent_symbols` (107.5/107.6/110.1: {T} on a
  tapped permanent, {Q} on an untapped one, either symbol off the battlefield);
  `activation_permanent_kind(C, Ab, tap|untap)` is projected. r602_2 now keeps only the ability
  lookup, `permission` and `instructions_hold`.
- Gate green for both commits: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` (owned by `verdigris-rule-engine`):
  the moved checks, their now-unused query fields and parameters, the 400.3 note, and one
  Datalog-reason assert added to each existing test that covered a moved rejection.
- `crates/vocabulary/src/events/activate.rs`: six new `RestrictionId` constants only
  (`NO_PRIORITY`, `NOT_CONTROLLER`, `SORCERY_TIMING`, `TAP_SYMBOL_ON_TAPPED`,
  `UNTAP_SYMBOL_ON_UNTAPPED`, `PERMANENT_SYMBOL_OFF_BATTLEFIELD`).

### Heads-up for other branches
- A `Condition` that can read per-ability facts does not exist yet. Adding one (a vocabulary
  variant) would let these four files become ordinary `Restriction`s and let card waivers
  ("activate as though ...") target their ids; until then, `compile_card_waivers` does not know
  the hand-written ids.
- `activation_facts` now projects `activation_is_mana_ability` (605.3a) and
  `activation_permanent_kind`; mana abilities are exempt from the sorcery-timing restriction.
- `legality_with_facts` reports a `Why::Restriction` for any derived `violates` row of the queried
  event key that is not already a known restriction, so a new hand-written rule needs no registry
  entry to become a reason.

## 2026-12-12

### Agreed with the user
- Job P5-C6 (plan-P5.md §5, Commits 6-7): the per-ability activation limits ("Activate only
  once each turn", "Activate only once") move from `r602_2`'s Rust `has_activated` check into
  Datalog, and an `only_if` the holds translator cannot express keeps the Rust `eval` with the
  P1 fallback trace. Quoted first: 602.5b, 602.5c, 400.7, 702.142a, 702.177a, 701.37a.
- 602.5b keys the restriction on the object: the `did_activate` view keeps the activating player
  as data, but the limit rule never joins it to the candidate player, so a control change does
  not reset the count. 400.7 falls out of the entity key: a zone move creates a new entity, so
  the new object has no activation rows.
- Monstrosity prints no use limit (701.37a: the second activation is legal and its effect does
  nothing). The brief asked for a rejection-reason assert in
  `monstrosity_adds_counters_and_marks_the_permanent_only_once`; adding a limit would knowingly
  differ from the CR, so the test asserts the second activation is not rejected instead.

### Changed
- `refactor(rule-engine): activation use limits are a Datalog restriction` (this commit):
  `activation_limit(C, Ab, once_each_turn|once)` is projected from `ActivationInstructions`,
  `did_activate(Turn, Seq, Permanent, Player, Ab)` from the recorded `Activate` rows, and
  `__legality_rules__/r602_5b_activate_ability` derives the two violations (`ONCE_EACH_TURN`,
  `ONCE`). `r602_2` no longer reads `instructions.limit`.
- The view emission was split out of `history_facts` into `history_views` (clippy's 100-line
  limit), and the `steeling_stance` test's opponent-upkeep priority scenario became its own
  test, `steeling_stance_forecast_out_of_turn_is_rejected_for_priority`, for the same reason.
- `only_if` is now attempted through `translate_holds`; on success the holds and a
  `violates(..., ONLY_IF)` rule join the Activate program, on failure `r602_2` keeps `eval` and
  logs at `verdigris::datalog::fallback`. Both real only_ifs fall back: boast is
  `happened(Provided)` (unsupported by `happened_holds`) and forecast is `step_is` (not
  translated by `translate_condition`).
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (2096 passed, 34 skipped).

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` (owned by `verdigris-rule-engine`):
  the limit check and the now-unused `TurnState` parameter are gone, `only_if` gained the
  fallback branch and trace, the doc notes were rewritten, three tests gained one
  Datalog-reason assert and one test was split.
- `crates/vocabulary/src/events/activate.rs`: three `RestrictionId` constants only
  (`ONCE_EACH_TURN`, `ONCE`, `ONLY_IF`).
- `has_activated` (`mtds/game_history/has_activated.rs`) now has no production caller; it stays
  (the leash does not include `mtds/game_history/`) and its `test_usage` still passes.

### Heads-up for other branches
- `extend_activation_program` now takes `&rules::Rules`; any other caller must pass it.
- `did_activate/5` and `activation_limit/3` are new relations; `history_views` is a new
  `DatalogLegality` delegate.
- An untranslated activation `only_if` is still a Rust decision: a legality restriction written
  for it would need `happened(Provided)`/`step_is` translation first.

## P5-C8: `LegalActions` lists activatable abilities
- `mtds/datalog_legality/pair_facts.rs`: when an activated ability's `only_if` does not translate (Datalog can't express it) and the Rust `eval` is false, projection now adds `added_activate(C, P, Ab, ONLY_IF)` with `verdigris::datalog::fallback` trace. This makes untranslatable-only_if visible to Datalog verdicts (same pattern as P1/C1a untranslatable restrictions).
- `mtds/datalog_legality/legal_actions.rs`: lists non-mana `Action::ActivateAbility { source, ability }` candidates for the viewer with Datalog verdict (Legal / Illegal(reasons)), using `DatalogLegality::legality` per candidate. Mana abilities not listed (separate `ActivateManaAbility` action).
- `__rules__/r602_2_activate_ability.rs`: removed the Rust `instructions_allow` only_if fallback; the Datalog verdict is now authoritative (projection supplies ADDED_ACTIVATE for untranslatable false cases). Added listing assertions to `boast_only_after_attacking_and_once_each_turn`.
- Gate: `just tp verdigris-rule-engine boast_only_after_attacking` GREEN (3rd run after 2 debug compiles); `r602` has 1 pre-existing-expectation failure (see report); `legal_actions` + `datalog_legality` green.

## 2026-12-12 (P6-1)

### Agreed with the user
- Job P6-1 (plan-P6.md Commit 1): an illegal cast must return the spell to the zone it came from, not always the hand (CR 601.2, 601.2a "from where it is (usually the hand)", 732.1 "If the action was casting a spell, the spell returns to the zone it came from"). Record the origin zone on the stack object at cast time; rollbacks move the spell back there. No silent hand fallback: missing `CastFromZone` is a bug, logged at `verdigris::732.1` warn, with today's hand rollback kept only as that safety net.

### Changed
- `fix(rule-engine): an illegal cast returns the spell to the zone it came from` (this commit): added `stack::CastFromZone(Entity)` (`crates/rule-engine/src/stack/__basic__/components.rs`, re-exported from `crates/rule-engine/src/stack/mod.rs`). `r601_2a_cast` captures `zones::InZone` before `zones::move_object` and inserts `CastFromZone(origin_zone)` on the moved stack object (`crates/rule-engine/__rules__/r601_2a_cast.rs:103-116`). `r601_2c_targets` (no-legal-targets rollback) and `r601_2h_pay` (cannot-pay rollback) read `CastFromZone` and move the spell back to that zone, with a `verdigris::732.1` warn + hand safety net only when the component is missing (`crates/rule-engine/__rules__/r601_2c_targets.rs:137-163`, `crates/rule-engine/__rules__/r601_2h_pay.rs:141-166`).

### Touched outside the home area
- `crates/rule-engine/src/stack/mod.rs`: re-exported `CastFromZone` (mount/export only).

### Heads-up for other branches
- Other illegal-cast rollbacks still hardcode HAND and are outside this job's leash: `crates/rule-engine/__rules__/r601_2g_mana_abilities.rs:67-83` (abandon cast / cannot pay after mana-ability window) and `crates/rule-engine/__rules__/r119_4_r119_8_pay_life.rs:80-95` (Phyrexian-life payment cannot be paid). Once a spell can be cast from a non-hand zone, these must also read `CastFromZone` to satisfy CR 732.1.
- The job asked for a comment on the missing-component fallback; `VRDG007` forbids comments in `__rules__` files, so the fallback is documented by the `verdigris::732.1` warn log and this note instead.

## 2026-12-12 (P6-1 follow-up)

### Agreed with the user
- User explicitly authorized extending P6-1 scope to the two rollbacks reported as outside leash: `r601_2g_mana_abilities.rs` and `r119_4_r119_8_pay_life.rs`.

### Changed
- `fix(rule-engine): every illegal-cast rollback returns the spell to its origin zone` (this commit): `r601_2g_mana_abilities.rs` and `r119_4_r119_8_pay_life.rs` now read `stack::CastFromZone` and roll illegal casts back to the origin zone (same `verdigris::732.1` warn + hand safety net as `r601_2c_targets`/`r601_2h_pay`), satisfying CR 732.1 for those rollback paths too.

### Touched outside the home area
- `crates/rule-engine/__rules__/r601_2g_mana_abilities.rs` and `crates/rule-engine/__rules__/r119_4_r119_8_pay_life.rs` (rule files; edited per explicit user instruction).

### Heads-up for other branches
- The P6-1 "other illegal-cast rollbacks still hardcode HAND" heads-up is resolved for the two named files; any future illegal-cast rollback must also use `CastFromZone`.

## 2026-12-12 (D2a)

### Agreed with the user
- Job D2a (plan-C9.md D2a, open question 6 decided): translate `StepIs` and `ActivePlayer(OwnerOf(card_arg))` so forecast's only_if is Datalog; add `ActivePlayer(ArgRef::OwnerOf(card_arg))` mirroring ControllerOf, joining `owner(C, Po), active(Po)`.

### Changed
- `feat(rule-engine): translate step_is and active owner to Datalog`: added shared `DatalogLegality::step_symbol(turns::Step)` inline helper (no duplicated match; `turn_facts.rs` now uses it) and translated `Condition::StepIs` -> `step(<sym>)` plus `Condition::ActivePlayer(OwnerOf(card_arg))` -> `owner(subject,H), active(H)` in `translate_condition.rs`. The OwnerOf guard accepts `AbilityContext::SPELL_OR_ABILITY` (forecast authoring arg) as well as the activation card arg. Forecast (702.57b, CR 702.57b) only_if now translates (activation_only_if_rules test flipped); boast (happened(Provided)) stays untranslatable (D2b). Steeling Stance forecast scenario tests green and the `verdigris::datalog::fallback` "only_if is not translatable" trace no longer appears for forecast.

### Touched outside the home area
- `crates/rule-engine/src/legality/datalog_legality.rs` (delegate shell for `step_symbol`; inside rule-engine but listed explicitly as allowed by brief).

### Heads-up for other branches
- `mtds/datalog_legality/translatable_restriction.rs` test_usage negative case changed from `step_is(Upkeep)` to `has::<Blocked>()` because StepIs is now translatable.
- Boast still falls back on happened(Provided) (D2b).

## 2026-12-12 (D2b)

### Agreed with the user
- Job D2b (plan-C9.md §D2b, report-D2a.md): translate `happened(Provided(..))` generally (not hard-coded to "508.3a/attack") so boast's only_if is Datalog. Per orchestrator correction: model faithfully (no stopgap), resolve definition events and join generic history `happened` rows; unsupported shapes return `Untranslatable` so Rust fallback + C8 `added_activate` fact remain safety net.

### Changed
- `feat(rule-engine): translate happened(provided) to Datalog` (this commit): `happened_provided_holds` (new delegated DatalogLegality method) handles `EventPattern::Provided` (OrMore(1)) by reading `definition.events()` and joining generic `happened(T,S,event,arg,subject)` rows scoped to `turn_number(T)`; subject binds to the candidate card for the `Is(SourceOf/Activate::PERMANENT/AbilityContext::SPELL_OR_ABILITY)` shape, else via `translate_subject_condition` (otherwise `Untranslatable`). Boast (CR 702.142a, "Activate only if this creature attacked this turn and only once each turn") now translates; `activation_only_if_rules` test flipped to assert the `happened(508.1a/attack, attacker, C)` hold. `boast_only_after_attacking_and_once_each_turn` stays green and the `verdigris::datalog::fallback` "only_if is not translatable" trace is gone. Cast-count body extracted to `happened_cast_count` (delegated) to satisfy pedantic line limits.

### Touched outside the home area
- `crates/rule-engine/src/legality/datalog_legality.rs` (delegate shells for the two new methods; inside rule-engine, allowed by brief).

### Heads-up for other branches
- Provided translation is intentionally conservative: only `OrMore(1)` existence; non-card-equality subject shapes that `translate_subject_condition` cannot express fall back to `Untranslatable` (Rust fallback).

## 2026-12-12 (D3)

### Agreed with the user
- Job D3 (plan-C9.md §D3): delete the dead `GameHistory::has_activated` (no production caller after P5-C6 moved activation use limits to Datalog).

### Changed
- `refactor(rule-engine): drop the unused has_activated` (this commit): removed `GameHistory::has_activated` shell (`crates/rule-engine/src/history/game_history.rs:27-33`), deleted `mtds/game_history/has_activated.rs`, and removed its mod/pub-use mount (`mtds/game_history/mod.rs`). No non-test callers existed (`grep -rn "has_activated" crates/` empty before deletion).

### Touched outside the home area
- None.

### Heads-up for other branches
- `GameHistory::has_activated` no longer exists; activation-use-limit checks are Datalog-only (`__legality_rules__/r602_5b_activate_ability.rs`).

## 2026-12-12 (D1-C0)

### Agreed with the user
- Job D1-C0 (approved plan-C9 §D1): additive vocabulary changes only for per-ability activation conditions; rule-engine compile-fix arms with `// D1-C1` where exhaustive matches broke. No behavior change intended.
- Follow-up (this turn): refactor `eval_with_proposal` to delegate groups into `Rules` methods to reduce length (behavior-preserving), per user instruction.

### Changed
- `feat(vocabulary): per-ability activation conditions (D1-C0, additive)`: added `Window::Ever` to `vocabulary::terms::Window` (for "once" / any-time). Added `Condition` variants in `vocabulary::logic::Condition`: `ControllerIs(ArgRef)`, `ActivationIsManaAbility(ArgId)`, `ActivationTiming(ArgId, Timing)`, `ActivationPermanentKind(ArgId, PermanentActivation)`, `ActivationLimitIs(ArgId, ActivationLimit)`, `ActivationWasUsed(ArgId, Window)`. Updated vocabulary condition mtds: `unsupported.rs` lists/untranslates the new variants. Rule-engine compile fixes: `window_start.rs` maps `Ever => 0` (`// D1-C1`, merged arms), `eval_happened.rs` treats `Ever` as spanning turns, `happened_holds.rs` returns Untranslatable for `Ever` with debug log.
- Refactor (behavior-preserving, delegated shells in `crates/rule-engine/src/rules/rules.rs` + mtds bodies): added `eval_turn_condition`, `eval_zone_condition`, `eval_count_condition`, `eval_event_condition` (and kept `eval_activation_condition`) to move grouped arms out of `mtds/rules/eval_with_proposal.rs`; `eval_with_proposal.rs` now delegates those groups. Added mtds files: `eval_turn_condition.rs`, `eval_zone_condition.rs`, `eval_count_condition.rs`, `eval_event_condition.rs`, `eval_activation_condition.rs` (body logs to `verdigris::602.2` “D1-C1: activation condition not evaluated yet”, returns false). `just tp vocabulary condition` passed (27 passed); `cargo fmt` clean.

### Touched outside the home area
- `crates/vocabulary/src/logic/condition.rs`, `crates/vocabulary/src/terms/window.rs`, `crates/vocabulary/mtds/condition/unsupported.rs` (shared/additive).
- Rule-engine: `src/rules/rules.rs`, `mtds/rules/mod.rs`, `mtds/rules/eval_with_proposal.rs`, new `mtds/rules/eval_{activation,turn,zone,count,event}_condition.rs`, `mtds/game_history/window_start.rs`, `mtds/rules/eval_happened.rs`, `mtds/datalog_legality/happened_holds.rs`.

### Heads-up for other branches
- `vocabulary::Condition`/`Window` gained variants (additive). Activation/ControllerIs conditions return false/untranslated until D1-C1. `eval_with_proposal` was refactored into delegates; ordering in `rules.rs` was adjusted (may leave LELE027 ordering nits elsewhere in that impl). `cargo clippy -p verdigris-rule-engine` currently fails due to pre-existing `too_many_lines` in `mtds/rules/eval_happened.rs` (103/100); `just lint` reports LELE027/other issues in `rules.rs` related to method ordering from this refactor.

## 2026-12-12 (D1-C0 retry)

### Agreed with the user
- Retry of the same uncommitted D1-C0 change set (no user decision changed): make `just fmt`/`just clippy`/`just lint` green, then `just test` once and commit. The vocabulary additions stay as they were.
- Orchestrator hypotheses confirmed by the lint/clippy diagnostics: of the four grouped extractions, only `eval_event_condition` and `eval_zone_condition` are "a single simple match" (LELECORE014 says inline and delete); `eval_turn_condition` and `eval_count_condition` were legitimate delegates missing only `test_usage`. Clippy measured `eval_with_proposal` at 106/100 with zero groups extracted, so exactly one group is required.

### Changed
- `feat(vocabulary): per-ability activation conditions`: final gate-green shape of the same additive change set. Extractions kept: `eval_activation_condition` (needed for the new variants) plus `eval_count_condition` (the one group needed to keep `eval_with_proposal` under 100 lines). Folded back into `eval_with_proposal`: the `eval_turn_condition`, `eval_zone_condition` and `eval_event_condition` groups; their mtds files, delegate shells and mod mounts were deleted. Added `test_usage` to both remaining delegate files. `rules.rs` now keeps all `pub` shells before all `pub(crate)` shells and puts the new `pub(crate)` shells in the existing `#[atomic_delegates]` pub(crate) block (LELE027/LELE032 clean). `eval_happened.rs` imports `vocabulary::terms::Window` so the `Ever`-aware `spans_turns` check stays on one line (100/100, no `#[allow]`). No `lele.toml`, `clippy.toml` or other config was touched.

### Touched outside the home area
- Same paths as the D1-C0 entry: `crates/vocabulary/src/logic/condition.rs`, `crates/vocabulary/src/terms/window.rs`, `crates/vocabulary/mtds/condition/unsupported.rs`; `crates/rule-engine/src/rules/rules.rs`, `mtds/rules/mod.rs`, `mtds/rules/eval_with_proposal.rs`, `mtds/rules/eval_activation_condition.rs`, `mtds/rules/eval_count_condition.rs`, `mtds/game_history/window_start.rs`, `mtds/rules/eval_happened.rs`, `mtds/datalog_legality/happened_holds.rs`, and this branch note.

### Heads-up for other branches
- `eval_with_proposal` keeps two delegate groups only (`eval_activation_condition`, `eval_count_condition`); `eval_turn_condition`, `eval_zone_condition` and `eval_event_condition` are no longer separate methods. Activation/ControllerIs conditions still return false / untranslated until D1-C1. `just fmt`, `just clippy`, `just lint` and `just test` are all green (2102 passed, 34 skipped); the earlier clippy/lint failures in the previous entry are resolved.

## 2026-12-12 (D1-C1)

### Agreed with the user
- Job D1-C1 (plan-C9 §D1 "Datalog translation (per new variant)" / "Rust eval (per new variant)"; report-D1-C0): evaluate and translate the six per-ability activation `Condition`s. No rule rewrites (C2) and no vocabulary changes. Rule-side only — card text unchanged.

### Changed
- `feat(rule-engine): evaluate and translate per-ability activation conditions` (this commit): `mtds/rules/eval_activation_condition.rs` now reads the ability through `DatalogLegality::ordered_activated_abilities` at the event's ability index and answers IsManaAbility / Timing / PermanentKind / LimitIs from its printed cost, timing and instructions; `ActivationWasUsed` scans recorded `Activate` history rows grouped by `(turn, seq)` and keyed by permanent + ability index (`ThisTurn` compares the current turn, `Ever` accepts any turn; 400.7: a new object is a new entity, so its history does not carry over); `ControllerIs` compares the subject's `cards::Controller` with the resolved player arg. The shell in `src/rules/rules.rs` and the delegate call in `eval_with_proposal.rs` now pass the event and viewpoint. Kept a permanent `verdigris::602.2` trace on the history lookup.
- New delegated translator `mtds/datalog_legality/translate_activation_condition.rs` (shell in `src/legality/datalog_legality.rs`, mounted in `mtds/datalog_legality/mod.rs`) emits the already-projected facts with `Ab` bound to the Activate candidate's 4th term: `activation_is_mana_ability(C, Ab)`, `activation_timing(C, Ab, Sym)`, `activation_permanent_kind(C, Ab, Sym)`, `activation_limit(C, Ab, Sym)`, `did_activate(T, S, C, AP, Ab)` (+ `turn_number(T)` for `ThisTurn`, none for `Ever`), and `controller(C, P)` (card first — matches `entity_facts.rs` and r602.2). `translate_condition.rs` delegates all six variants to it.
- `mtds/datalog_legality/happened_holds.rs`: `Window::Ever` is now translated with no `turn_number(T)` join (no turn constraint) instead of returning `Untranslatable`; `SinceBeginningOfYourLast` and `ThisCombat` stay untranslatable.
- Tests: `eval_activation_condition.rs` `test_usage` + three behaviour tests (per-ability facts, ControllerIs, recorded activations) using Llanowar Elves, Disowned Ancestor, Hateflayer, Usher of the Fallen and Hazard of the Dunes; `translate_condition.rs::activation_conditions_translate_to_projected_facts` asserts the literal shape of all six variants; `happened_holds.rs::happened_ever_has_no_turn_constraint`. No scenario tests changed. `just tp verdigris-rule-engine 'eval_activation_condition|translate_condition|happened_holds'`: 16/16 green.

### Touched outside the home area
- None outside `crates/rule-engine` (`mtds/rules/`, `mtds/datalog_legality/`, `src/legality/`, `src/rules/rules.rs` shells) and this branch note.

### Heads-up for other branches
- The six conditions now have a Rust answer and a Datalog translation, but the five hand-written activation rule files still own their verdicts; C2 flips them to ordinary `Restriction`s and wires `restrictions_for::<Activate>()`. `ActivationLimitIs(...Unlimited)` and `ActivationWasUsed` with `SinceBeginningOfYourLast`/`ThisCombat` are explicitly `Untranslatable` (no projected fact / no window mapping). `just fmt`, `just clippy`, `just lint` and `just test` are all green (2108 passed, 34 skipped); `lele.toml` banner unchanged.

## 2026-12-12 (D1-C2 + C3)

### Agreed with the user
- Orchestrator decisions (plan-C9): Q3 one `Restriction` per id (fold forbidden cases with `|`, so `illegal_reasons` emits the id once); Q8 keep ONLY_IF as-is (per-card condition via `extend_activation_program` + fallback fact). Convert the five hand-written activation rule files, wire `restrictions_for::<Activate>()`, and delete the hand-written frogmyr extensions while keeping the ADDED_ACTIVATE bridge. C3 proof red-first: extend one existing r602_2 scenario for the Rust `illegal_reasons` path; the waiver path is an ignored test because no fixture card waives these ids.

### Changed
- `d07f5cf0` — `refactor(rule-engine): activation checks are ordinary Restrictions`: the five `__legality_rules__` activation files now return `Vec<rules::Restriction>` with `forbid(..).citing(..)` in the `r602_5a` style: 117.1b NO_PRIORITY (1), 602.2 NOT_CONTROLLER (1, both 108.4/108.4a cases folded), 602.5d SORCERY_TIMING (1, three timing cases folded), 107.5/107.6/110.1 (3), 602.5b (2). 348 lines of hand-written frogmyr rule functions removed; CR quote doc comments kept. Shape/translation tests rewritten in the same style; facts-based behaviour tests preserved by translating the restrictions locally.
- `restrictions_for.rs` aggregates all nine Activate restrictions; `extend_activation_program.rs` drops the five hand-written `program.rules.extend` lines and keeps ONLY_IF and the ADDED_ACTIVATE bridge. `registry_rules.rs` now translates activation restrictions from the raw condition (matching `registry_base.rs`), fixing a log-proved `holds_N` name collision that gave false violate facts once more than one restriction was wired; `legality_with_facts.rs` keeps a structured verdict trace; `registry_base.rs` test count 1 → 9.
- C3: extended `scavenge_cannot_be_activated_at_instant_speed` with a Rust-path `illegal_reasons` assertion (RED before the rewrite); added an `#[ignore = "needs a card that waives an activation restriction: 602.5d/sorcery-timing"]` test because no fixture card waives any of the eight ids. Targeted tests 68/68, `just test` 2112 passed / 35 skipped; fmt, clippy, lint green; no config or hook edit.

### Touched outside the home area
- `__rules__/r602_2_activate_ability.rs`: one existing scenario test extended, one ignored waiver test added. `docs/branch-notes/verdigris-datalog.md`: this entry. No vocabulary or other crate changes.

### Heads-up for other branches
- Activation verdict ids are unchanged, but all eight are now visible to `Rules::legal`/`illegal_reasons` and to card waivers, not only to the Datalog path. `registry_rules` and `registry_base` still translate restrictions twice into one program; activation shapes now agree, but a future non-activation condition whose `bind` differs from `bind_legality_shape` could reintroduce colliding `holds_N` names. The waiver-path proof remains ignored until a card that waives an activation restriction exists.

## 2026-12-12 (P6-2)

### Agreed with the user
- P6-2 (plan-P6.md Commit 2 / §3; decisions in plan.md): add 702.34a flashback as a Datalog `Allow` waiver on `events::cast::NOT_IN_HAND` (condition: spell is in its caster's graveyard and is an instant or sorcery). Keep `NOT_IN_HAND` id stable, re-cite 601.2 "usually the hand" / 601.3. Cost is carried as keyword data only (no cost selection / no exile replacement). v1 infers flashback when cast from graveyard; explicit alternative-cost field on `Action::Cast` (601.2b announce) is a planned follow-up (UI-branch touch). No Action::Cast shape change.

### Changed
- `crates/vocabulary/src/keywords/r702_34a_flashback.rs`: new `flashback(cost: logic::Cost)` keyword (from_params) quoting 702.34a in full. First static ability only: `Allow` waiver on `events::cast::NOT_IN_HAND` for `Cast::SPELL` when in caster's graveyard and the spell is an instant or sorcery. Notes record the v1 inference / 601.2b follow-up / two-alternative-costs-from-one-zone limit.
- `crates/vocabulary/src/keywords/mod.rs`, `crates/vocabulary/src/keyword_samples.rs`: module + re-exports + sample (`flashback(cost![2, U])`) so the generated keyword translation compile test covers it (passes).
- `crates/vocabulary/src/events/cast.rs`: re-cited `NOT_IN_HAND` to CR 601.2 "usually the hand" / CR 601.3 (id unchanged).
- `crates/rule-engine/__legality_rules__/r601_2a_cast.rs`: note that `NOT_IN_HAND` is the 601.2 default and waivable by 601.3 / 702.34a; extended NOT_IN_HAND translation test with graveyard cases (Think Twice in owner's graveyard is not a violation, non-flashback graveyard card still is, opponent's graveyard flashback is not waivable for the caster).
- `crates/vocabulary/src/testing/cards/think_twice.rs` + vocab cards mod/all_cards/testing re-exports, and `crates/rule-engine/src/testing/__fixtures__/cards/think_twice.rs` + fixture mounts/all_cards/testing re-exports: Think Twice ({1}{U} Instant, draw a card, flashback {2}{U}).

### Touched outside the home area
- `crates/vocabulary/` (keyword, event citation, keyword sample, test card). `crates/rule-engine/__legality_rules__/` and `crates/rule-engine/src/testing/__fixtures__/` (test + fixture wiring). No `__rules__` / Datalog engine code changed.

### Heads-up for other branches
- KEY CHECK (113.6 / 113.6b): flashback's graveyard permission "functions while the card is in a player's graveyard" (702.34a) and 113.6b states abilities that state which zones they function in function only from those zones. Engine today does not zone-filter `Rules::mods()`/`characteristics()` reads (definitions/keywords are read regardless of zone) and `compile_rules` compiles waivers for every entity with a CardDefinition; runtime `waiver_rules` resolves the spell arg. So the graveyard card's waiver is already read/compiled with no code change. The condition itself constrains to graveyard (`is_in(GRAVEYARD.of(Cast::CASTER))`), which is correct for this case; a general 113.6 zone-function filter was NOT added (would be broader than this job and not needed for correctness of this waiver).
- Flashback cost is not paid/selected and there is no "if flashback cost was paid, exile instead" replacement yet (P6-3/P6-4). v1 has no Action::Cast alternative-cost field; explicit 601.2b announce choice is a follow-up. `just test` 2114 passed / 35 skipped. `just lint` was blocked in this environment by cargo parse errors in the cached lele-lint git checkout test-crate manifests (not caused by this change); clippy/fmt/test green.

## 2026-12-12 (P6-3)

### Agreed with the user
- P6-3 (plan-P6.md Commit 3 / §4, USER DECISION overrides plan): do NOT change `Action::Cast` (no `alternative` field; UI branch shares it). v1 infers: a spell cast from a graveyard whose flashback permission applied uses the flashback cost. Alternative cost is data readable by Rust (`terms::AlternativeCost { id, cost, from }`) carried by the flashback keyword and read through `CardDefinition::alternative_cast_cost_from` (never by matching the keyword's closure). At cost lock-in (`r601_2c_targets.rs`, both UnpaidCost insertion sites) Rust picks the flashback cost when `CastFromZone` is a graveyard and the card has that alternative for that zone; it inserts `stack::CastWithAlternativeCost(alternative)` on the spell. 118.9c: spell's mana cost (mana value) unchanged (only `UnpaidCost` mana differs). Where Think Twice goes after resolving is P6-4 (not asserted).

### Changed
- `crates/vocabulary/src/terms/alternative_cost.rs`: new `AlternativeCost { id: terms::KeywordId, cost: logic::Cost, from: terms::ZoneName }` (CR 118.9 alternative cost data).
- `crates/vocabulary/src/terms/mod.rs`: exports `AlternativeCost`.
- `crates/vocabulary/src/keywords/r702_34a_flashback.rs`: stores `AlternativeCost` (id/cost/from=Graveyard) as keyword params (was bare cost); Notes updated to record P6-3 cost selection.
- `crates/vocabulary/src/logic/card_definition.rs` + `crates/vocabulary/mtds/card_definition/alternative_cast_cost_from.rs` + `crates/vocabulary/mtds/card_definition/mod.rs`: `CardDefinition::alternative_cast_cost_from(zone)` reads the alternative cost from keyword data.
- `crates/rule-engine/src/stack/__basic__/components.rs` + `crates/rule-engine/src/stack/mod.rs`: `CastWithAlternativeCost(terms::AlternativeCost)` marker component.
- `crates/rule-engine/__rules__/r601_2c_targets.rs`: at cost lock-in picks graveyard alternative cost and inserts marker; targeted-spell path reads marker for mana. Two red-first tests (new scenario; checked r601_2c_targets / r601_2a_cast / r601_2h_pay for existing graveyard-cast coverage — none): flashback cast from graveyard pays {2}{U} (not {1}{U}), pool empty, marker has flashback id/from, draw on resolution; insufficient mana ({1}{U} for {2}{U} flashback) is rejected and Think Twice returns to graveyard (732.1 / P6-1 rollback).

### Touched outside the home area
- `crates/vocabulary/` (term, keyword data, CardDefinition accessor) and `crates/rule-engine/src/stack/` (marker). No `Action::Cast` shape change.

### Heads-up for other branches
- `Action::Cast` still has no alternative-cost choice (v1 inference only). A card with two alternative costs usable from the same zone is ambiguous until Action::Cast carries an explicit choice (601.2b/118.9a). "Flashback cost was paid" is recorded as `CastWithAlternativeCost` on the stack spell (id = 702.34a/flashback keyword id); P6-4 should use this marker for the exile-instead replacement (702.34a second static ability). 601.2f/118.9c respected: only `UnpaidCost` mana is the alternative cost; the spell's mana cost/mana value is unchanged.

## 2026-12-12 (P6-4)

### Agreed with the user
- P6-4 (plan-P6.md Commit 4 / §5): implement 702.34a's second static ability as a replacement effect on the flashback keyword. "If the flashback cost was paid, exile this card instead of putting it anywhere else any time it would leave the stack" (CR 702.34a, second static ability). 614.1a "instead" replacement; 614.6 replaced event never happens; 113.6b ability states zones it functions in (stack). No Datalog translation for the new condition (replacements are not Datalog-translated today; `replacements()`/`r614` evaluate conditions via Rust `answers.eval`). Card text unchanged.

### Changed
- `crates/vocabulary/src/keywords/r702_34a_flashback.rs`: second static ability added as a `Modification::Rule(Change::Instead)` on `Target::event::<MoveToZone>()`, holder `MoveToZone::OBJECT`. When: event is a `MOVE_TO_ZONE` of the object AND from-zone is `STACK` AND to-zone is not `EXILE` AND `Condition::PaidAlternativeCost(702.34a/flashback)` holds for the object. Then: exile the object (`MoveToZone::OBJECT.exile()`). Stored as a top-level Rule (not a Continuous wrapper) so `Rules::changes()`/holder_changes expose it to the replacement pipeline.
- `crates/vocabulary/src/logic/condition.rs` + `crates/vocabulary/mtds/condition/unsupported.rs`: new `Condition::PaidAlternativeCost(terms::KeywordId)` ("subject was cast with the named alternative cost", CR 118.9/702.34a). Datalog-unsupported (explicit `unsupported` arm); no other condition mtds needed (defaults handle it).
- `crates/rule-engine/mtds/rules/eval_with_proposal.rs`: Rust eval for `PaidAlternativeCost` reads `stack::CastWithAlternativeCost` on the subject entity and compares the id.
- `crates/rule-engine/mtds/rules/replacements.rs`: static-source lookup now considers sources on `STACK` as well as `BATTLEFIELD` (113.6b / 702.34a "functions while the card is on the stack").
- `crates/rule-engine/__rules__/r601_2c_targets.rs`: extended P6-3's `casting_a_flashback_spell_from_graveyard_pays_flashback_cost` to assert the resolved Think Twice is in EXILE (not graveyard). Added `casting_a_flashback_spell_from_graveyard_and_countering_it_exiles_it` (Cancel counters flashback-cast Think Twice => exiled, not graveyard). Added `casting_think_twice_from_hand_puts_it_into_graveyard` (normal hand cast still goes to graveyard).

### Touched outside the home area
- `crates/vocabulary/` (keyword, condition enum + unsupported datalog). `crates/rule-engine/mtds/rules/` (eval + replacement source lookup). No replacement rule file (`r614`) needed a condition arm; the condition is evaluated generically by `Rules::eval_with_proposal`.

### Heads-up for other branches
- `Condition::PaidAlternativeCost` is Rust-eval only (not Datalog-translatable). This is fine because MoveToZone replacements are applied via `r614`/`replacements()` using `answers.eval`, not via Datalog legality translation.
- `replacements()` now finds static sources on STACK too (narrow 113.6b enabler). It still does not consult a general "which zones this ability functions in" model; a future 113.6 zone-function filter would be the general solution.
- The flashback replacement is a top-level `Modification::Rule` in keyword abilities (not wrapped in `Modification::Continuous`). This matches how `changes()` exposes rules; wrapping as Continuous would require `changes()` to unwrap, which would also affect existing Continuous-wrapped keyword replacements (e.g. umbra armor) and caused a regression when attempted.
- Umbra-armor regression guard: a failed `just test` run during development showed `umbra_armor_removes_all_damage_when_it_replaces_a_destroy` failing when `changes()` was experimentally changed to unwrap Continuous (reverted). After reverting, full `just test` passed (2119 passed, 35 skipped). The extended "pays flashback cost" test hit the 3-run cap during diagnosis (2 pre-fix red runs + 1 post-fix code change) so it was not re-run by name after the final fix; the countered-flashback test (same mechanism) passed post-fix and full `just test` passed.

## 2026-12-12 (P7-1)

### Agreed with the user
- P7-1 (plan-P7.md Commit 1, plan.md "P7p done" decisions): represent mana-cost increases/reductions as COST-SHAPED `logic::Cost` deltas (colored components kept, not generic-only) on `Change`; "for each [X]" is a `terms::Count` (Datalog `Count`/filter count) carried on the reduction; Rust will fold them per 601.2f/118.7 in P7-2. Vocabulary/builders only in this job, no engine behaviour.

### Changed
- `crates/vocabulary/src/terms/change.rs`: new `Change::CostIncrease { mana: logic::Cost }` and `Change::CostReduction { mana: logic::Cost, per: Option<terms::Count> }` (keeps `Increase/Decrease` for scalar limits). Doc comments quote CR 601.2f and 702.41a.
- `crates/vocabulary/src/terms/all.rs` + `crates/vocabulary/mtds/all/{costs_more_to_cast,costs_less_to_cast,costs_less_to_cast_for_each}.rs` + `crates/vocabulary/mtds/all/mod.rs`: builders on `All` that emit a `Continuous` rule change targeting `events::Cast` (`costs_more_to_cast`, `costs_less_to_cast`, `costs_less_to_cast_for_each`). Reads like "Noncreature spells cost {1} more to cast." / "... costs {1} less to cast for each ...".
- `crates/vocabulary/src/keywords/r702_41a_affinity.rs` + `crates/vocabulary/src/keywords/mod.rs` + `crates/vocabulary/src/card_text/keywords.rs` + `crates/vocabulary/src/keyword_samples.rs`: keyword `affinity_for(filter)` (CR 702.41a) returning a `Modification::Rule` cost reduction on `Cast` with `per = Count::Matching(filter)`.
- `crates/vocabulary/mtds/keyword_rule_change/to_datalog.rs`: `CostIncrease/CostReduction` are explicitly `Untranslatable` (like other non-Datalog Change variants).

### Touched outside the home area
- None in rule-engine source. (No engine match arms required: existing Change matches use `_` catch-alls; the only exhaustive match was the vocabulary to_datalog translator.)

### Heads-up for other branches
- `Change::CostIncrease/CostReduction` target `Target::event::<Cast>()` (and the shape supports `Activate` for 602.2b) and carry no `holder`; engine-side cost collection in P7-2 should query `answers.changes(entity, Target::event::<Cast>())` (not `holder_changes`, which ignores holder-less variants). 118.7a-d/118.7e choice and 601.2f "apply in any order"/clamp remain Rust-side (P7-2). Datalog translation is intentionally `Untranslatable` for now.
