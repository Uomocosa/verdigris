## 2026-12-22 (aftermath: graveyard-only half, exiled when it leaves the stack, CR 702.127)

### Agreed with the user

- Brief `kw/aftermath`: the aftermath half is cast only from the graveyard and is
  exiled when it leaves the stack. All through `MockGame`, all checks green. Real
  card: Consign // Oblivion (Scryfall: Consign {1}{U} Instant — return target
  nonland permanent to its owner's hand; Oblivion {4}{B} Sorcery — Aftermath,
  target opponent discards two cards).

### Changed

- Keyword `aftermath()` in `crates/vocabulary/src/keywords/r702_127a_aftermath.rs`:
  two of 702.127a's three static abilities as rule changes — a `NOT_IN_HAND` waiver
  while the spell is in its caster's graveyard (the disturb shape), and a
  `MoveToZone` exile-instead gated on the new `Condition::CastFromZone(Graveyard)`
  (the flashback shape, minus the paid-alternative-cost condition: aftermath is
  cast for the half's own mana cost, 709.3a). The third ability ("can’t be cast
  from any zone other than a graveyard") is the face-aware gate below.
- `Condition::CastFromZone(ZoneName)` (`crates/vocabulary/src/logic/condition.rs`):
  "was cast from the named zone", read from the spell's `CastFromZone` marker
  (`mtds/rules/was_cast_from.rs`, with the `LeftZone` fallback the paid-cost
  conditions use). Rust-evaluated only; Datalog gets the usual unsupported gap
  (`mtds/condition/unsupported.rs`, testing `sample.rs`).
- `split_half_usable` (`crates/rule-engine/mtds/rules/split_half_usable.rs`) gained
  the chosen face: a half with aftermath is usable only from its caster's
  graveyard — even against another effect's allowance — and the other half keeps
  the normal permission minus that graveyard, so aftermath's own waiver cannot
  admit it. `CardDefinition::aftermath_on(face)` says which half carries it.
- `form_facts`: split/fused forms now also carry `cast_form_alternative`, so the
  Datalog program's `NOT_IN_HAND` rule applies the same announced-form gate the
  Rust evaluator applies; before, the gate existed only on the Rust side.
- `fused_usable` refuses a split card with aftermath on either half (fused casts
  from hand, 702.102a against 702.127a).
- Fixture: Consign // Oblivion in both testing pools; tests in `r601_2a_cast.rs`
  (chained Consign→Oblivion exile, both halves refused from the wrong zone, a
  countered Oblivion still exiled) and in `split_half_usable.rs`.

### Touched outside the home area

- `crates/vocabulary/src/logic/condition.rs` + `mtds/condition/unsupported.rs`:
  the new `CastFromZone` condition variant (every exhaustive `Condition` match
  gained its arm; `eval_with_proposal` reads it through the new
  `Rules::was_cast_from` delegate).
- `crates/vocabulary/src/keyword_samples.rs`: the `aftermath` sample row.
- `crates/rule-engine/mtds/rules/eval_with_proposal.rs`: six arms compressed to
  one line each (clippy's 100-line limit; the function is `#[rustfmt::skip]` and
  already had longer one-line arms). Behaviour-preserving.
- Testing-pool registrations in both crates (`mod.rs`/`all_cards.rs` lists).

### Heads-up for other branches

- `Condition` gained `CastFromZone(ZoneName)`; exhaustive matches on `Condition`
  need the new arm (Datalog translation returns unsupported, like
  `PaidAlternativeCost`).
- `split_half_usable` takes the chosen `Face`; `announced_form_usable` passes it.
- Known bugs recorded in the aftermath keyword's `# Notes`: another effect
  allowing cast from a graveyard should admit *either* half (Scryfall ruling
  2017-04-18), but the half without aftermath stays refused here because the gate
  cannot tell that effect's waiver from aftermath's own — no pool card grants
  casting from a graveyard, so no `MockGame` test reaches it. Copies of an
  aftermath spell are not exiled instead (they were not cast from a graveyard);
  no pool card copies one.

### Refresh (parent merged in, assist/suspend/impending included)

- Three list conflicts, each resolved as the union keeping both sides: `aftermath`
  and `impending` in `card_text/mod.rs`; `CONSIGN_OBLIVION` with `ANCESTRAL_VISION`
  and `DURKWOOD_BALOTH` in both testing-pool re-export lists. No markers remain.
- All checks re-run on the merged state: `just fmt`, `just lint`, `just clippy`,
  check-quotes (0 mismatches) and `just test` all exit 0.

### Refresh 2 (parent merged in, fused split fix included)

- One conflict in `r601_2a_cast.rs`, resolved keeping both sides: the four
  aftermath tests (`consign_from_hand_then_oblivion_from_the_graveyard_exiles_the_card`,
  `oblivion_cannot_be_cast_from_hand`, `consign_cannot_be_cast_from_the_graveyard`,
  `a_countered_oblivion_is_exiled_instead_of_the_graveyard`) and the incoming
  `fused_wear_tear_without_an_enchantment_to_target_cannot_be_cast`. No markers remain.
- All checks re-run on the merged state: `just fmt`, `just lint`, `just clippy`,
  check-quotes (0 mismatches) and `just test` all exit 0.
