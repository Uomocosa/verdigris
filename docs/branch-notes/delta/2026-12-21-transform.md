## 2026-12-21 (transform: a double-faced permanent transforms or converts in place, 701.27/701.28)

### Agreed with the user

- Two events, `Transform` (701.27) and `Convert` (701.28), each attempted, resolved and
  announced like the other keyword actions, sharing one way to turn the card over
  (`CardDefinition::turn_over`).
- Turning over is not turning face up or face down (701.27b): no `FaceDown` marker and no
  708 event. The permanent is never respawned (712.18).
- Later sentences go in the rule files' `# Notes`: “transforms into” triggers (701.27e),
  once per ability on the stack (701.27f/701.28e), front face in other zones (712.8a),
  casting or entering with a back face, mana value of a back face (712.8e).

### Changed

- Vocabulary: `events::Transform`/`events::Convert` (`permanent`, `cause`), `EffectKind::Transform`/
  `Convert` and the `transform(..)`/`convert(..)` builders, `HATCHLING` counter const,
  `cards::double_faced(kind, front, back)` builder, and `CardDefinition::turn_over` (refuses
  single-faced (701.27c/712.9), meld (712.4c) and instant/sorcery other face (701.27d/712.10)).
  Fixture: Ludevic's Test Subject // Ludevic's Abomination (Scryfall-verified 2026-12-21), in
  the vocabulary and rule-engine test-card registries.
- Engine: performer arms in `perform_status_effects`, `AnyEvent::Transform`/`Convert`,
  registration in the settle pipeline before the layer pass, datalog/solver/registry entries.
  Rules: `r701_27a_transform` and `r701_28a_convert` — turn the up face over in place on
  `Resolve`, write `Did` only when something turned.
- No commits (worker copy; the orchestrator merges).

### Touched outside the home area

- `crates/vocabulary/src/logic/card_definition.rs` (`turn_over` next to `set_up`),
  `crates/vocabulary/src/card_text/cards.rs` (the `double_faced` builder), and the
  test-card registries in both crates. Shared registries (`any_event.rs`, `effect_kind.rs`,
  `card_text/mod.rs`/`effects.rs`, `settle_pipeline.rs`, `register_messages_and_resources.rs`)
  got only the new lines.

### Heads-up for other branches

- The rule systems live in the settle pipeline (next to turn-face-down), not the priority-action
  set: the layer pass after them re-reads the up face in the same settle.
- Front face in other zones (J14.2) has to know: `move_object` still clones the up face, so a
  transformed permanent that leaves the battlefield currently carries its back face into the
  new zone. Day and night (J17) has to know: turning over writes no marker and announces only
  `Did<Transform>`/`Did<Convert>`; a “transformed permanent” predicate (701.27g) is J14.4b.
- Ludevic reads like the printed card: put a hatchling counter, then if five or more, remove
  all and transform (a `then` follow-up evaluated after the settle between instructions,
  608.2c). The `PutCounters` resolver therefore runs in the settle pipeline
  (`settle_pipeline.rs`, after `MoveToZone`), not the resolution-actions pipeline, so the
  following instruction reads counters after the put (608.2h).
