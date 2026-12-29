## 2026-12-29 (c6-commander: 903.9b, a commander put into hand or library may go to the command zone)

### Agreed with the user

- c6 plan milestone 2, job `commander` (brief in the orchestrator work dir): fix the known
  bug `a_bounced_commander_may_go_to_the_command_zone_instead_of_hand` and the refactor entry
  `shared-question-infers-joining-from-candidates`. Decided in the brief: the owner decides
  903.9b (not the controller), the library case is tested too, and a commander controlled by
  an opponent still returns at its owner's choice.

### Changed

- New rule file `crates/rule-engine/__comprehensive_rules__/r903_9b_commander_to_command_zone_instead.rs`:
  903.9b is a replacement effect whose source is the commander card itself. `Rules::replacements`
  (mtds/rules/replacements.rs) appends its instance for a `MoveToZone` whose object is
  commander-designated and whose destination is its owner's hand or library; the pipeline
  offers the owner's may as the split optional replacement. The bounced-commander known-bug
  test moved here from r903_9a, un-ignored, and its setup corrected (the final priority pass
  that resolves Unsummon was missing). New tests: decline to hand, Time Ebb to the library,
  opponent-controlled commander (allowed Act of Treason on P2's turn; a sorcery cannot be
  cast on P1's turn). A destroyed commander still returns by 903.9a (existing tests).
- r614 pipeline (`r614_1a_r614_5_r616_1_replacement_effects.rs`): when the only options are one
  optional replacement's accepted/declined pair, the may effect's own chooser answers (903.9b:
  the owner, via `may_chooser`); the 903.9b instance is exempt from 614.5's once-only filter
  once another replacement has applied since it did (not right after its own decline, where
  re-offering the unchanged event would loop). Helpers extracted from `choose` (`still_applies`,
  `split_pair_chooser`, `expand_outcome`) to keep it under the line limit.
- Shared questions: only shareable asks join one question — `MAY` and the 903.9a commander
  choice (`COMMANDER_RETURN` in constants.rs, used by r903_9a and the ask queue). A `MAY` ask
  joins only asks of the same source, so `source` is never dropped by guessing (rebound and
  miracle match their answers on `choice.source`); the 903.9a choice joins across commanders
  because its candidate is its source. Devour, attack-cost, reveal-cast, splice and payment
  asks are now always asked one after another with their source intact.
- New fixture Time Ebb (real card, "Put target creature on top of its owner's library.",
  Scryfall fetched 2026-12-29): vocabulary reference + rule-engine wrapper, registered in
  cards/mod.rs (both crates) and ALL_CARDS. The engine has no put-on-top-of-library event;
  the fixture's put into the library lands at the bottom (401.4 appends) — recorded as a new
  refactor candidate, `docs/refactors/put-on-top-of-library-not-modelled.md`.
- Deleted `docs/refactors/shared-question-infers-joining-from-candidates.md` (done).
- Checks: `cargo fmt`, `just lint` clean, `just clippy` clean, check-quotes mismatches: 0 on
  the three rule files touched. Tests: red first for the bounced commander (failed as the
  `#[ignore]` said); green in the final batch — 42 tests over r903_9a, r903_9b, r614,
  replacements, ask queue/first_queued, miracle, rebound and r400_6.

### Touched outside the home area

- `crates/rule-engine/mtds/rules/replacements.rs` (the synthetic 903.9b instance),
  `crates/rule-engine/__comprehensive_rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`
  (chooser + 614.5 exemption — the same file the `replace` job edits; expect a rebase there),
  `crates/rule-engine/src/constants.rs` + `lib.rs` (new `COMMANDER_RETURN` choice id),
  vocabulary fixture `crates/vocabulary/src/testing/cards/time_ebb.rs` and its registrations.

### Heads-up for other branches

- A commander move to hand or library now opens a replacement question to its owner during
  resolution; scripts that bounce a commander must answer `choose_replacement(0|1)` as the
  owner. 903.9c (melded/merged commander) is not modelled: no meld fixture exists and no
  merged permanent is a commander in the pool.
- Two `MAY` asks of one player with different sources no longer share one question; tests
  that answered joined may picks must answer each separately.
