# verdigris-rule-engine

## 2026-12-02

### Agreed with the user

The user asked for the post-merge vocabulary follow-up: add `docs` on `src/events`, `no_tests` on
`src/events` and `src/keywords`, and drop the temporary `no_comments` exemption for events; move or
delete every test module in those folders without losing behavioural coverage. The exact
`lele.toml` change was requested in this conversation and carries the `Lele-Config-Request` trailer.

### Changed

- `chore(vocabulary): docs and no_tests for events and keywords` — adds `///` docs to all public
  event types and restriction/choice consts, removes all `#[cfg(test)]` modules from
  `crates/vocabulary/src/events/` and `src/keywords/`, and moves the behaviour tests into three
  test-only files under `crates/rule-engine/__legality_rules__/`.

### Touched outside the home area

- `crates/vocabulary/lele.toml`, `crates/vocabulary/src/events/*.rs`,
  `crates/vocabulary/src/keywords/*.rs` — shared crate, as requested by the user.
- `crates/rule-engine/__legality_rules__/event_args_tests.rs`, `event_restriction_ids_tests.rs`,
  `keyword_abilities_tests.rs` and `mod.rs` — that folder is owned by `verdigris-datalog`; the
  user explicitly directed these test moves here.

### Heads-up for other branches

- Event arg assertions and restriction-id checks now live in the three new `__legality_rules__/`
  test files; future changes to `EventArgs` derives or restriction ids should update them there.
- Keyword ability-shape tests for haste, hexproof, indestructible, reach, shroud, shadow, defender,
  flash, flying, enchant and vigilance live in `keyword_abilities_tests.rs`; the tautological tests
  for lifelink, trample, deathtouch, double strike, first strike, wither and infect were deleted.
- `crates/vocabulary/lele.toml`: `docs` now includes `src/events`, `no_tests` includes `src/events`
  and `src/keywords`, and the temporary `no_comments` exemption for `src/events` is gone.

## 2026-12-02

### Agreed with the user

Job J1 of the keyword-syntax Option A plan: add rules-wording builders for the six "can't"
restriction keywords, producing exactly the same `terms::Modification` values, so generated Datalog
is unchanged. Approved syntax: `THIS.cant(verb)` / `THIS.cant_be(verb)` with `.per`, `.by`,
`.except_by`, `.creatures().with/.or_with/.without`, and
`spells_or_abilities().your_opponents_control()`. Lint forced three naming/placement details, all
reported in `.local-run/orchestrator/2026-12-02-keyword-option-a/report-j1.md`.

### Changed

- `feat(vocabulary): rules-wording builders for can't restrictions` (this entry's commit; short
  hash recorded in the report) — six keyword files now use the new wording; new builders live in
  `crates/vocabulary/src/logic/cant_restriction.rs`, `logic/restriction_filter.rs` and
  `src/card_text/restrictions.rs`; the old hand-built expressions remain as equality asserts in
  `logic/event_rule.rs`.

### Touched outside the home area

- `crates/vocabulary/src/**` and `crates/vocabulary/__methods__/**` only — the shared crate, as
  directed by the job leash. No `lele.toml`, config, hook or justfile change.

### Heads-up for other branches

- Additive API only: `card_text::{attack, block, blocked, destroyed, targeted, creatures,
  spells_or_abilities}`, `This::{cant, cant_be}`, and `logic::{CantRestriction,
  CantCreatureRestriction, RestrictionFilter}`. Existing `as_`, `forbid`, `citing` and every
  `RestrictionId` constant are unchanged, so J2/J3 can build on them.
- `cant` and `cant_be` are grammatical aliases; both pick the event role from the verb. `by(F)`
  forbids F, `except_by(F)` forbids `!F`; `your_opponents_control()` is the already-negated
  "you control it" condition, matching hexproof's old `forbid(!(…))`.
- Lint moved `CantCreatureRestriction` into `cant_restriction.rs` (LELE048) and put two method
  bodies in `__methods__/cant_restriction/` (LELECORE009); keyword files must import the `card_text`
  domain and qualify `card_text::attack()` etc. (LELE016).

## 2026-12-02

### Agreed with the user

Job J2 of the keyword-syntax Option A plan: add rules-wording builders for `ignores` / `may` /
`counts_as` / `joins` so the seven permission keywords read like the CR and produce byte-for-byte
the same `terms::Modification` values (Datalog unchanged). Full details in
`.local-run/orchestrator/2026-12-02-keyword-option-a/report-j2.md`.

### Changed

- `feat(vocabulary): rules-wording builders for permission keywords` — haste, reach, flash,
  trample, deathtouch, first strike and double strike now use the new wording; the old hand-built
  `Modification` literals remain as equality asserts in `logic/permission.rs::test_usage`.
- New API: `This::{ignores, counts_as, may, joins}`; `card_text::{casting, assign_combat_damage,
  assigning_combat_damage}`; `logic::{IgnoresRestriction, CountsAsDefinition, MayPermission,
  MayPastRestriction, AssignedDamageAmount}`. J1's `card_text::attack()` / `block()` are reused as
  the haste / reach verbs; `casting()` replaces `cast()` to avoid `logic::Filter::cast` and
  `card_text::cast_by`.

### Touched outside the home area

- `crates/vocabulary/src/**` and `crates/vocabulary/__methods__/**` only — the shared crate, as
  directed by the job leash. No `lele.toml`, config, hook or justfile change.

### Heads-up for other branches

- Additive API only; all restriction/definition constants and the Datalog translation are unchanged.
- `ignores(...).when(&verb)` and `may(&verb)` borrow J1's `CantRestriction` verb: clippy's
  `needless_pass_by_value` forbids taking it by value, so call sites carry an `&`.
- clippy's `too_many_lines` moved the eight equality asserts out of J1's `event_rule.rs` test into
  `logic/permission.rs::test_usage`; J3 should put its own oracle asserts in the builder file, not
  in the already-long J1 test.
- `This::joins` / `This::may` are `#[atomic_delegates]` shells with bodies in
  `__methods__/this/{joins,may}.rs`; `just sync-methods` regenerated the index.

## 2026-12-02

### Agreed with the user

Job J3 of the keyword-syntax Option A plan: add rules-wording builders for `whenever` /
`instead_of` / `doesnt` so lifelink, wither, infect and vigilance read like the Comprehensive Rules
and produce byte-for-byte the same `terms::Modification` values (Datalog unchanged). Full details
in `.local-run/orchestrator/2026-12-02-keyword-option-a/report-j3.md`.

### Changed

- `feat(vocabulary): rules-wording builders for replacement keywords` — the four keyword files now
  use the new wording; the old hand-built `Modification` literals remain as equality asserts in
  `logic/replacement.rs::test_usage` (five lines: one lifelink, one wither, two infect, one
  vigilance).
- New API: `This::{whenever, instead_of, doesnt}`; `card_text::{deals_damage, damage_amount,
  recipient, its_controller, tap}`; `logic::{DamageHook, InsteadOf, SkipEvent, EventVerb}`;
  `terms::{ArgRef::gains_life, CounterId::counters, CounterTemplate::on}`. J1's `card_text::attack()`
  is reused as the vigilance cause verb via `From<CantRestriction> for EventVerb`; no duplicate
  attack verb was added.
- Existing constants (`DAMAGE_MARKED`, `LOSES_LIFE`, `MINUS_ONE_MINUS_ONE`, `POISON`, every `ID`)
  are unchanged and still referenced.

### Touched outside the home area

- `crates/vocabulary/src/**` and `crates/vocabulary/__methods__/**` only — the shared crate, as
  directed by the job leash. No `lele.toml`, config, hook or justfile change. This branch note is
  the only file outside that leash.

### Heads-up for other branches

- Additive API only; no Datalog, generator, rule-engine, config or test-fixture change.
- Keyword files must import `crate::card_text` and qualify each verb (`card_text::tap()`, etc.)
  for LELE016, as in J1/J2.
- `EventVerb` holds only an `EventId`, so `when_caused_by` accepts either J1's `CantRestriction`
  verb or a `tap()`-style verb; it discards the verb's roles. `its_controller()` is specific to
  the deal-damage source's controller; `damage_amount()` and `recipient()` likewise name the
  `DealDamage` event's arguments.
- LELECORE009 moved `ArgRef::gains_life` and `CounterId::counters` into
  `__methods__/{arg_ref,counter_id}/`; `just sync-methods` regenerated the index.
