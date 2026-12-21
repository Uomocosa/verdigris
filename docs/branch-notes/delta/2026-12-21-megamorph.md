## 2026-12-21 (megamorph: cast face down, turn face up for its megamorph cost with a +1/+1 counter, J08.8)

### Agreed with the user

- "While being turned face up, not afterward" (708.11): no moment in which the
  permanent is face up without its counter, no trigger, nothing on the stack.
  A trigger that looks at the permanent sees the counter.
- Turned up by an effect or another way: no counter. The cause of the turn-up
  says how it was paid (`turn_up_cause`); 614.1e makes "As [this permanent] is
  turned face up" a replacement effect.
- "A megamorph cost is a morph cost" (702.37b): anything that works for morph
  works for megamorph; megamorph keeps its own keyword name.
- Morph, megamorph and disguise share one mechanism; no check for a keyword by
  name in the engine.

### Changed

- Vocabulary: new keyword `megamorph` (`r702_37b_megamorph.rs`, id
  `702.37b/megamorph`, cause `702.37b/turn-face-up`) on the shared
  `FaceDownAbility`, which gains `turned_up: Vec<TurnedUpModification>`
  (morph/disguise empty; new term `terms/turned_up_modification.rs`).
  `CardDefinition::turned_up_modifications(cause)` collects those (gated on
  the ability's cause) plus a printed unconditional "As [this permanent] is
  turned face up, put counters on it" replacement
  (`statics::as_turned_face_up`, a `Modify` on `TurnFaceUp`).
  `events::TurnFaceUp` gains `counters` (like `MoveToZone::counters`).
- Engine: `r708_8_turn_face_up` reads the printed definition's turned-up
  modifications while still face down, puts the counters on before removing
  `FaceDown` and before writing `Did<TurnFaceUp>`; `r116_2b` writes the empty
  counters list and megamorph's cause. Fixtures `AINOK_SURVIVALIST`
  (Scryfall: {1}{G}, 2/1 Dog Shaman, megamorph {1}{G}, destroy target artifact
  or enchantment an opponent controls when turned face up) and
  `BUBBLE_SMUGGLER` (Scryfall: {1}{U}, 2/1, disguise {5}{U}, "As this creature
  is turned face up, put four +1/+1 counters on it") in both registries.
- Tests: Ainok full story with the counter present before its trigger
  resolves and the trigger destroying Rule of Law; Bubble Smuggler four
  counters; no-mana megamorph turn-up not listed and refused
  (`r708_8_turn_face_up.rs`, `r116_2b_turn_face_up.rs`).

### Touched outside the home area

- `crates/vocabulary/src/terms/face_down_ability.rs` (new `turned_up` field;
  every constructor sets it), `events/turn_face_up.rs` (`counters`, no longer
  `Copy`), keyword/card-text registries and samples for `megamorph`, both
  test-card registries for `AINOK_SURVIVALIST` and `BUBBLE_SMUGGLER`.
  Parallel branches: sorted-list lines were only added; union on merge.
  `TurnFaceUp` losing `Copy` touches every construction site (only
  `r116_2b` and the event's own test construct it today).

### Heads-up for other branches

- J08.9 (X in the cost, 702.37f/702.168e): a megamorph/disguise/morph turn-up
  with a variable cost is still refused by `turn_face_up_legality`; the
  counter amount here is fixed-only too (a non-fixed turn-up amount resolves
  to 0, `r708_8` # Notes). The chosen X will need to ride on the turn-up like
  the cause does.
- 708.11 `r708_8` # Notes: the pipeline cannot read a face-down permanent's
  own "As turned face up" replacement (face-down characteristics carry no
  text, 708.2), so `r708_8` reads the printed definition; a conditional
  printed replacement (its `when` is not `Condition::True`) is not collected,
  and turn-up counters write no `PutCounters` event (122.6 readers unmodelled).
- Megamorph keeps its own keyword id: `has(morph())` is false for a megamorph
  permanent today, recorded in `r702_37b_megamorph.rs` # Notes.
