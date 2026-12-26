## 2026-12-26 (b6demonstrate: demonstrate is written in its keyword)

### Agreed with the user

Plan decision L9 (keyword review 3, batch 6a, last bullet): a keyword's effects are written in
the keyword file. 702.144a: "When you cast this spell, you may copy it and you may choose new
targets for the copy. If you copy the spell, choose an opponent. That player copies the spell
and may choose new targets for that copy."

### Changed

- `keywords/r702_144a_demonstrate.rs`: body is now
  `YOU.may(copy(THIS) & choose(1, an(OPPONENT)).then(|chosen| chosen.object().copy(THIS)))`.
  Copying for you happens first, then the opponent is chosen while the effect resolves
  (608.2d), then that player copies the spell (707.10).
- `card_text::copy_spell_for_chosen_opponent` removed (nothing else used it); the opponent
  choice is the generic resolution choice in `r608_2d_choose_on_resolution`, so the special
  `OpponentCopyRequest` event, `events::CHOOSE_OPPONENT` and the `ask_which_opponent` /
  `opponent_chosen` systems in `r707_10_copy_spell` are gone.
- `EffectKind::CopySpell` loses `for_player`/`SpellCopyPlayer`: the copies go under the
  effect's affected player (the chosen opponent), or the controller when none is named
  (storm, gravestorm, replicate, epic). New sugar: `ArgRef::copy(object)` ("that player
  copies") and `Filter: From<An>` (so `choose(1, an(OPPONENT))` reads as written).
- Behaviour unchanged: the two existing demonstrate tests and all other copy-spell tests in
  `r707_10_copy_spell` pass; no test added (behaviour-preserving refactor).

### Touched outside the home area

- `crates/vocabulary/src/terms/effect_kind.rs`, `terms/arg_ref.rs`, `logic/filter.rs`,
  `card_text/effects.rs` (helper removed), `events/copy_spell.rs`, `events/opponent_copy_request.rs`
  (deleted), `terms/spell_copy_player.rs` (deleted).
- `crates/rule-engine/__rules__/r707_10_copy_spell.rs` (two systems removed),
  `mtds/effect_performer/{copy_spell_outputs,perform_special_effects}.rs`,
  `src/rules/{any_event,effect_performer}.rs`, `register_messages_and_resources.rs`.
  Every change to a type another crate reads: `EffectKind::CopySpell` shape,
  `events::OpponentCopyRequest` and `events::CHOOSE_OPPONENT` gone.

### Heads-up for other branches

- A spell copy for a named player is `that_player.copy(THIS)` (an `ArgRef`); `copy(THIS)`
  alone still copies for the controller. `SpellCopyPlayer` no longer exists.
- In a game with more than two players the opponent is now picked by the generic 608.2d
  choice (one pick, candidates = opponents); before, `r707_10` asked its own pick.
