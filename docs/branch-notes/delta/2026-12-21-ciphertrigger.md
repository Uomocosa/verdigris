## 2026-12-21 (ciphertrigger: encoded creature has cipher's triggered ability)

### Agreed with the user

- 702.99a's second ability is a static ability of the exiled card (113.6b, functions in exile)
  giving the linked creature a triggered ability, read from the ENCODED link every moment
  (611.3a). No new duration, no effect spawned at encoding, no clean-up rule. "You" is the
  creature's controller (702.99c). The granted effect (copy the encoded card, cast the copy,
  707.12) is the next job; here it does nothing on resolution.

### Changed

- `crates/vocabulary/src/keywords/r702_99a_r702_99b_r702_99c_cipher.rs`: `cipher()` now carries
  the static ability — `all(permanent() & linked_to(ENCODED, THIS))` gains
  `GainAbilities([whenever THIS.provided(DEAL_COMBAT_DAMAGE & recipient is a player) -> Nothing])`,
  `functions_in(Exile)` (613.1f layer 6 when applied).
- `crates/rule-engine/__rules__/r611_3a_static_effects.rs`: static sources no longer require a
  Controller; a source in exile with a `functions_in(Exile)` ability spawns its continuous
  effect, and spawned effects survive while the source is in its stated zone (611.3b) instead
  of only on the battlefield. Battlefield sources unchanged.
- Tests in `crates/rule-engine/__rules__/r608_2d_choose_on_resolution.rs` (same Last Thoughts
  scenario, extended): one encoded card → one granted trigger on the stack; two encoded cards
  → two, ordered by and controlled by the creature's controller; creature leaves (Unsummon) and
  comes back → no trigger, card stays exiled. The old ignored copy-cast test stays ignored,
  now `needs cipher copy-card cast (707.12)`.

### Touched outside the home area

- `r611_3a_static_effects.rs` (rule-engine `__rules__`): the source query widened from
  Controller-having battlefield permanents to also exile sources, gated per ability by
  `functions_in_zone` (default battlefield). Any future exile/graveyard-functioning static
  ability now spawns through this rule instead of being silently skipped.

### Heads-up for other branches

- The granted triggered abilities are identical clones in the creature's characteristics: the
  exiled card that granted each is recorded only as the spawning `ContinuousEffect`'s source.
  The 707.12 copy-cast job must thread that provenance (or another per-source marker) before
  each ability can mean its own encoded card at resolution. Flagged in the cipher keyword's
  `# Notes`.
