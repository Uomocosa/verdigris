## 2026-12-28 (kw8-m8companion: companion reveal written in the keyword)

### Agreed with the user

Batch 11 row "companion's reveal" (plan Decisions K13/K14): the keyword file
says what its rules text says, the engine reads what is written and not the
keyword's ID, the old ID-spelled reader goes. Batch 10 already wrote the
companion's special action; this job is the reveal before the game.

### Changed

- `companion(condition)` now also writes `YOU.may(reveal_companion(condition))`
  (103.2b/702.139a), carried as `Modification::RevealCompanion` with a reader
  `CardDefinition::companion_condition`. The before-game placement
  (`spawn_companion`) marks `REVEALED_COMPANION` only when that carrier is
  written; `push_companion_actions` reads it too. `companion_abilities`
  (which spelled the keyword id) is deleted, and its entry in
  `docs/refactors/keyword-ids-spelled-in-readers.md` is removed.
- Behaviour change, red first: a card with no companion ability placed via
  `.companion(..)` is no longer revealed. Kaheera and the special action are
  unchanged and keep working.

### Touched outside the home area

- New vocabulary blocks `logic::RevealCompanion`, `card_text::reveal_companion`,
  `terms::Modification::RevealCompanion` (crates/vocabulary), with exhaustive-match
  arms in the rule engine and one carrier sentence in
  `.opencode/skills/verdigris-vocabulary/SKILL.md`.

### Refresh (parent merged in: fix1, agendas, space sculptor)

Eight conflicts with the incoming agenda/space-sculptor work, all both-sides
list additions, resolved keeping both: `Modification::RevealCompanion` and
`Modification::SecretlyChosenNames` side by side in the vocabulary enum and
every exhaustive match, `reveal_companion`/`secretly_choose_names` in the
`card_text` exports, both `CardDefinition` readers (`companion_condition`,
`secretly_chosen_names`) and their tests, and both carrier sentences in the
verdigris-vocabulary skill. fmt/lint/clippy/quotes clean; companion +
hidden/double-agenda + space-sculptor filtered tests green (20 rule-engine,
369 vocabulary). Full suite with the milestone.

### Heads-up for other branches

- The printed companion condition is carried but not evaluated against a
  starting deck (this engine has no deck-construction phase; a `MockGame`
  setup's `.companion(..)` placement is the player's answer). Recorded in the
  keyword file's `# Notes`.
