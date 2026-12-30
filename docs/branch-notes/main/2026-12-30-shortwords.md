## 2026-12-30 (shortwords: a card word exists once, the short one)

### Agreed with the user

A card word exists once, as the short free function (`permanent()`, `controlled_by(YOU)`, …);
the `Filter` method and (where the filter word serves) the `Condition` copy behind it go away.
`enchanted()` / `equipped()` stay as they are: the short words are the card phrases "enchanted
creature" / "equipped creature", while the removed copies were the bare `Condition::Enchanted`.

### Changed

- Removed `Filter::permanent`, `Filter::spell`, `Filter::controlled_by`, `Filter::owned_by`,
  `Filter::card_type`, `Filter::color`, `Filter::subtype`, `Filter::supertype` and
  `Filter::blocking_or_blocked_by`; the bodies now live in the free words in
  `card_text/filters.rs`, and every caller (vocabulary, rule-engine, tests) uses the free word
  (`effects::permanent()` where a file already used module paths).
- Removed the `Condition` copies `conditions::spell`, `conditions::controlled_by`,
  `conditions::owned_by`, `conditions::card_type`, `conditions::color`, `conditions::subtype`,
  `conditions::supertype` (and their `rules::` re-exports in rule-engine). Callers that need a
  `Condition` say `Condition::from(<filter word>)`; an event argument says
  `CARD.is_a(<filter word>)`. Both build the same stored condition as before.
- Removed `Filter::enchanted`, `Filter::equipped`, `conditions::enchanted` and
  `conditions::equipped`. The statics ("enchanted creature" / "equipped creature") and the
  inner uses now write `creature() & logic::Condition::Enchanted` (and, in
  `enchanted_permanent()`, `permanent() & logic::Condition::Enchanted`).
- Removed `Filter::player`: no caller used it (`PLAYER` is the word).
- `verdigris-vocabulary` skill: "a state of an object has one word" widened to every card word,
  no longer.

### Touched outside the home area

- `.opencode/skills/verdigris-vocabulary/SKILL.md` (the one-word rule, same length).
- Public API other crates read: the removed `Filter` methods, the removed `conditions::`
  copies and their `rules::` re-exports in rule-engine. Use the free `card_text` words
  (`Condition::from(...)` where a condition is wanted).

### Heads-up for other branches

- The remaining `Filter` constructors were left alone, with their use counts
  (`Filter::<name>` across `crates/`): `source` (38), `from_in_zone` (17), `has_keyword` (5),
  `sharing_a_creature_type_with` (2, inside `sharing_a`), `sharing_a_color_with` (2, inside
  `sharing_a`). Their card words would be `THIS` / source, `in_zone(..)`, `with(..)`,
  `sharing_a(CREATURE_TYPE).with(..)` and `sharing_a(COLOR).with(..)` — a follow-up job.
- A branch adding serde derives to the same files: this job kept its diff to the word swaps,
  no reordering.
