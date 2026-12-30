## 2026-12-30 (filterconst: filters take type constants)

### Agreed with the user

A word gets its own function when it is one idea; two ideas are joined with `&`. A filter
takes the type constants directly (`spell() & CREATURE`, `spell() & !CREATURE`,
`permanent() & LEGENDARY`, `creature() & !black()`); the constant adds only the type, never
a zone. `another(creature())` stays.

### Changed

- `logic::Filter & X` and `Filter & !X` for `terms::CardType`, `terms::Supertype` and
  `terms::SubtypeId` (`crates/vocabulary/src/logic/filter.rs`); `!X` is a `Filter` negation.
  Bare `CREATURE & ELEMENTAL` stays a `TypeLine` for `becomes(..)`, unchanged.
- Removed `creature_spell()`, `noncreature_spell()`, `instant_spell()`, `enchantment_spell()`,
  `nonblack_creature()`, `another_creature()` and `another_permanent()` with every user in
  vocabulary, rule-engine, parser, tests and the skills.
- In card definitions and keyword files only, `& card_type(X)` / `& subtype(X)` /
  `& supertype(X)` now write the constant; the three functions stay where they stand alone
  or come first.
- `verdigris-vocabulary` skill says the rule in one sentence (109.2a for `.in_zone(..)`).

### Touched outside the home area

- `crates/parser` (grammar answers now build `spell() & CREATURE` etc.),
  `crates/rule-engine` re-exports (`another` replaces the removed words in the prelude,
  effects and crate root), `.opencode/skills/verdigris-vocabulary` and
  `verdigris-style` references.
- Public API other crates read: the seven glued words no longer exist.

### Heads-up for other branches

- `!CREATURE`, `!LEGENDARY` and `!ELEMENTAL`-style negations now produce a `logic::Filter`;
  a bare type constant joined to a filter with `&` or `& !` is that filter's type condition.
