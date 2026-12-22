## 2026-12-21 (ciphercopy: copy the encoded card and cast the copy, 707.12)

### Agreed with the user

- 702.99a's granted trigger is two "may"s as printed: "you may copy the encoded card" (the
  copy is created in exile, the same zone as the encoded card, 707.12) and "you may cast the
  copy without paying its mana cost" — really cast through the shared cast-during-resolution
  path (608.2g, 601.2a–i, 118.9), so targets, modes, additional costs and "whenever you cast"
  triggers (601.2i) all see it. Not cast, the copy ceases to exist (704.5e). The caster is the
  creature's controller; the copy's owner is its creator (707.10).
- Each granted ability knows which encoded card gave it, substituted from the continuous
  effect's source when characteristics are read, so two encoded cards each copy their own.
  If that card has left exile before the ability resolves, there is nothing to copy (608.2h).
- A copy of a cipher spell is not represented by a card (108.2, 702.99a), so its own cipher
  ability does not ask to encode it. Modelled as `Condition::RepresentedByCard`.

### Changed

- Vocabulary: `EffectKind::CopyCard` + `copy_card()` builder (707.12);
  `Condition::RepresentedByCard` + `represented_by_card()` (108.2); cipher's granted effect
  is now `YOU.may(copy_card(ENCODED_CARD)).then(cast_without_paying(created))` and
  `encoded_on()` is gated on `represented_by_card().of(THIS)`.
- Rule-engine: `stack::CardCopy` marker (distinct from `SpellCopy`: it is cast) carried
  through cast-during-resolution onto the stack, through zone moves (`r400_6`), despawned by
  `r608_2n` for instant/sorcery copies and by `r704_5e` outside stack/battlefield (skipped
  while its cast is still offered in `PendingFreeCasts`). `EffectOutput::CreateCardCopy`
  spawns the copy in the subject's zone; the performer creates nothing when the subject is
  no longer in a zone (608.2h). Characteristics substitution names the granting card in each
  granted ability (`with_effects`). Second real cipher test card: Shadow Slice
  ({4}{B} sorcery, "Target opponent loses 3 life. Cipher", Scryfall), registered with
  Last Thoughts in both `all_cards` registries.
- Tests (same `r608_2d_choose_on_resolution.rs` scenario, un-ignored and extended): accept
  copy + accept cast (draws, original stays encoded, copy gone); accept copy + decline cast
  (uncast copy ceases, nothing drawn); decline copy. Two different encoded cards (Last
  Thoughts + Shadow Slice) each copy their own card. Monastery Swiftspear's prowess sees
  the cast copy. Pull from Eternity removing the encoded card before the trigger resolves
  offers no copy (608.2h).

### Touched outside the home area

- `r608_2_r608_2c_resolve.rs`: the yes-branch of a may-or-else now carries the may subject,
  so a `choose` inside it is made by the may's chooser (608.2d) instead of the players the
  rest of the effect affects (a targeted cipher spell asked its target).
- `perform_choose_effect.rs`: a choose request's `then` no longer binds `Chosen` to the
  spell's own target at creation; it stays symbolic until the answer is applied.
- New vocabulary items other crates read: `EffectKind::CopyCard`, `Condition::RepresentedByCard`,
  `stack::CardCopy`, `EffectOutput::CreateCardCopy`.

### Heads-up for other branches

- A cast copy of a permanent spell is not modelled as becoming a token (707.10f); cipher
  copies today are instants/sorceries only. Copying a permanent spell by other means still
  enters as the copy entity itself (see `r704_5e` Notes).
- `Condition::RepresentedByCard` has no datalog translation (unsupported, like
  `Condition::Spell`); the direct evaluator answers it (no `SpellCopy`/`CardCopy` marker).
