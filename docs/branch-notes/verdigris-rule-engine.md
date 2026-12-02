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
