# verdigris-datalog

## 2026-12-04

### Agreed with the user

- Bushido 1 uses one shared `terms::KeywordAmount(i32)` parameter type, never a bushido-specific type
  (vocabulary §0b); the user decided the keyword/`pt!` shape in job 1a and the retry scenario in the
  orchestrator answer.
- 702.45a owns the trigger; 702.45b ("each triggers separately") is quoted under `# Restates`.

### Changed

- `feat: add bushido keyword with shared KeywordAmount` (this commit): `terms::KeywordAmount`, four
  signed-expression arms on `pt!`, `bushido(n)` with `BLOCKS | BECOMES_BLOCKED`, wiring through
  vocabulary, a real Devoted Retainer fixture, `SAMURAI` subtype constant, and a red-first extension
  to the existing become-blocked test. Gate: `just fmt`, `just clippy`, `just lint`, `just test`
  (1577 passed, 23 skipped).

### Touched outside the home area

- `crates/vocabulary/src/**` and `crates/rule-engine/__rules__/r509_1i_...rs` (test only):
  shared vocabulary additions and one test, per the job leash.
- `crates/vocabulary/src/constants.rs` / `lib.rs`: new `SAMURAI` subtype constant for the fixture's
  printed type line; every branch reads these types.
- The rule-engine test builds its `testing::Card` with a local `Card::from_reference` const instead of
  adding a wrapper under `crates/rule-engine/src/testing/__fixtures__/cards/` (outside the leash).

### Heads-up for other branches

- `pt!` now accepts signed expressions (`pt!(+n, +n)`, `pt!(-n, -n)`); existing literal forms are
  unchanged and still compile.
- `terms::ALL` is unchanged: parameterized keywords such as `bushido(n)` and `landwalk(filter)` are
  not listed there; no new keyword registry entry is needed.
- Bushido triggers use the existing `BLOCKS | BECOMES_BLOCKED` definition; no engine change.

## 2026-12-04

### Agreed with the user

- Afflict N (702.130a) reuses `terms::KeywordAmount`; verbs stay first person (`lose_life`).
- The orchestrator chose option (a) for `DEFENDING_PLAYER`: `Attack::PLAYER` keeps meaning
  “the attacker's controller” (`__legality_rules__/r508_1a_declare_attackers.rs:27`), and
  `ArgRef::DefendingPlayerOf` resolves through the `players::DefendingPlayer` marker instead of
  `cards::Attacking`.
- The temporary `resolve_subject.rs` fallback was reverted; the minimal diff is `resolve.rs` only.

### Changed

- `feat: add afflict keyword and resolve DEFENDING_PLAYER from its marker` (this commit):
  `afflict(n)` (702.130a, 702.130b under `# Restates`), `ArgRef::lose_life`, a real Khenra Eternal
  fixture, `JACKAL`/`WARRIOR`/`ZOMBIE` subtype constants, all vocabulary wiring, an extended
  become-blocked test, and the `resolve.rs` fix with a `DefendingPlayerOf` test case. Red first
  (trigger count 1 vs 2, then life 20 vs 19 from the attacker being charged); GREEN after the
  marker fix. Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1577 passed, 23 skipped).

### Touched outside the home area

- `crates/vocabulary/src/**`: shared keyword, verb, constants and test-fixture additions; every
  branch reads these types.
- `crates/rule-engine/__rules__/r509_1i_r509_2a_r509_3a_r509_3c_blocker_triggers.rs`: test only.
- `crates/rule-engine/mtds/rules/resolve.rs`: `ArgRef::DefendingPlayerOf` now reads the
  `players::DefendingPlayer` marker in both the list-argument and single-entity branches; this is
  a behaviour change for every card using `DEFENDING_PLAYER`, not just afflict.
- The rule-engine test uses a local `Card::from_reference(vocabulary::testing::KHENRA_ETERNAL)`
  const instead of a wrapper fixture outside the leash.

### Heads-up for other branches

- `ArgRef::DefendingPlayerOf` no longer reads `cards::Attacking`. It resolves to the unique player
  entity marked `players::DefendingPlayer` (set by `r506_2` / `r507_1`); outside combat it resolves
  to none. `Attack::PLAYER` and `cards::Attacking` semantics are unchanged.
- Afflict life loss bridges `KeywordAmount`'s `i32` to `terms::Amount::Fixed(u32)` with
  `u32::try_from(..).unwrap_or_default()` — no new amount type.
- Landwalk (702.14c) is another `DEFENDING_PLAYER` user: its Bevy-side condition evaluation goes
  through `answers.eval` → `answers.resolve` → the fixed `resolve.rs`; its Datalog legality
  translation is a separate join (`vocabulary/mtds/condition/to_datalog_as.rs:153-165`) and was
  not changed. The swampwalk test compares both paths (`r509_1a_declare_blockers.rs:931`).
