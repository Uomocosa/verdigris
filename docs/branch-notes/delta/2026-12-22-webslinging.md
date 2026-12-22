## 2026-12-22 (webslinging: CR 702.188)

### Agreed with the user

- Brief-driven (no separate user decision this job): a spell is cast for its web-slinging cost
  by also returning a tapped creature its controller controls to hand; done when that cost is
  paid through `MockGame` and the cost is not offered with no tapped creature.

### Changed

- New keyword `web_slinging(mana)` (`keywords/r702_188a_web_slinging.rs`): an
  `AlternativeCost` from hand whose offering condition is a tapped creature the caster
  controls (`count(...).is(at_least(1))`), with one return-to-hand part.
- New `CastCostPart::ReturnToHand` (`terms/cast_cost_part.rs`, helper `return_to_hand`):
  chosen at 601.2e in `r601_2e_legality.rs` (engine adds “you control” and “tapped”), paid at
  601.2h in `pay_cast_cost_parts.rs` as a `MoveToZone` to the owner's hand.
- Fixture Spider-Man, Web-Slinger ({2}{W}, 3/3; web-slinging {W}; Scryfall text) in the
  vocabulary and rule-engine testing registries, plus a keyword sample. Tests in
  `r601_2h_pay.rs`: cost paid with the return (bears to hand, {W} paid, alternative marker
  asserted, spider enters), and no tapped creature means the web-slinging cast is refused
  (`CannotCast`) with nothing paid or moved.

### Touched outside the home area

- Card registries only: vocabulary and rule-engine testing `mod.rs` / `all_cards.rs` (plus the
  two testing `mod.rs` re-export lists) gained `SPIDER_MAN_WEB_SLINGER` lines, and
  `keyword_samples.rs` gained the `web_slinging` sample.
- `terms::CastCostPart` gained a variant (a type other crates read): `ReturnToHand` with
  `count`/`min_count`/`from_zone` (battlefield)/`filter` arms.

### Heads-up for other branches

- Deviation, recorded in the keyword file's `# Notes`: a creature tapped only by a mana
  ability during casting (Scryfall ruling 2025-09-19) cannot be returned, because the part is
  chosen at 601.2e, before the 601.2g mana window, and the offering condition is checked as
  the cast is proposed. No test reaches that case through the current cast flow.
- The fixture omits the Spider subtype: there is no `SPIDER` subtype constant yet (as Giant
  Spider also omits it).
