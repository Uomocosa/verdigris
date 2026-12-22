## 2026-12-22 (prototype: cast prototyped, CR 702.160, 718)

### Agreed with the user

- Brief `kw/prototype`: a prototype card can be cast prototyped with the other mana cost,
  colour, power and toughness, and keeps them as a permanent; elsewhere it has the normal
  ones. All through `MockGame`, all checks green. Real card: Rust Goliath (Scryfall:
  Prototype {3}{G}{G} — 3/5; reach, trample; normal {10} 10/10).

### Changed

- `CastForm::Prototype(KeywordId)` in `crates/vocabulary/src/terms/cast_form.rs`: considered
  definition is the printed card with only its alternative set (718.3a–b), via
  `terms::PrototypeAbility`; `for_alternative_cost` decodes the prototype keyword id to it.
- Keyword `prototype(cost, pt)` in
  `crates/vocabulary/src/keywords/r702_160a_prototype.rs` (id `702.160a/prototype`): inset
  mana cost and power/toughness as `terms::PrototypeAbility` parameters, usable from hand.
- `terms::Prototyped` component (mirroring `Bestowed`): inserted on the stack in
  `r601_2a_cast`, read by `Rules::characteristics` and the `r613` layers, carried
  stack-to-battlefield only in `r400_6` (718.3b/718.4).
- Copies: `perform_copies` carries `Prototyped` to a spell copy (718.3c);
  `copied_definition` gives a permanent copy only the alternative characteristics (718.3d).
- `announced_form_usable` (`rules.rs`), `legal_modes` and `alternative_cast_costs_from`
  treat `Prototype` like the other alternative-cost forms.
- Fixture: Rust Goliath in both testing pools.

### Touched outside the home area

- `crates/rule-engine/mtds/effect_performer/copied_definition.rs`: a prototyped permanent
  copied as a token now gets its alternative characteristics (718.3d), beside the face-down
  copy it already handled.
- `crates/rule-engine/__rules__/r707_10_copy_spell.rs`: spell copies carry `Prototyped`.
- Testing-pool registrations in both crates (`mod.rs`/`all_cards.rs` lists).

### Heads-up for other branches

- `CastForm` gained `Prototype(KeywordId)`; exhaustive matches on `CastForm` need the new arm.
- Two ruling differences are recorded in the keyword file's `# Notes` (prototype from a
  non-hand zone; prototype combined with another alternative cost) — no pool card reaches
  either today.
