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
