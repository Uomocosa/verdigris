## 2026-12-30 (c6-notetests: tests for differences that so far exist only as notes, 903.9b offered once per change)

### Agreed with the user

Nothing asked in this job; the brief (`brief-notetests.md`, c6) decided each task:
903.9b gets a test and a fix, the ripple and hybrid-cost differences get tests
(ignored known bugs if red, no fix), `Has(Creature)` is check-only.

### Changed

- `r903_9b_commander_to_command_zone_instead.rs`: the declining test now asserts the
  exact questions in order (command zone offered beside the card's own exile
  replacement, its decline branch right after its offer; then the exile replacement
  alone, declined; then no question). It was red before the fix: the command zone
  was offered a third time after both declines.
- `r614_1a_r614_5_r616_1_replacement_effects.rs`: `still_applies` re-offers 903.9b
  only when another replacement changed the event since it was last offered
  (`commander_event_changed`, the event's named arguments recorded per instance in
  the new `ReplacementState::commander_offers`,
  `crates/rule-engine/src/rules/replacement_state.rs:9`); a decline changes
  nothing. The last-applied-instance condition is gone. No card in the pool changes
  a hand-or-library move into another, so the re-offer arm has no test; the `# Notes`
  in both files say so and name the search.
- `r701_20a_reveal_top.rs`: new ignored known-bug test
  `a_rippled_cast_rule_of_law_prohibits_stays_in_the_library` (a rippled cast gets
  no legality verdict, so Rule of Law does not prohibit it); the `# Notes` now say
  ordinary cards reach the gap, not only epic.
- `r601_2h_pay.rs`: new ignored known-bug test
  `activating_parapet_watchers_announces_the_colour_paying_its_hybrid_cost` with
  the new real-card fixture `Parapet Watchers` (`{W/U}: This creature gets +0/+1
  until end of turn`, Scryfall 2026-12-30); the `# Notes` no longer say no fixture
  reaches an activated ability's hybrid cost.
- `r611_3a_static_effects.rs`: the bare-`Has(Creature)` note now records the search
  (no card definition or keyword uses the bare marker for a static effect or an
  enter trigger; only the event restrictions do). No code change.

### Touched outside the home area

- `crates/rule-engine/src/rules/replacement_state.rs`: one new field,
  `commander_offers`, on `ReplacementState<E>` (read by the 614 pipeline only).
- `crates/rule-engine/src/testing/cards/parapet_watchers.rs` (new) and its two
  registration lines in `mod.rs` / `all_cards.rs`: the real card for the 601.2h test.

### Heads-up for other branches

- 903.9b is no longer re-offered after another replacement merely applied or was
  declined; it is re-offered only after the event's named arguments changed.
- `docs/refactors/commander-return-instance-rebuilt-to-compare.md` still stands
  (not done here, brief scope): `commander_return_instance` still rebuilds the
  instance for the equality comparison in `still_applies`.
- Two new ignored known-bug tests (ripple vs Rule of Law; hybrid cost of an
  activated ability) join the `known bug:` list.
