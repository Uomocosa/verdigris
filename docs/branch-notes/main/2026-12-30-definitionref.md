## 2026-12-30 (definitionref: a stored definition carries its meaning)

### Agreed with the user

Card data must hold no function pointer, so that later it can be written as bytes. The game
behaves exactly as before, and cards and rules keep their spelling (`ATTACK`,
`ATTACK & count(..)`, `counts_as(LETHAL_DAMAGE)`). The definition constants stay constants
written `Definition::new(ID, default)`; a constant cannot build a boxed condition, so
`Definition` itself keeps the `fn` until it is turned into a `Condition`, and that conversion
builds the meaning.

### Changed

- `logic::DefinitionRef` is now `{ id, meaning: Box<logic::Condition> }` (was
  `{ id, default: fn() -> logic::Definition }`); equality and hashing still compare the id
  only, and the doc comment says two references are the same definition when their ids are
  equal. `DefinitionRef::NEVER` is gone (a boxed meaning cannot be a const); the
  `From<Definition> for DefinitionRef` fallback builds the same never-meaning inline.
- `logic::Definition` no longer derefs to a `Condition`: it holds a private `Data`
  (`Named { id, default }` for a bare named constant, else a built `Condition`) and gains
  `condition()` (builds the boxed meaning), `id()` (const, no allocation) and a non-const
  `named()`. `erase()` and the typed-to-untyped `From` now materialize, so every
  `Definition` that reaches stored card data (`TriggerEvent::Provided` via
  `Filter::provided`'s `erase()`, the `DEFINITIONS` registry) holds built conditions whose
  `DefinitionRef`s carry meanings as data. Operators (`&`, `|`, `!`) materialize through
  `condition()`; card spelling is unchanged.
- Readers of `(named.default)()` now read `named.meaning`: `eval_defines`,
  `expand_defines_and_cause`, `zone_check_literals`, `Definition::events` and
  `Condition::has_this_way` (these entered the meaning before and still do).
  `eval_defines`/`eval_each_assigned` take `&DefinitionRef`. Id-only `.named()` users
  (`widened`, `delegated_pattern`, `push_provided_with_controller`, the rule registry)
  now read `Definition::id()`. Walkers that stopped at the name before still stop
  (`bind`, `substitute_this`, `stamp_paid_instance`, `distribute_of`, `mentions_linked`,
  `names_zone`/`without_battlefield`, `supported`/`unsupported`, `rewrite_snapshot`,
  `chapter_number`).

### Touched outside the home area

- `crates/vocabulary` (`logic/definition.rs`, `logic/definition_ref.rs`, `logic/condition.rs`,
  `logic/role_set.rs`, `logic/objects_group.rs`, `terms/trigger_event.rs`, `constants.rs`,
  two definition test files, and the `mtds/definition`, `mtds/condition`, `mtds/filter`,
  `mtds/triggered_ability` walkers) and `crates/rule-engine` (the `Defines`/`EachAssigned`
  readers, `delegated_pattern`, `push_provided_with_controller`, the rule registry, and the
  `Rules` shells for `eval_defines`/`eval_each_assigned`).
- Public API other crates read: `Definition` no longer derefs to `Condition` (use
  `.condition()` or `Condition::from(..)`); `Definition::id()` is new; `DefinitionRef`
  loses `Copy` and its `default` field and `NEVER`; `Rules::eval_defines` and
  `eval_each_assigned` take `&DefinitionRef`. `crates/vocabulary/src/logic/component_ref.rs`,
  `token_definition.rs`, `Condition::Has` and `Condition::PointsTo` were not touched
  (the parallel `plainrefs` job owns them).

### Heads-up for other branches

- No definition names itself (checked every file in `src/definitions/`; `ATTACK_ALONE`
  names `ATTACK`, `COME_UNDER_CONTROL` names `ENTER`), so materializing a meaning always
  terminates. A new definition whose `default()` mentions its own constant would loop
  forever when turned into a condition.
- `.named()` still exists for callers that need the reference; prefer `.id()` when only
  the id is read — it is const and builds nothing.
- `condition()`, and `Definition`'s equality/hash through it, build the boxed meaning of
  a bare named constant each time. Stored definitions are already built, so this only
  costs on constants and freshly combined definitions.
- `Keyword` still holds a function pointer; that is the later job, by design.
