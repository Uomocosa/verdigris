## 2027-01-01 (online-looks: looks on phones, blocks chosen once, casts priced by their way)

### Agreed with the user

- The orchestrator makes visual fixes itself, because workers cannot see pictures (2027-01-01).

### Changed

- This commit. The title uses a static bold Cinzel; mana symbols sit under the deck name on narrow screens; the link stays in its box.
- "Connection lost" darkens the board and stands where questions stand, off the hand.
- On phones "New game", "Concede" and "i" have readable text; the first two are wider.
- `MagicMatch` remembers the declare step whose attackers or blockers were chosen (`declared_step`): they are offered once, then the button says "Pass".
- A cast by another way (morph, flashback, ...) is offered and paid for that way's mana cost, and its text says so: "Cast Zoetic Cavern with morph".

### Touched outside the home area

- `crates/rule-engine/src/actions/mod.rs`: re-exports `CastForm`.

### Heads-up for other branches

- Cost increases and reductions are not counted for a cast by another way; the engine still refuses one that cannot be paid.
- The turn and phase line under the phone's phase symbols is still small.
