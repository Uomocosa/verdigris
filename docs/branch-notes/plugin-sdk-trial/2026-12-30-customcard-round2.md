## 2026-12-30 (customcard round 2: the scenario with both cards passes)

### Agreed with the user

Round 2 brief: the joint-cast scenario is an unmet goal, not a known bug. Log first
(`verdigris::601.2a` trace), one native control, fix the cause.

### Changed

- Baseline did not compile: the round-1 merge fix (`Filter::supertype` →
  `card_text::supertype` in `mtds/game/all.rs`, `mtds/game/ask.rs` tests) was lost when
  round 1 was rebased linear for landing. Restored it (3 call sites).
- The cause was the scenario test's own setup, not the engine and not the plugin: Moss
  Librarian's mill trigger puts 3 cards into the graveyard at once, so CR 404.3 asks the
  owner to arrange them (`assign_graveyard` choice blocks priority) before anyone can
  cast the Lantern; and the Lantern must be re-queried on the battlefield after resolving
  (new object, 400.7e) before activating its ability. The native control (same sequence,
  native cards, first game of the process) failed identically, ruling out plugin bytes,
  first-game cache state and `build_program` (`TranslationFailures([])`).
- `plugin_cards_are_cast_and_do_what_they_say` now answers the arrange choice and
  activates via the battlefield Lantern; assertions unchanged. Removed the `ignore` and
  the known-bug paragraph in `__comprehensive_rules__/r601_2a_cast.rs` # Notes.

### Tests

`just tp verdigris-rule-engine`: 2334 passed, 16 skipped. Lint and clippy clean.
