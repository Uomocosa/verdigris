## 2026-12-25 (b9compleated: compleated as instead-enters-with counters)

### Agreed with the user

- Behaviour kept; the existing compleated tests prove it. No new test.
- Compleated is written in its keyword file in the words of 702.150a with general
  pieces; no new per-keyword variant. The 616.1 order note (compleated taken after
  every other entering replacement, choice of order not asked) is kept with the code.

### Changed

- `crates/vocabulary/src/keywords/r702_150a_compleated.rs`: the replacement is now
  `instead_enters_with((entering_counters(LOYALTY) -
  terms::KeywordAmount(2) * phyrexian_life_paid()) * LOYALTY)`; the `# Notes`
  order paragraph moved here from the 614 file's compleated branch.
- `crates/vocabulary/src/terms/amount.rs`: new general amounts
  `Amount::PhyrexianLifePaid` and `Amount::EnteringCounters(CounterId)`;
  `Amount::Minus` now subtracts an `Amount` (saturating, 107.1b), with a
  `Sub<Amount>` impl beside `Sub<u32>`.
- `crates/vocabulary/src/card_text/statics.rs` + `mod.rs`: builders
  `phyrexian_life_paid()`, `entering_counters(kind)` and `instead_enters_with(..)`;
  `compleated_entering` removed.
- `crates/vocabulary/src/terms/entering_modification.rs`:
  `EnteringModification::Compleated` removed, general
  `InsteadEntersWithCounters(Box<CounterAmount>)` added (boxed: the unboxed
  variant grew the enum past clippy's large-enum-variant threshold);
  `crates/vocabulary/src/events/move_to_zone.rs` + `mtds/move_to_zone/
  instead_enters_with_counters.rs`: its `modified` arm replaces the entering
  counters of the kind (an unresolved amount leaves the move unchanged).
- `crates/rule-engine/__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`:
  `apply_compleated` and its branch are gone. `resolve_entering_amount` also
  resolves `InsteadEntersWithCounters` and the new amounts (`PhyrexianLifePaid`
  from the spell's record, `EnteringCounters` as the sum of fixed entering
  counters of the kind, `Minus` saturating); the last replacement step is now
  matched on the general variant.
- `crates/vocabulary/src/terms/cast_form.rs`, `keywords/r702_101a_extort.rs` and
  the effect-performer amount matches: `Minus` payload and the new amount arms
  (`=> 0` outside entering resolution, like `ChosenVariable`).

### Touched outside the home area

- New vocabulary blocks: `Amount::PhyrexianLifePaid`,
  `Amount::EnteringCounters`, general `Amount - Amount`, and
  `EnteringModification::InsteadEntersWithCounters` with `instead_enters_with(..)`.
  `Amount::Minus(Box, u32)` became `Minus(Box, Box)`; exhaustive matches on
  `Amount` need the two new arms, and `Minus` constructions now take a boxed
  amount (extort's `count - 1` and cleave's amount recursion were updated).

### Heads-up for other branches

- `EnteringModification::Compleated` and `card_text::compleated_entering` are
  gone. Branches naming them must switch to the keyword's general form above.
- An "instead enters with counters" replacement is taken after every other
  entering replacement in the 614 pipeline (the compleated order note); the
  616.1 choice of order against other enters-with replacements is still not asked.
