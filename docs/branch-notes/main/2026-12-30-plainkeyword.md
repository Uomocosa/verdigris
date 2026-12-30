## 2026-12-30 (plainkeyword: a keyword is plain data, named by a constant)

### Agreed with the user

Card data must hold no function pointer and no `Arc<dyn ..>`, so that later it can be written
as bytes. `Keyword` was the last type to change (`ComponentRef`, `TokenDefinition` and
`DefinitionRef` landed before). A keyword that is only named is its `KeywordId` constant
(`with(FLYING)`); a keyword that is given stays a call (`.keyword(flying())`). The game
behaves exactly as before.

### Changed

- `logic::Keyword` is plain data: `id`, `abilities` (built when the keyword is written),
  `redundant`, plus `card_text` (the object's current text, attached by
  `CardDefinition::keywords`; only backup reads it, and it is not part of equality or
  hashing). `KeywordParams`/`KeywordConstructor` and `From<Keyword> for KeywordId` are gone;
  equality and hashing are by id and abilities (702.9c redundancy still works: a second
  equal instance of a redundant keyword is not kept).
- The `#[keyword("CR id")]` macro builds the abilities immediately, stores the parameters in
  the body, and writes the named constant beside the fn (`pub const FLYING:
  terms::KeywordId`). No keyword calls itself while built (flying, shadow, flanking and
  horsemanship used to). `keyword_samples::test_usage` builds every sample, so a circle
  would hang that test. The five taken names (`EXPLOIT`, `MUTATE`, `VISIT`, `SOLVED`,
  `INFINITY`) are named with their module (`keywords::MUTATE`, `definitions::VISIT`,
  `constants::SOLVED`).
- `params` is gone. Prototype's power/toughness now rides its alternative cost
  (`ActionCost::prototype_power_toughness`); `prototype_abilities` reads it from the
  keyword's abilities. The `params::<ActionCost>()` branches in `alternative_cost` and
  `additional_cost_with_instance` were dead and went with it.
- Backup (702.165a) no longer reads card text in its body: its effect gains the data word
  `terms::PRINTED_BELOW_THIS_ONE` ("the non-backup abilities of this creature printed below
  this one"), filled with that list where the keyword is expanded from the object's current
  text (`abilities_with_instance`, after `with_present_text` trimmed lost keywords). A
  granted backup carries no text and gives only counters (702.165c); the list is fixed as
  the ability is put on the stack (702.165d).
- `TriggerEvent::Provided` and `CountsAsDefinition` store a `logic::Condition`, never a
  `logic::Definition`; `CardDefinition`, `CardFace` and `TokenDefinition` derive `Hash`.
  `terms::HasherProxy` is gone. In `crates/vocabulary/src` there is no `Arc<dyn`, `Box<dyn`
  or `TypeId` left; stored `fn(` remains only in the erased-by-construction `Definition`
  constants (never stored in card data), the `terms::ALL` engine registry of keyword
  constructors, test fixtures, and `PhantomData<fn() -> E>` role markers.

### Touched outside the home area

- `crates/vocabulary`, `crates/vocabulary-macros` and `crates/rule-engine` everywhere they
  name a keyword or store a definition; `.opencode/skills/verdigris-vocabulary/SKILL.md`
  (one paragraph: a named keyword is a constant, a given keyword is a call).
- Two clippy fixes in files this job otherwise does not touch, surfaced once the crate
  compiled again: `bool::then` → `then_some` in `write_triggered_markers.rs` and
  `map_or` → `map_or_else` in `characteristics_in_form.rs` (behaviour-preserving).
- Public API other crates read: `with(..)`/`has(..)`/`except(..)`/`lose(..)` for keywords
  now take a `KeywordId` constant; `Keyword::from_data`/`from_params` are gone (use the
  keyword call, which builds its abilities).
- Hand-written `KeywordId("702.34a/flashback")` remains in 36 places outside the lines this
  job touched (counted for the report); only lines touched anyway became `FLASHBACK`.

### Heads-up for other branches

- Naming a keyword in a filter or condition: use its constant (`with(FLYING)`,
  `.except(BACKUP)`, `X.has(FLYING)`), not a call and not a hand-written id string. Giving
  a keyword stays a call (`gain(haste())`, `.keyword(flying())`).
- A keyword file must not call itself while its abilities are built: the macro builds them
  at the call site, so a self-call is now an endless loop, caught by the
  `keyword_samples` test building every sample.
- `statewords` runs beside this job: expect small conflicts in `r601_2e_legality.rs` and
  shared vocabulary mtds files; both sides' changes keep.
