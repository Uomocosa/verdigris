## 2026-12-30 (plainrefs: component and token references are plain data)

### Agreed with the user

Card data must hold no function pointer, no `Arc<dyn Fn>` and no `TypeId`, so it can later be
written as bytes. `ComponentRef` holds only a fixed `ComponentId("tapped")` (a `&'static str`
newtype in `terms/`, like `EventId`); cards and rules keep their spelling
(`has::<Tapped>()`, `points_to::<Controller>(YOU)`, `create(2, servo_token)`).
`TokenDefinition` holds the built `CardDefinition`, boxed; the function given to `create(..)`
runs once, there. The game behaves exactly as before. `Keyword` is a later job and is untouched.

### Changed

- `logic::ComponentRef` is `{ id: terms::ComponentId }` (was `{ type_id, name, target }`).
  Each component states its id next to its definition: `logic::ComponentIdentity` (like
  `Event::ID`) for plain components, `EntityComponent::ID` for relations (the trait has a
  blanket `ComponentIdentity` impl). `has::<C>()` / `ArgId::is::<C>()` now require
  `ComponentIdentity`; `points_to::<C>()` still requires `EntityComponent`.
- One table in rule-engine (`rules::ComponentTable`, `src/rules/component_table.rs` with
  bodies in `mtds/component_table/`) turns an id back into `contains::<C>()` / `targets()`.
  An id with no entry logs `error!` and answers false/None, never silently. Its test proves
  every named component is in the table once and no two entries share an id.
- `datalog_symbol` matches on the id (inlined in `component_ref.rs`; the mtds file is gone).
- `logic::TokenDefinition` is `{ definition: Box<CardDefinition> }` with derived `Clone`,
  `Debug`, `PartialEq`, `Eq`; `Hash` stays manual by name (`CardDefinition` has no `Hash`).
  `definition()` returns `&CardDefinition`. The recursive-token case is removed from its
  test (a self-copying token is `create(1, copy_of(THIS))`); the counting test now asserts
  the function runs once, at `From`. No other card or token creates itself (searched
  `crates/vocabulary/src/tokens/`, `testing/tokens/` and testing cards for a token fn naming
  itself in `create(..)`, 2026-12-30: only the removed test did).
- `const` cascades from `has` becoming `const fn`: `Filter::permanent/player/token/attacking`
  and the matching `card_text` filters are now `const fn`.

### Touched outside the home area

- `crates/vocabulary` (terms/logic/card_text, prelude, mtds), `crates/rule-engine`
  (mtds rules/solver/effect_output, `rules/__basic__`, effects).
- `effects::RegenerationShield` graduated from `effects/__basic__/components.rs` to
  `effects/regeneration_shield.rs` (it now has an impl, which `__basic__` may not hold);
  `effects::RegenerationShield` still resolves to the same type.
- Public API other crates read: `ComponentRef { type_id, name, target }` no longer exists
  (use `.id`); `TokenDefinition::definition()` returns `&CardDefinition` (clone at spawn).

### Heads-up for other branches

- Adding a component to `has::<C>()`/`points_to::<C>()` now needs its `ID` next to the
  component plus one `ComponentTable` entry (and a line in that test's named list), or the
  engine logs an error and the condition is false.
- Two condition pairs say nearly the same thing in two ways (report only, unchanged):
  `Has(Creature)` reads the layer-written marker (battlefield only; look-back uses LKI types
  plus on-battlefield), while `CardType(Creature)` reads characteristics on the battlefield
  and stack and printed types elsewhere, so they differ for creature cards off the
  battlefield and creature spells on the stack. `PointsTo(Controller, role)` is the general
  relation read resolved against the viewpoint; `ControllerIs(role)` is activation-only
  (subject falls back to the `Activate::PERMANENT` argument, and it is unsupported in
  datalog translation).
