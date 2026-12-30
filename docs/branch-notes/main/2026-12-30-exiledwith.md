## 2026-12-30 (exiledwith: cards say `cards_exiled_with(THIS)`)

### Agreed with the user

- Brief `exw/brief-exiledwith.md`: `the_exiled_card()` becomes `cards_exiled_with(THIS)`
  (plural, no "the", taking `THIS` because the card says it and no other argument has a use);
  a real card whose own pair exiles several cards and returns them is tested, each card to
  its own owner (607.3). Pairs granted by an effect (607.5) and the numbering gaps in the
  notes are not in this job and stay as they are.

### Changed

- `crates/vocabulary/src/card_text/arg_refs.rs`: `the_exiled_card()` renamed to
  `cards_exiled_with(this: terms::This)`; re-export updated in `card_text/mod.rs`.
  `ArgRef::ExiledByPair` keeps its name: it still fits (the cards exiled by the pair).
- Cards/keyword now write `put(cards_exiled_with(THIS))`: Journey to Nowhere, Watcher for
  Tomorrow, champion (702.72). Test names carrying the old word renamed; the `r607_2a` and
  champion `# Notes` updated.
- `crates/rule-engine/mtds/effect_performer/kind_and_targets.rs`: a `PutIntoZone` of
  `ArgRef::ExiledByPair` targets every resolved card (607.3), so the returning put acts on
  each, each move to its owner's zone (`move_to_zone` reads the owner per object).
- `crates/rule-engine/mtds/pair_numbering/number_trigger_pairs.rs`: an `Each(_, Exile)`
  effect opens a linked pair like a bare `Exile` does.
- `crates/vocabulary/src/logic/each.rs`: `Each::exile()` (“exile each …”, 701.13a).
- New test card Realm Razer (Scryfall 2026-12-30): “exile all lands” /
  “return the exiled cards … tapped under their owners' control”, written
  `each(land()).exile()` and `put(cards_exiled_with(THIS)).from(EXILE).tapped()…`.
  Its test in `r607_2a_linked_abilities.rs` (seen red first: the Forest did not return)
  proves both owners' lands return tapped to their owners.

### Touched outside the home area

- `crates/rule-engine/tests/keywords/hideaway.rs`: one test renamed (old word).
- `crates/vocabulary/src/terms/arg_ref.rs`: `ExiledByPair` doc wording only.

### Heads-up for other branches

- `the_exiled_card()` no longer exists; use `cards_exiled_with(THIS)`.
- New public names: `card_text::cards_exiled_with`, `Each::exile`, fixture `REALM_RAZER`.
- A copied trigger still cannot be played, so several cards from a copied Journey cannot
  arise that way; Realm Razer covers several from one pair exiled by the first ability itself.
