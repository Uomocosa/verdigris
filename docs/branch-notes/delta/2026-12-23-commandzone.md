## 2026-12-23 (commandzone: command zone, Partner, Companion, Hidden Agenda — 702.124, 702.139, 702.106, 903)

### Agreed with the user

- Brief-driven (J42): the command zone and pregame choices exist far enough for partner,
  companion and hidden agenda to work as far as this 2+ player game without formats allows.
  Pregame designation happens in MockGame setup (`commanders`, `hidden_agenda`,
  `double_agenda`, `companion` builders), as this engine has no deck-construction phase.

### Changed

- Command zone (400.1): `ZoneName::Command` + `COMMAND_ZONE`; a per-player zone entity in
  MockGame spawn (like hand/graveyard), zone resolution, visibility (face-down conspiracies
  visible only to their controller). Commander designation (`cards::Commander`, 903.3)
  retained across zone changes (r400_6, r601_2a).
- Casting a commander from the command zone (903.8): the `NOT_IN_HAND` restriction in
  `__restrictions__/r601_2a_cast.rs` now also allows the caster’s own commander in the
  command zone (datalog: `has(X, "commander")` facts); tax {2} per previous cast from the
  command zone folded into the base in r601_2f, count recorded on `Did<Cast>` by
  `r903_8_commander_tax` (`CommanderCastsFromCommandZone`, carried across zones). Partner
  commanders are taxed independently (702.124d test).
- 903.9a (`r903_9a_commander_returns_to_command_zone`): a commander put into a graveyard or
  exile asks its owner (polling + asked-designation, legend-rule shape); chosen → command
  zone via new `MoveAnnouncer::to_command_zone`. 903.9b recorded as a known bug (ignored
  test): a commander would go to hand instead of the command-zone replacement.
- 903.10a (`r903_10a_commander_damage`): combat damage by a commander is recorded per
  commander card name on the damaged player (`CommanderCombatDamage`); 21+ from the same
  commander loses (state-based). Partner commanders counted separately (702.124d).
- Partner (702.124h–n): keyword markers `partner`, `friends_forever`, `choose_a_background`,
  `doctors_companion` (deck construction only) and `partner_with(name)` with its
  enters-the-battlefield search (Ley/Lore Weaver fixtures). Fixtures: Rograkh, Ishai.
  Deck-construction legality (100 cards, colour identity, pairing rules 702.124f/g) is not
  modelled — no deck exists in the engine; recorded in the keyword Notes.
- Companion (702.139, 116.2g, 103.2b): keyword carrying its condition; special action
  `Action::Companion` (`r116_2g_companion_special_action`, `{3}` from outside the game into
  hand, main phase of your turn, priority, empty stack, once per game); legal listing +
  oracle agreement (`companion_legality`). Fixture: Kaheera (hybrid cost inexpressible in
  `Cost` — closest cost used, recorded; condition stated over the library).
- Hidden Agenda (702.106, 116.2j, 315.5): keyword markers (106a/106b file, 106f double
  agenda); chosen names recorded on the conspiracy (`HiddenAgendaNames`); new
  `chosen_name_of` condition (linked ability, 607.2d) and `name_is` condition, both with
  Rust eval; `name_is` also has datalog facts (`name` relation, interned names) so
  search-by-name candidates build. Conspiracy statics apply in the command zone only while
  face up (r611_3a now spawns command-zone sources whose ability states the command zone;
  Immediate Action declares `functions_in(Command)` + face-up `as_long_as`). Turn face up:
  `r116_2j_turn_conspiracy_face_up`. Fixture: Immediate Action. `CardType::Conspiracy` added.
- Checks: `just fmt`, `just lint`, check-quotes (mismatches: 0), `just clippy`, `just test`
  (exact Summary in the job report).

### Touched outside the home area

- Cast legality: `__restrictions__/r601_2a_cast.rs` (903.8 widening + its hand-written
  datalog program and violates counts), `r601_2f` (tax in total cost), `r601_2a`/`r400_6`
  (commander designation carried across moves), `normal_zone_permission` + both
  `visible_entities` (command zone visibility), datalog `has` facts/`HAS` translation for
  `Commander`, name facts (`entity_definition_facts`, `Symbols::interned_name`, `name`
  relation in both translators).
- MockGame/testing: per-player command-zone entities, `PlayerSetup` builders
  (`commanders`, `command_zone`, `hidden_agenda`, `double_agenda`, `companion`),
  `Action::Companion`/`TurnConspiracyFaceUp` + verbs + oracle arms,
  `MockGame::revealed_companion`/`advance_to_next_turn_of`/`pass_until_life_drops`,
  system-count tests (StateBasedActions 24→25, PriorityAction 64→67).
- Vocabulary API other crates read: `ZoneName::Command`, `CardType::Conspiracy`,
  `Condition::NameIs`/`ChosenNameOf`, `cards::conspiracy` builder, `Commander`/
  `CommanderCastsFromCommandZone`/`HiddenAgendaNames` components, new keyword fns,
  `CardDefinition::companion_abilities`, `events::Companion`, subtype consts
  KOBOLD/DINOSAUR/NIGHTMARE, designation consts.
- `r611_3a_static_effects`: command-zone sources spawn statics stating the command zone.

### Heads-up for other branches

- Commander designation is a component (`cards::Commander`), not a characteristic: copies of
  a commander are not commanders (903.3), and internal transient movers that bypass r400_6
  (payment-rejection returns in the 601.2h machinery) do not carry it or the tax count —
  recorded in the job report.
- 903.9b (commander to hand/library → may go to command zone instead) is an ignored known
  bug test in `r903_9a...`; implementing it needs a MoveToZone replacement for
  commander-designated objects, allowed to apply more than once (exception to 614.5).
- Colour identity (903.4), deck construction (903.5), partner-pairing legality
  (702.124f/g), companion-condition evaluation against a starting deck (702.139a/b), and
  702.106e reveal-on-leave/end-of-game are not covered (no deck/construction phase);
  each is recorded in its keyword/rule `# Notes`.
- Search-by-name now works through datalog name facts; `chosen_name_of` has no datalog
  translation yet (recorded failures fall back to the Rust evaluator).
