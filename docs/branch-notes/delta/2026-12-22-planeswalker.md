# 2026-12-22 planeswalker: planeswalkers enter with their loyalty (306.5)

## 2026-12-22 (planeswalker: printed loyalty and 306.5b enters-with-loyalty counters)

### Agreed with the user

- Brief `kw/planeswalker` (plan-compleated job 1): printed loyalty sits where
  power/toughness sit; mechanism only — no loyalty abilities, no damage to
  planeswalkers, no loyalty state-based action (each recorded).

### Changed

- `CardFace.loyalty: Option<u32>` (306.5a) next to `power_toughness`, with
  `cards::planeswalker(name, cost, loyalty)` and
  `CardDefinition::from_planeswalker(name, cost, loyalty)`; both write the
  306.5b intrinsic ability once (`enters_with(loyalty * LOYALTY)`, a 614.1c
  replacement through the existing pipeline, like a Saga's lore).
- `LOYALTY` counter id (`306.5b/loyalty`) and `TAMYIO` planeswalker subtype
  (205.3j) constants.
- `Characteristics.loyalty`: printed off the battlefield (306.5a), the loyalty
  counter count on it (306.5c, in `with_counters`).
- Tamiyo, Compleated Sage fixture (loyalty 5): differences recorded in the
  fixture file — `{G/U/P}` written as `{G/P}` (hybrid symbols unsupported in
  `Cost`), compleated keyword and loyalty abilities not written yet.
- Tests in `r122_6_put_counters.rs`: cast enters with 5 loyalty counters;
  put onto the battlefield without casting (The Mind Stone return) enters
  with 5.

### Touched outside the home area

- Every `CardFace` literal gained `loyalty: None` (or the combined faces'
  `left.loyalty.or(right.loyalty)`), and the two `Characteristics` literals
  gained `loyalty: None`.

### Heads-up for other branches

- `CardFace` and `Characteristics` each gained a field: struct literals
  elsewhere must name it.
- Not modelled, recorded in the constructors' `# Notes`: loyalty abilities
  (306.5d/606), damage to planeswalkers (306.8), loyalty 0 going to the
  graveyard (704.5i). A planeswalker spawned on the battlefield by MockGame
  setup has 0 loyalty counters, as with other enters-with abilities.
- Compleated (702.150a) is the next job; it needs a hybrid-Phyrexian cost
  symbol, which `Cost` cannot write today.
