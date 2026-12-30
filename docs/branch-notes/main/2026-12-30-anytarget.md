## 2026-12-30 (anytarget: any target can be a planeswalker)

### Agreed with the user

A small job: `any_target()` also takes planeswalkers (115.4). Planeswalker damage and battles
are not built; both rarer cases are recorded as ignored red tests / notes instead (AGENTS rule
12). The battles case has no test at all, because there is no battle card type to reach it.

### Changed

- `any_target()` (`crates/vocabulary/src/card_text/filters.rs:170`) is now
  `creature() | planeswalker() | PLAYER`, quoting 115.4. The parser's “any target” rule and
  the Datalog pick translation both build on this filter, so no list was copied anywhere else;
  the one branch-count test in the Datalog translator now expects three bodies.
- `any_target_in_multiplayer` (`r601_2c_targets.rs`) extended: Space Beleren is listed as a
  legal target and Lightning Bolt cast at it resolves. Red before the fix (the pick list had
  only the four players), green after.
- Known bug recorded, ignored test in `r120_3e_damage_to_a_creature.rs`: Lightning Bolt at
  Space Beleren (3 loyalty) should put it in its owner's graveyard. Today the damage is marked
  like on a creature, so it stays. A `# Notes` paragraph in that file quotes 120.3c and 704.5i.
- New real test card Falter (`crates/vocabulary/src/testing/cards/falter.rs`, wrapper in
  rule-engine testing cards): “Creatures without flying can't block this turn.” Its ordinary
  case is green (a Grizzly Bears already there can't block; a Wind Drake still can).
- Known bug recorded, ignored test in `r611_2a_continuous_effects.rs`: a creature that enters
  after Falter resolves (a Soldier token from Raise the Alarm) can still block, because
  `Continuous::until_end_of_turn()` binds one `ContinuousEffect` per object present at
  resolution (`mtds/continuous/until.rs` → `EffectKind::Each`). 611.2c says a rule-modifying
  effect “can affect objects that weren’t affected when that continuous effect began”. A
  `# Notes` paragraph in that file quotes it.
- Battles: a `# Notes` paragraph in `r120_3_damage_results.rs` quotes 120.3h and records that
  there is no battle card type, so no battle can take damage or be an any-target choice.
  Needs battles: a `Battle` card type first.

### Touched outside the home area

- `crates/rule-engine/mtds/solver/translate_pick_condition.rs`: the branch-count assertion of
  the any-target Datalog test (2 bodies → 3).
- `crates/vocabulary/src/testing/cards/falter.rs` and its registrations (vocabulary +
  rule-engine testing cards, `ALL_CARDS`): the new fixture is a type other crates (the
  rule-engine tests) read.
- No parser file changed: `crates/parser/mtds/spell_line/spell_filter.rs:15` maps “any target”
  to `any_target()`, so it followed the filter.

### Heads-up for other branches

- `any_target()` now matches planeswalkers everywhere it is used (damage spells, Goblin
  Arsonist-style abilities, parser output). Damage dealt to a planeswalker is still marked
  like creature damage (`r120_3e`), so a bolted planeswalker stays on the battlefield with
  `Damage` on it until 120.3c and the 704.5i state-based action exist.
- A group rule change with a time word (`.cant(...).until_end_of_turn()`) still binds per
  object at resolution; only characteristic changes are correct under 611.2c's fixed set.
  `all(spell() & ..).costs_less(..).to(..).until_end_of_turn()` compiles (a temporary probe
  asserted `EffectKind::Each(spell(), ApplyModification(Rule(CostReduction)))`) but would do
  nothing useful: the set is fixed at resolution, so spells cast later are never discounted,
  and a spell already on the stack has paid its cost. Reported only, per the brief.
