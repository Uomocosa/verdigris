# main

## 2026-12-07

### Agreed with the user

- Z6-1 of the Z6 plan: `Change::Modify { holder, when, modification }` with `terms::EnteringModification` (not `MoveModification`); `EntersTapped` and `EntersWithCounters(CounterAmount)` now, no `EntersUnder` yet.

### Changed

- (pending commit) `feat(vocabulary): a Modify change for entering replacements`
- `terms/entering_modification.rs` (new): `EnteringModification`, the 614.1c/d modification a replacement applies to an entering event.
- `terms/replacement_outcome.rs` (new): `ReplacementOutcome::{Replaced(Then), Modified(EnteringModification)}`, re-exported as `rules::ReplacementOutcome` next to `rules::ReplacementInstance`.
- `terms/change.rs`: `Change::Modify` after `Instead`; `logic/event.rs`: `Event::modified` defaults to `None` (MoveToZone overrides it in Z6-3/4).
- `mtds/rules/replacements.rs`: one shared filter/eval/resolve/source path for `Instead` and `Modify`; returns `(ReplacementInstance, ReplacementOutcome)`.
- `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: `Replaced` is today's path; `Modified` asks `event.modified`, logs at `verdigris::614.1c` trace, and re-announces `ReplacedAttempt` with the applied set (614.5, 616.1f).
- `PendingReplacement.options` and `actions::ReplacementChoice.options` carry `ReplacementOutcome`; both `holder_changes` treat `Modify` like `Instead`; `keyword_rule_change::to_datalog` reports `Modify` as untranslatable.

### Touched outside the home area

- `crates/vocabulary/src/terms/{change,entering_modification,replacement_outcome}.rs`, `crates/vocabulary/src/logic/event.rs`, `crates/vocabulary/src/prelude.rs`, `crates/vocabulary/mtds/keyword_rule_change/to_datalog.rs`.
- `.opencode/skills/verdigris-rules-style/references/CHANGEABLE_RULES.md` (the `Change` list gains `Modify`).

### Heads-up for other branches

- `Rules::replacements`, `PendingReplacement.options` and `ReplacementChoice.options` now hold `rules::ReplacementOutcome` instead of `rules::Then`; match `Replaced(then)` for the old behaviour.
- `Event::modified` is a new default method; an event that can be modified overrides it.

## 2026-12-07 (Z6-1 follow-up)

### Agreed with the user

- An inapplicable entering modification must not drop the event: CR 616.1f repeats the process "taking into account only replacement or prevention effects that would now be applicable".

### Changed

- (pending commit) `fix(rule-engine): an inapplicable entering modification keeps the event (616.1f)`
- `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: `apply_outcome` pushes the `Modify` instance into `applied` and re-announces the unchanged event as `ReplacedAttempt` when `Event::modified` returns `None`, so the same instance is not offered again (614.5) and the event still happens (616.1f). The 616.1f note lives in the system's doc comment (VRDG007 forbids other comments).

### Touched outside the home area

- None (rule-engine only).

### Heads-up for other branches

- None.

## 2026-12-07 (Z6-2a)

### Agreed with the user

- `MoveToZone.from` is `Option<Entity>` (400.7): `None` means 111.1 / 103.6a created the object there, so there is no prior zone and no sentinel entity.

### Changed

- (pending commit) `refactor(vocabulary): a move may have no prior zone (400.7)`
- `crates/vocabulary/src/events/move_to_zone.rs`: `from: Option<Entity>`; `arg(FROM)` is `None` when there is no prior zone.
- `crates/event-derive/src/lib.rs`: an `Option<Entity>` `#[arg]` reads as `self.field.map(ArgValue::from)` with `ArgKind::Entity`; the `Vec<Entity>` arm shares the new `require_entity_argument` check.
- Every `MoveToZone` producer wraps its zone in `Some(..)` (10 construction sites); nobody writes `None` yet (tokens / begin-the-game come in Z6-2b).
- `__rules__/r400_6_move_to_zone.rs`: the 400.7 "from changed" guard applies only when `from` is `Some`.
- `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`: only a `Some(from)` in a battlefield zone is a leave.
- `__legality_rules__/event_args_tests.rs`: `move_to_zone_args_are_bound` asserts `Some(Entity)` for `Some(zone)` and `None` for `from: None`.

### Touched outside the home area

- `crates/vocabulary/src/events/move_to_zone.rs` (shared crate), `crates/event-derive/src/lib.rs`, `crates/rule-engine/__legality_rules__/event_args_tests.rs` (legality path).
- `MoveToZone.from` is a type other crates read: any reader matching on it must handle `Some(..)`.

### Heads-up for other branches

- `MoveToZone.from` is now `Option<Entity>`: wrap producers in `Some(..)` and match `Some(from)` in readers. `record_did` already writes no WAS Zone for `None`, and `DIE` / `LEAVE_THE_BATTLEFIELD` are false for `None` through `eval_in_zone`.

## 2026-12-07 (D1)

### Agreed with the user

- 400.1/400.6/101.2: the destination of a move is the event's `TO` role; a `cant` restriction about entering reads the event's zone entity, not the object's current zone. `CantSubject<E>` is the approved overload of `All::cant`; for a `CantRestriction` it stores `!condition` (the requirement), so `VIOLATES` follows when `ZoneIs(TO)` holds.
- `from: None` verdicts and adding `MoveToZone` to the compiled `Ruleset` stay open for Z6-2b; D1 only tests `from: Some` and the fresh-build path.

### Changed

- (pending commit) `feat(legality): translate ZoneIs on the event's zone role (400.6)`; full report at `.local-run/orchestrator/2026-12-07-z6/report-D1.md`.
- `vocabulary/src/events/move_to_zone.rs`: `to` is now the second `#[arg]` (required roles first, optional `from` last), so `args()`/`from_args()` order is OBJECT, TO, FROM, CAUSE.
- `vocabulary/src/card_text/restrictions.rs`: new `enter_the_battlefield()` verb on `MoveToZone` OBJECT/TO with `zone_is(BATTLEFIELD).of(TO)`.
- `vocabulary/src/logic/cant_subject.rs` (new): `CantSubject<E>` with impls for `ArgId`, `ArgRef` and `CantRestriction`; wired into `logic/mod.rs`, `terms/all.rs` and `mtds/all/cant.rs`.
- `rule-engine/src/legality/datalog_legality.rs`: `ZONE_NAME` relation; `mtds/datalog_legality/project_facts.rs` emits `zone_name(zone-entity, name)` for all zones; `candidate_for` binds a move's `P` to zone entities; `translate_condition` answers `ZoneIs` under `Of(TO, ..)`; `legality_with_facts` lets zone entities through the visibility check.
- `rule-engine/__legality_rules__/event_args_tests.rs`: `move_to_zone_args_are_bound` expects OBJECT, TO, FROM, CAUSE.
- Fixture `test_no_tokens.rs` keeps its `EnterTheBattlefield` line and adds `all(card()).cant::<MoveToZone>(enter_the_battlefield())` (turbofish is compiler-forced: `E` is not inferable from a `CantRestriction`); its 3 existing tests stay green.

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): the event arg order, the new verb and the `All::cant` signature. Every reader of `MoveToZone::args()` order (not field names) must be re-checked; the only expectation updated is `event_args_tests.rs`.
- `crates/rule-engine/src/prelude/mod.rs`: re-exports `enter_the_battlefield` for fixtures.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no config exemption or `#[allow]` was added.

### Heads-up for other branches

- `MoveToZone::args()` order changed; use field consts (`MoveToZone::TO`, `::FROM`), never positional order.
- `All::cant` now takes `impl CantSubject<E>`; existing `.cant::<E>(arg_id_or_ref)` call sites are unchanged, but a `CantRestriction` argument needs the event type (e.g. `.cant::<MoveToZone>(enter_the_battlefield())`).
- The Datalog candidate for `MoveToZone` is `(object, zone entity)`; `ZoneIs` is translated only for the holder (`PLAYER_VAR`) subject and stays fail-closed on other roles.
- Z6-2b still owns: `from: None` verdicts, `MoveToZone` in the compiled ruleset, and migrating Test No Tokens off `EnterTheBattlefield`.

## 2026-12-07 (Z6-2b)

### Agreed with the user

- 400.6: entering the battlefield IS the `MoveToZone` event and writes one `Did<MoveToZone>`; `EnterTheBattlefield` is deleted. 603.6a ETB detection reads that move's destination, with `NewObjectIn` resolving the newcomer (400.7e).
- 614.1c: the tapped/counters reads in the entry helper are a named stopgap until Z6-3/Z6-4 replace them with `Modify`.
- 614.12: filters see the entering object as it is now, not as it would exist on the battlefield. Recorded as a named difference in `definitions/enter.rs` and `r400_6`; not fixed here.
- Test No Tokens uses `all(controlled_by(YOU)).cant::<MoveToZone>(enter_the_battlefield())`; `all(permanent() & controlled_by(YOU))` could not cover a stack spell or a just-created token before layers.
- Q1: an absent `MoveToZone::FROM` no longer voids a Datalog candidate (400.7/111.1); `into_event` stays honest. Q2: `MoveToZone` joins the compiled `Ruleset`.

### Changed

- `refactor(rule-engine): entering is the move event (400.6)` — full report at `.local-run/orchestrator/2026-12-07-z6/report-Z6-2b.md`; gates: fmt, clippy, lint and `just test` (1862 passed, 32 skipped) green.
- `vocabulary`: `MoveToZone.is_entering_tapped` added; `ENTER` becomes `Definition<MoveToZone>` (`NewObjectIn{OBJECT,TO}` + `zone_is(BATTLEFIELD).of(TO)`); `EnterTheBattlefield` deleted; evolve checks the new object's power/toughness.
- `rule-engine`: `r400_6` performs the entry via the new `ZoneLookup::enter_battlefield` delegate and writes one `Did`; `r110_1`, `r110_5b`, `r122_6a` deleted (tests moved to `r400_6`, `r122_6_put_counters`, `r701_7a`). Spells, lands, tokens and begin-the-game announce `MoveToZone` with the owner's battlefield zone and `from: None` for created objects.
- `r603_2` reads battlefield `Did<MoveToZone>`; `r608_3e` asks its legality; `resolve_new_object_in` falls back to the object itself without `LeftZone`. `r400_7j` moved into the settle chain so it sees the move's `Did`.
- Pipelines/registry/prelude/`AnyEvent`/event-args tests migrated; the duplicate `Attempt<MoveToZone>` registration removed (trace: one attempt produced two resolves). `permanent()` re-exported for fixtures.
- `illegal_reasons.rs` keeps a `verdigris::legality` trace field log for every `MoveToZone` verdict (`object`, `to`, `from`, `changes`).

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): event field, definition, event deletion and evolve keyword; `effect_performer/perform_special_effects.rs` now finds the owner's battlefield zone for `PutIntoZone::Battlefield` (400.3/110.2a).
- `crates/rule-engine/mtds/candidate/from_event.rs`, `src/legality/ruleset.rs`, `src/legality/__bevy_systems__/compile_rules.rs`, `mtds/datalog_legality/build_all_program.rs`, `mtds/ruleset/program_for_all.rs`: Q1/Q2.
- `__legality_rules__/event_args_tests.rs` (legality-owned folder): deleted the `EnterTheBattlefield` args test; `MoveToZone` expectation updated for the new field.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no config exemption or `#[allow]` added.

### Heads-up for other branches

- `MoveToZone` is the one entering/moving event; use `definitions::ENTER` for enters triggers and `MoveToZone::TO`/`::FROM` field consts, never positional args.
- `MoveToZone.is_entering_tapped` is a new non-arg field: all literals need it; Z6-3/Z6-4 will drive it with `Change::Modify` instead of the card-definition reads.
- `ZoneLookup::enter_battlefield` is a delegate method, not a free `zones::enter_battlefield` (LELECORE016 forbids the latter without a config exemption).
- `r400_7j` is in the settle chain after `ApplyDeferred`; a follow-up on a move now runs in the same settle pass as the `Did`.

## 2026-12-07 (Z6-3)

### Agreed with the user

- 614.1c: "enters tapped" is a replacement effect, `Change::Modify { holder, when, modification: EnteringModification::EntersTapped }` on `MoveToZone`, applied by the replacement pipeline to the event (`MoveToZone.is_entering_tapped`) instead of read from the card definition at spawn. 110.5b is the untapped default.
- The card's own replacement is found from any zone through `mods()` / `holder_changes`; the trace shows the guildgate's `Modify` applied while it is still in hand.

### Changed

- (pending commit) `feat(vocabulary): enters tapped is a 614.1c replacement`; full report at `.local-run/orchestrator/2026-12-07-z6/report-Z6-3.md`.
- `vocabulary/src/card_text/statics.rs`: `enter_tapped()` returns `Replacement::Rule(RuleChange { target: Target::event::<MoveToZone>(), change: Change::Modify { holder: Arg(MoveToZone::OBJECT), when: Condition::True, modification: EntersTapped } })`; it is no longer `const`.
- `vocabulary/src/events/move_to_zone.rs`: `Event::modified` sets `is_entering_tapped` for `EntersTapped`, returns `None` for `EntersWithCounters` (Z6-4).
- `vocabulary/src/logic/card_definition.rs`: `with_enter_tapped` pushes that rule replacement; `CardDefinition::enter_tapped` and `mtds/card_definition/enter_tapped.rs` are deleted; `terms::Replacement::EntersTapped` is deleted.
- `rule-engine/mtds/zone_lookup/enter_battlefield.rs`: reads only `event.is_entering_tapped`.
- `__rules__/r400_6_move_to_zone.rs`: `# Notes` keeps only the counters stopgap (Z6-4).

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): one `Replacement` variant removed, the `enter_tapped` static builder changed, one `CardDefinition` method deleted.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no config exemption or `#[allow]` added.

### Heads-up for other branches

- `terms::Replacement::EntersTapped` is gone; `statics::enter_tapped()` now returns `Replacement::Rule(..)` carrying `Change::Modify`.
- `CardDefinition::enter_tapped()` is gone; the applied replacement is read as `MoveToZone.is_entering_tapped`.
- Mobilize's Warrior token still calls `.with_enter_tapped()` (keeping it compiling); 702.181a "Those tokens enter tapped and attacking" is an instruction of the creating ability, so it should set `is_entering_tapped` on the creating move instead (proposed in report-Z6-3, no edit).

## 2026-12-07 (Z6-3 Q2)

### Agreed with the user

- 614.1c/614.12: "enters tapped" modifies how a permanent enters the battlefield, so its `when` is `zone_is(BATTLEFIELD).of(MoveToZone::TO)` (the D1 condition), not `Condition::True`; otherwise a discard/mill also consumes the replacement and a second entering replacement would raise a bogus 616.1 choice.

### Changed

- (pending commit) `fix(vocabulary): enters tapped only modifies a move to the battlefield (614.1c)`; report updated at `.local-run/orchestrator/2026-12-07-z6/report-Z6-3.md`.
- `vocabulary/src/card_text/statics.rs`: `enter_tapped()`'s `Change::Modify.when` is `card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO)`.
- `__rules__/r400_6_move_to_zone.rs`: the existing guildgate test also queries `answers.replacements` for a hand→graveyard `MoveToZone` and asserts it is empty (red with `when: True`).

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): the condition carried by the `enter_tapped` replacement.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no config exemption or `#[allow]` added.

### Heads-up for other branches

- A `Modify` for entering now only applies when the move's `TO` is a battlefield zone; a card's own entering replacement is no longer applied to its non-battlefield moves.

## 2026-12-07 (Z6-4)

### Agreed with the user

- 614.1c/122.6: "enters with N counters" is a replacement effect, `Change::Modify { holder, when, modification: EnteringModification::EntersWithCounters(amount) }` on `MoveToZone`, applied by the replacement pipeline to the event (`MoveToZone.counters`); the counters are part of the move, not a later `PutCounters` event (122.6: entering counters ARE "counters put on" the object).

### Changed

- (pending commit) `feat(rule-engine): enters with counters is part of the move (614.1c)`; full report at `.local-run/orchestrator/2026-12-07-z6/report-Z6-4.md`.
- `vocabulary/src/card_text/statics.rs`: `enters_with(amount)` returns `Replacement::Rule(RuleChange { target: Target::event::<MoveToZone>(), change: Change::Modify { holder: Arg(MoveToZone::OBJECT), when: zone_is(BATTLEFIELD).of(MoveToZone::TO), modification: EntersWithCounters(amount) } })`.
- `vocabulary/src/events/move_to_zone.rs`: `Event::modified` pushes the amount onto `counters` for `EntersWithCounters`.
- `vocabulary/src/logic/card_definition.rs`: `CardDefinition::enters_with_counters` and `mtds/card_definition/enters_with_counters.rs` are deleted; `terms::Replacement::EntersWithCounters` is deleted.
- `rule-engine/mtds/zone_lookup/enter_battlefield.rs`: applies only `event.counters`.
- `__rules__/r400_6_move_to_zone.rs`: `# Notes` no longer names a counters stopgap; the entering trace logs `counters` and `is_entering_tapped`.
- `__rules__/r122_6_put_counters.rs`: `# Notes` names the two 122.6/122.6a CR differences; the Spike Feeder test asserts no `Did<PutCounters>`.
- `__rules__/r704_5f_zero_toughness.rs`: a 0/0 Spike Feeder that enters with two +1/+1 counters is a 2/2 on the battlefield, never buried.
- `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`: the persist return test asserts no `Did<PutCounters>` (the counter comes with the return move).
- `src/rules/rule_registry.rs`: the now-single-variant `Replacement` match uses `let` instead of an irrefutable `if let` (compiler-forced).

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): one `Replacement` variant removed, the `enters_with` static builder changed, one `CardDefinition` method deleted.
- `crates/rule-engine/src/rules/rule_registry.rs`: compiler-forced irrefutable-pattern fix, no behaviour change.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no config exemption or `#[allow]` added.

### Heads-up for other branches

- `terms::Replacement::EntersWithCounters` is gone; `statics::enters_with(..)` now returns `Replacement::Rule(..)` carrying `Change::Modify`.
- `CardDefinition::enters_with_counters()` is gone; entering counters are read as `MoveToZone.counters`.
- `Replacement` has a single variant (`Rule`) now; `if let Replacement::Rule(..)` is an irrefutable-pattern warning.

## 2026-12-07 (Z6-5)

### Agreed with the user

- 616.1 ordering without 616.1b: `enters_under` / `EntersUnder` is deferred (PLAN.md decision 4), so this job names 616.1a-e and leaves only 616.1e reachable.
- 616.1f is already implemented by the `ReplacedAttempt` re-announce; the job proves it with a test instead of re-implementing it.

### Changed

- (pending commit) `feat(rules): order entering replacements (616.1)`; full report at `.local-run/orchestrator/2026-12-07-z6/report-Z6-5.md`.
- `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: `ReplacementStep` names 616.1a-e in CR order; `choose` keeps only the options of the first step that applies (616.1e today) and logs the step at trace. `# Notes` records 616.1a/c/d as not modelled and 616.1b as deferred, plus the 614.12 limitation.
- `vocabulary/src/terms/all.rs` + `mtds/all/enter_tapped.rs`: `All::enter_tapped()` is a 614.1d continuous replacement ("[Objects] enter tapped").
- `rule-engine/src/testing/__fixtures__/cards/imposing_sovereign.rs`: Imposing Sovereign, {1}{W} Human 2/1, `all(card_type(CREATURE) & controlled_by(OPPONENT)).enter_tapped()`.
- `__rules__/r614…` test `entering_replacements_ask_the_entering_objects_controller`: P1 controls Imposing Sovereign, P2 casts Spike Feeder; P2 is asked to choose among two `Modify` options, chooses one, and the other still applies (616.1f): the entered Spike Feeder is tapped with two +1/+1 counters.

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): `All::enter_tapped` and its `mtds` body.
- `crates/rule-engine/src/testing/prelude/mod.rs`: `card_type` and `CREATURE` for the fixture.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no config exemption or `#[allow]` added.

### Heads-up for other branches

- `All::enter_tapped()` exists for continuous "[Objects] enter tapped" effects.
- The fixture writes `card_type(CREATURE)` instead of `creature()`: `creature()` includes `permanent()` (OnBattlefield), which is false for an entering object until 614.12 is implemented (r400_6 `# Notes`).
- `ReplacementStep` is private to the r614 file; no public API change.

## 2026-12-07 (Z6-6)

### Agreed with the user

- Every remaining Z6 CR difference is named once in the `# Notes` of its owning file, quoting the CR words it misses (repo rule 12); docs that still show the old `EnterTheBattlefield` shape are corrected.

### Changed

- (pending commit) `docs(rules): record the Z6 CR differences`.
- `crates/vocabulary/src/events/move_to_zone.rs`: `# Notes` for a non-`Fixed` entering counter amount (only `Fixed` is applied; `FromArg`/`Characteristic`/`Count` resolve to 0, so "enters with that many" needs `Rules::answer`).
- `crates/vocabulary/src/definitions/enter.rs`: the 614.12 quote is the whole paragraph, including "continuous effects from the permanent’s own static abilities that would apply to it once it’s on the battlefield".
- `crates/rule-engine/__rules__/r400_6_move_to_zone.rs`: the 614.12 note names the two fixtures shaped by it (Test No Tokens drops `permanent()`, Imposing Sovereign uses `card_type(CREATURE)`).
- `crates/rule-engine/__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: `# See also` 614.1c, 614.1d and 614.12 (616.1 is already the main quote); the existing notes name 616.1a–d and the 614.12 difference.
- `.opencode/skills/verdigris-vocabulary/SKILL.md`: Oracle map rows for "enters tapped" / "enters with N counters" (614.1c `Modify`), "[Objects] enter tapped" (614.1d `Modify`), "can't enter the battlefield"; `ENTER` is a definition on `MoveToZone`.
- `.opencode/skills/verdigris-rules-style/references/CHANGEABLE_RULES.md`: the `EnterTheBattlefield` examples are `MoveToZone`.

### Touched outside the home area

- `.opencode/skills/**` and `docs/branch-notes/main.md`: skills and notes.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no `#[allow]` added.

### Heads-up for other branches

- Datalog, `MoveToZone`: `ZoneIs` translates only on the candidate's holder role (`TO`, the D1 note above); a restriction that reads `FROM` (or the object's own zone) stays untranslatable and the program fails closed (400.6). These live here because `mtds/` forbids comments (LELECORE015).
- `Candidate::from_event` skips an absent `MoveToZone::FROM` (400.7/111.1) as a special case for that event, not as a rule for every optional argument.
- None else: docs only, no code or test changed.

## 2026-12-07 (13a: vanishing enters with time counters)

### Agreed with the user

- 702.63a's first ability ("This permanent enters with N time counters on it") is the same 614.1c `Change::Modify` that card text uses: a keyword's `abilities()` returns `enters_with(n * TIME)` through `impl From<terms::Replacement> for terms::Modification` (no new `Modification` variant).

### Changed

- (pending commit) `feat(keywords): vanishing enters with time counters (702.63a, 614.1c)`; full report at `.local-run/orchestrator/2026-12-07-z6/report-13a.md`.
- `vocabulary/src/terms/modification.rs`: `From<terms::Replacement> for Modification` maps `Replacement::Rule(change)` to `Modification::Rule(*change)`.
- `vocabulary/src/constants.rs` + `lib.rs`: `TIME` counter (`122.1/time`) and `WURM` subtype (`205.3m/wurm`).
- `vocabulary/src/keywords/r702_63a_vanishing.rs` (new): `vanishing(n)`, first ability only (`modifications![enters_with(n * TIME)]`); `# Notes` names the upkeep removal and last-counter sacrifice as 13b/13c.
- `vocabulary/src/keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`: re-export `vanishing`.
- `vocabulary/src/testing/cards/waning_wurm.rs` (new) + `cards/mod.rs`, `cards/all_cards.rs`, `testing/mod.rs`: Waning Wurm, {3}{B} Zombie Wurm 7/6, `vanishing(2)`.
- `rule-engine/src/testing/__fixtures__/cards/waning_wurm.rs` (new) + `cards/mod.rs`, `__fixtures__/mod.rs`, `testing/mod.rs`, `cards/all_cards.rs`: the rule-engine `Card` wrapper.
- `rule-engine/__rules__/r122_6_put_counters.rs`: new test `vanishing_keyword_enters_with_time_counters` (red first: entered with no counters; green: 2 time counters and no `Did<PutCounters>`).

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): the `From` impl, `TIME`, `WURM`, the keyword and the fixture.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no `#[allow]` added.

### Heads-up for other branches

- `vanishing(n)` exists but carries only its enters-with ability; 702.63a abilities 2 and 3 arrive in 13b/13c.
- `TIME` (`122.1/time`) and `WURM` (`205.3m/wurm`) are new vocabulary constants.

## 2026-12-07 (13b: removing counters is a recorded event)

### Agreed with the user

- Orchestrator decisions 2/3: `RemoveCounters.kind` is an event arg; a new
  `__rules__/r122_3_remove_counters.rs` owns perform + `Did` + provided-trigger push while
  `r704_5q` only announces; Datalog treats Counter conditions as untranslatable (fail closed).
- 122.3/704.5q cancellation keeps its `122.3/remove-counters` event id; 122.1 is the general
  counter rule. The id choice is named in the new rule file's `# Notes`.

### Changed

- (not committed — `just fmt` blocked by the sibling `freenet-libp2p-bevy-plugin`) 13b of
  `.local-run/orchestrator/2026-12-07-z6/plan-13-refresh.md`; full report
  `.local-run/orchestrator/2026-12-07-z6/report-13b.md`, red/green trace `13b-trace.log`.
- `vocabulary`: `EffectKind::RemoveCounters`, `card_text::remove_counters`,
  `CounterAmount::removed_from`, `ArgValue::Counter`/`ArgKind::Counter`, `Condition::ArgCounter`,
  `ArgId::is_counter`, `#[arg] kind` on `RemoveCounters` and the `CounterId` derive mapping.
- `rule-engine`: `AnyEvent::RemoveCounters`, effect performer arm, one performer in the new
  `r122_3` chain (perform → Did → `push_provided`), `r704_5q` announce-only, registration in the
  old chain position (`add_state_based_systems.rs:15-16`); 704.5q red test extended with a
  `Did<RemoveCounters>` + kind assert.
- Gates: build/clippy/lint/`just test` green (1867 passed, 32 skipped); scoped fmt + lele-fmt
  green; `just fmt` blocked only by sibling-repo files.

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): effect kind, builder, counter amount, event arg,
  `ArgValue`/`ArgKind`/`Condition` and the `CounterId` derive mapping; `crates/event-derive`.
- `crates/rule-engine/__legality_rules__/event_args_tests.rs` (datalog branch's folder): KIND arg
  expectation; `mtds/datalog_legality/*`, `mtds/candidate/values.rs`, `mtds/game_history/*`,
  `src/history/__bevy_systems__/record_did.rs`: compiler-forced fail-closed arms only.
- No `lele.toml`, `clippy.toml`, justfile, hook, Cargo.lock or other repo edited.

### Heads-up for other branches

- Card text can now write `(n * TIME).removed_from(THIS)`; a trigger condition reads
  `RemoveCounters::KIND.is_counter(TIME)` (new DSL syntax). Counter args appear as `Value::Sym`
  in history/Datalog facts; `Condition::ArgCounter` is untranslatable (fail closed).
- `RemoveCounters::args()` order is now RECIPIENT, KIND, AMOUNT, CAUSE; use the field consts.
- State-based system count is 17 (was 16); the extra system is the Did→trigger push.
- The 702.63a last-time-counter ability (13c) is not wired to a card yet.

## 2026-12-07 (13c: vanishing's upkeep removal and last-counter sacrifice)

### Agreed with the user

- Orchestrator decision (613.1f read): a keyword's triggered abilities ARE the object's
  abilities, so the layer pass must include them; the leash was extended to
  `r613_1_r613_4c_layers.rs` for the one-line `.with_keyword_triggers()` (no reorder).
- 13c of `.local-run/orchestrator/2026-12-07-z6/plan-13-refresh.md`: the last-time-counter
  condition is kind-checked and faithful (`KIND.is_counter(TIME)` and
  `counters(TIME).of(RECIPIENT).is(exactly(0))`), not a bare "recipient has 0 counters".

### Changed

- (pending commit) `feat(keywords): vanishing (702.63)`; full report at
  `.local-run/orchestrator/2026-12-07-z6/report-13c.md`, red/green and trace logs
  `13c-red.log`, `13c-red-2.log`, `13c-green.log`, `13c-trace.log`, `13c-full-test.log`.
- `vocabulary/src/keywords/r702_63a_vanishing.rs`: 702.63a abilities 2 (upkeep removal with
  intervening if) and 3 (last time counter removed -> sacrifice); `# Notes` drops the 13a
  "arrive later" line and records the 702.63c marker limitation and the Did-on-empty-removal
  difference.
- `rule-engine/__rules__/r613_1_r613_4c_layers.rs`: `.with_keyword_triggers()` in the layer pass
  (613.1f), doc note added; without it a keyword's step trigger never gets `TriggeredAtStep`.
- `rule-engine/__rules__/r603_4_intervening_if.rs`: new MockGame lifecycle test
  `vanishing_removes_a_time_counter_each_upkeep_and_sacrifices_on_the_last` (red first: still 2
  time counters after the first upkeep; green: 1, then 0 and the Wurm in the graveyard).
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` green (1868 passed, 32 skipped);
  no test over 60 s.

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): the vanishing keyword file.
- `crates/rule-engine/__rules__/r613_1_r613_4c_layers.rs`: leash extension for 613.1f.
- No `lele.toml`, `clippy.toml`, justfile, hook, Cargo.lock or other repo edit; no `#[allow]`.

### Heads-up for other branches

- Keyword-granted step triggers now register through the layer pass. `write_triggered_markers`
  still keeps only the FIRST `BeginningOfStep`/`BeginningOfNext` trigger per permanent, so a
  second vanishing instance (702.63c) would not get its upkeep ability; no card has two yet.
- `vanishing(n)` now implements all of 702.63a; 702.63b (unnumbered vanishing) is still not
  reachable: the builder always takes a number and no card has bare "Vanishing".

## 2026-12-07 (14: fading 702.32a)

### Agreed with the user

- Orchestrator decision: fading's "If you can't" is checked at resolution (the permanent has no
  fade counter), not as an intervening-if; the upkeep ability always triggers (702.32a, 101.3).
- Blastoderm Oracle text verified by the orchestrator on Scryfall.

### Changed

- `feat(keywords): fading (702.32)`; report at
  `.local-run/orchestrator/2026-12-07-z6/report-14-fading.md`, red/green/trace logs
  `14-red.log`, `14-green.log`, `14-trace.log`.
- `vocabulary/src/keywords/r702_32a_fading.rs` (new): `enters_with(n * FADE)` plus the upkeep
  conditional removal-or-sacrifice.
- `vocabulary/src/card_text/effects.rs`: `Effect::if_(condition)` ->
  `Conditional::otherwise(effect)` over `EffectKind::Conditional` (new card syntax).
- `vocabulary/src/constants.rs` + `lib.rs`: `FADE` (`122.1/fade`), `BEAST` (`205.3m/beast`).
- Blastoderm fixture in both crates; `rule-engine/__rules__/r603_4_intervening_if.rs`: new
  lifecycle test `fading_removes_a_fade_counter_each_upkeep_and_sacrifices_when_it_cant`.
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` green (1869 passed, 32 skipped);
  no test over 60 s.

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): keyword file, conditional builder, constants.
- No `lele.toml`, `clippy.toml`, justfile, hook, Cargo.lock or other repo edited; no `#[allow]`.

### Heads-up for other branches

- New card syntax: `effect.if_(condition).otherwise(effect)` builds `EffectKind::Conditional`;
  both branches run under the outer effect's target/object/affected set/duration.
- `FADE` and `BEAST` are available from the vocabulary prelude.

## 2026-12-07 (15: modular 702.43a)

### Agreed with the user

- Orchestrator decision: `Amount::Counters` reads the existing `zones::LastKnown` snapshot
  (603.10a / 608.2h), not a second LKI store; Arcbound Worker's Oracle text was verified on
  Scryfall.
- 702.43b is covered by construction: each keyword instance contributes its own abilities.

### Changed

- `feat(keywords): modular (702.43)`; report at
  `.local-run/orchestrator/2026-12-07-z6/report-15-modular.md`, red/green/trace logs
  `15-red*.log`, `15-green-attempt-3.log`, `15-trace.log`.
- `vocabulary/src/keywords/r702_43a_modular.rs` (new): `enters_with(n * PLUS_ONE_PLUS_ONE)` plus
  the dies trigger `YOU.may(put_counters(PLUS_ONE_PLUS_ONE, counters_of(PLUS_ONE_PLUS_ONE, THIS))
  .to(target(1, artifact() & creature())))`.
- `vocabulary/src/terms/amount.rs`: `Amount::Counters { kind, of }` with the full 608.2h quote;
  `vocabulary/src/card_text/conditions.rs`: `counters_of(kind, object)` builder.
- `rule-engine/mtds/effect_performer/resolve_amount.rs`: resolves the new Amount from
  `zones::LastKnown` counters first, live `Counters` second (608.2h), with a trace at
  `verdigris::608.2h`; four exhaustive `Amount` matches gained a `Counters { .. }` arm.
- `CONSTRUCT` subtype; Arcbound Worker fixture and both registries; new test
  `modular_transfers_last_known_counters_to_an_artifact_creature` in
  `rule-engine/__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`.
- Kept one diagnostic `verdigris::601.2a` cast-permission trace added while making the test red.
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` green (1870 passed, 32 skipped);
  no test over 60 s (slowest 9.9 s).

### Touched outside the home area

- `crates/vocabulary/*` (shared crate): keyword, `Amount`, builder, `CONSTRUCT`, fixture/registry.
- `crates/rule-engine/__rules__/r601_2a_cast.rs` (diagnostic trace only).
- No `lele.toml`, `clippy.toml`, justfile, hook, Cargo.lock or other repo edited; no `#[allow]`.

### Heads-up for other branches

- New card syntax: `counters_of(kind, arg_ref)` -> `Amount`, usable anywhere an `Amount` goes;
  at resolution it prefers `LastKnown` counters, so it can read a permanent that has left the
  battlefield.
- `Amount` gained a variant: exhaustive matches on `terms::Amount` need a `Counters` arm.

## 2026-12-07 (16: 608.2h counters-amount fix)

### Agreed with the user

- Orchestrator report: `Amount::Counters` must use current information while the object is still
  in its expected zone (608.2h), not prefer `LastKnown` unconditionally.
- One experiment decided the hypotheses: (b) `LastKnown` is a component only on objects with
  `LeftZone`; live battlefield objects have no `LastKnown` component. Branch made explicit anyway.

### Changed

- `fix(rule-engine): counters amount reads current info while in the zone (608.2h)`; report
  `.local-run/orchestrator/2026-12-07-z6/report-15-modular.md`, experiment trace `16-experiment.log`.
- `rule-engine/mtds/effect_performer/resolve_amount.rs`: branch on `zones::LeftZone`; live counters
  while in the zone, `LastKnown` counters after leaving; trace logs `left_zone` and `amount`.
  Added regression test `counters_amount_reads_current_counters_while_on_the_battlefield`.
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` green (1871 passed, 32 skipped);
  no test over 60 s.

### Touched outside the home area

- Only `crates/rule-engine/mtds/effect_performer/resolve_amount.rs` (shared crate untouched).
- No `lele.toml`, `clippy.toml`, justfile, hook, Cargo.lock or other repo edited; no `#[allow]`.

### Heads-up for other branches

- `counters_of` now reads live counters for a permanent still on the battlefield; the LKI branch
  is entered only when the object has `LeftZone`. No change to the keyword or card text.

## 2026-12-07 (X1: one shared exile zone)

### Agreed with the user

- CR 400.1: “Each player has their own library, hand, and graveyard. The other zones are shared by
  all players.” Exile is ONE ownerless zone entity (like the stack); 400.2/406.3 keep it public.
- `find(shared zone, Some(owner))` returns the shared zone. `InZone`/`InZoneOf` on a shared zone is
  location only; “a card you own in exile” is `in_zone(EXILE) & owned_by(YOU)`. Datalog exile facts
  follow the ownerless stack (no `IN_ZONE` fact, no new owner meaning). `P1.exile([..])` deferred.
- Battlefield stays per-player (a 400.1 difference, queued); its note lives in r800_4a’s doc comment
  because LELECORE015 forbids comments in `mtds/` where zones are spawned.

### Changed

- `fix(zones): exile is one shared zone (400.1)`; full report
  `.local-run/orchestrator/2026-12-07-z6/report-X1.md`, trace `x1-trace.log`.
- `mtds/mock_game_builder/spawn_game.rs`, `src/testing/__app__/mock_game.rs`: spawn one ownerless
  exile entity, store it on `MockGame`, return it from `zone_entity` for any player.
- `mtds/mock_game/cards_in_zone.rs`: shared zones resolve by name and filter by the CARD’s owner;
  per-player zones keep their old zone-owner lookup (battlefield cards may have another owner).
- `mtds/zone_lookup/find.rs`, `src/rules/rules.rs`, `__rules__/r601_2h_pay.rs`,
  `__rules__/r800_4a_priority_of_a_player_who_left.rs`: exile is found with `None`, not an owner.
- `mtds/rules/eval_in_zone.rs`: a shared zone needs no zone owner to match. `vocabulary/logic/condition.rs`:
  `InZoneOf` doc now distinguishes owned zones from shared-zone location.
- Red first: `priority_passes_on_when_its_holder_concedes` failed with `Some(244v0) != Some(249v0)`
  (P1’s vs P2’s exile entity); green after the fix. Gates `just fmt`, `just clippy`, `just lint`,
  `just test` green (1871 passed, 32 skipped); no test over 60 s.

### Touched outside the home area

- `crates/vocabulary/src/logic/condition.rs` (doc only; shared crate, listed per its AGENTS.md).
- No `lele.toml`, `clippy.toml`, justfile, hook, Cargo.lock or other repo edited; no `#[allow]`.

### Heads-up for other branches

- `MockGame` gains `pub(crate) exile: Entity`; any constructor outside `spawn_game.rs` must set it.
- `ZoneLookup::find(Exile, Some(p))` now returns the shared exile zone, and `find(Stack, Some(_))`
  likewise ignores the owner (its old `None` test now expects `Some(stack)`).
- Cards in exile no longer produce Datalog `IN_ZONE` facts (the zone has no owner, as for stack);
  no current card or legality rule queries exile, but a future one must ask location + `OWNER`.
