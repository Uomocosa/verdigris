# CardDefinition readers walk faces and keywords by hand

Seen: 2026-12-28, kw8 advisor review 2 (`report-advisor2.md`, Refactor)
Where: `crates/vocabulary/src/logic/card_definition.rs:455` (`has_fuse`), `:481` (`companion_condition`) and `:506` (`secretly_chosen_names`), each matching over `Single`/`Split`/`DoubleFaced` and scanning each face's `text` abilities by hand; `crates/vocabulary/mtds/card_definition/may_be_commander_with.rs:4` does the same job through `definition.keywords()`
Why: adding a face shape or a new written carrier means hand-editing every reader's match, and the four readers disagree in shape, so a reader fixes a missed face (e.g. fuse on the other half) only where someone remembers to look.

Before: `has_fuse`, `companion_condition` and `secretly_chosen_names` each spell out the face match and scan `face.text` for `Ability::Static(Keyword(..))` modifications.
After: one "what did the keywords write" lookup on `CardDefinition` (over `keywords()`), with each reader a one-line scan for its own `Modification` variant.
