## 2026-12-25 (b9readahead: read ahead is an as-enters choice)

### Agreed with the user

- Behaviour kept; the existing read-ahead tests prove it. No new test.
- The choice stays where it is made today, before the move, in the 614 pipeline (614.12a); the
  final chapter number comes from the characteristics lookup as before.

### Changed

- `crates/vocabulary/src/keywords/r702_155a_r702_155b_r702_155c_read_ahead.rs`: the ability is now
  `as_enters(YOU.choose_number()).then(|chosen| enters_with(chosen.count() * LORE))` instead of
  `modifications![enters_with_read_ahead()]`.
- `crates/vocabulary/src/terms/entering_choice.rs`: new variant `EnteringChoice::ChooseNumber`
  (702.155b/714.3a); `crates/vocabulary/src/logic/you.rs`: `YOU.choose_number()`.
- `crates/vocabulary/src/terms/entering_modification.rs`: `EnteringModification::ReadAhead` removed;
  `crates/vocabulary/src/card_text/statics.rs` + `mod.rs`: `enters_with_read_ahead` removed;
  `crates/vocabulary/src/events/move_to_zone.rs`: its `modified` arm removed.
- `crates/rule-engine/__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: the read-ahead branch is
  gone; `ask_choose_number_choice` asks the same Modes choice (0..final chapter, from characteristics)
  for an `AsEnters { ChooseNumber }`, and `apply_choose_number_answer` finishes through the same
  `chosen_counters`/`chosen_follow_up` as devour/amplify, with the chosen number = Modes index + 1.

### Touched outside the home area

- `crates/vocabulary/src/logic/chosen_as_enters.rs`: doc now also names the 702.155b choose-a-number
  choice as a source of `ChosenAsEntersCount`.
- New vocabulary blocks: `EnteringChoice::ChooseNumber` and `YOU.choose_number()` (the only new kinds).

### Heads-up for other branches

- `EnteringModification::ReadAhead` and `card_text::enters_with_read_ahead` are gone; branches naming
  them must switch to the `as_enters(YOU.choose_number()).then(...)` form above.
- `EnteringChoice` has a third variant; exhaustive matches on it need a `ChooseNumber` arm (614 returns
  `None` candidates for it: it is asked as a Modes choice, not a pick).
