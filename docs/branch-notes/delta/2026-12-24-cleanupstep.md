## 2026-12-24 (cleanupstep: the next cleanup step is any player's)

### Agreed with the user
- "the next cleanup step" (Waylay's knight tokens, 603.7b) names no player, so it is any player's cleanup step.
  Decided in the brief (2026-12-24, rest of bug 1, batch 1).

### Changed
- `TriggerEvent::beginning_of_next_cleanup()` now uses `logic::Players::All` instead of `Players::You`
  (`crates/vocabulary/src/terms/trigger_event.rs`). The knight token is its only user (grep `beginning_of_next_cleanup`).
- Test `waylay_on_the_opponents_turn_is_gone_after_that_turn` added to r603_7
  (`crates/rule-engine/__rules__/r603_7_delayed_triggered_abilities.rs`). Red before the fix: 3 knights left at
  the opponent's cleanup. Green after. The existing Waylay tests (`r514_3a_cleanup_reentry.rs`,
  `r400_6_move_to_zone.rs`) both cast on their own turn, so none reaches the opponent's turn.
- r603_7 `# Notes`: the sentence saying the knight token names only the controller's turn is removed.

### Touched outside the home area
- `crates/vocabulary/src/terms/trigger_event.rs`: a constructor's players changed (shared crate, one line).

### Heads-up for other branches
- `beginning_of_next_cleanup()` now fires at any player's cleanup step. Any new card that means "your next cleanup" must use `the_next(CLEANUP).of(YOU)`, not this constructor.
