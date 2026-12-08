# verdigris-datalog

## 2026-12-08

### Agreed with the user
- Every definition is a named `pub const` in `definitions/` with a `DefinitionId` citing the rule that first defines it; a definition used by one ability still gets a name (RATIONALE #15, decided 2026-12-08).

### Changed
- `refactor(vocabulary): name the last-time-counter-removed definition` (this commit; hash in the J1 report): moved the inline `RemoveCounters` condition out of `keywords/r702_63a_vanishing.rs` into `definitions/last_time_counter_removed.rs` as `LAST_TIME_COUNTER_REMOVED`, registered/re-exported it, and recorded RATIONALE #15 plus the SMELLS entry. No test added (refactor); gate green.

### Touched outside the home area
- `crates/vocabulary/src/definitions/`, `crates/vocabulary/src/lib.rs`, `crates/vocabulary/src/keywords/r702_63a_vanishing.rs`, `.opencode/skills/verdigris-style/references/{RATIONALE,SMELLS}.md` — shared vocabulary/style, outside the datalog home area.
- Public API: new `vocabulary::LAST_TIME_COUNTER_REMOVED` and `DefinitionId("702.63a/last-time-counter-removed")`.
- Proposal outside scope (not edited): list the const in `DEFINITIONS` (`crates/vocabulary/src/constants.rs:145-168`); `mtds/rule_registry/engine.rs:19-20` builds the registry ids from that list, while `mtds/rules/eval_defines.rs:12-19` resolves the default straight from the `DefinitionRef`, so today's behaviour is unchanged without it.

### Heads-up for other branches
- Suspend (702.62a) can reuse this definition when implemented; the default currently matches vanishing's permanent case.
- A future `counts_as`/rule change targeting this definition needs it added to `DEFINITIONS` first.

## 2026-12-08

### Agreed with the user
- The arithmetic model is the user-decided one (702.23a: `n * (count(creature_blocking(THIS)) - 1)`): the three `std::ops` impls added are only the ones rampage needs. `Amount::Minus` keeps saturating at zero (107.1b; `mtds/effect_performer/resolve_amount.rs:73-75`).
- Forced adjustment: clippy `-D clippy::arithmetic_side_effects` rejects the operator spellings at those two sites (`clippy.toml:8` allows arithmetic only on `terms::counter_id::CounterId`; see `docs/branch-notes/archive/2026-12-07.md:2169-2173`). With no lint-config change authorised, the sites use fully-qualified `Mul::mul`/`Sub::sub` calls; they build the same `Amount` tree. If the user approves extending `arithmetic-side-effects-allowed` with `terms::amount::Amount`, `terms::count::Count` and `terms::keyword_amount::KeywordAmount`, the exact `n * (count(...) - 1)` spelling can be restored.

### Changed
- `refactor(vocabulary): amount operators for rampage` (this commit; hash in the J2a report): added `Sub<u32>` for `Amount` and `Count`, and `Mul<Amount>` for `KeywordAmount`, in `terms/amount.rs`; rewrote `keywords/r702_23a_r702_23b_rampage.rs` to call those impls instead of constructing `Amount::Times`/`Minus` by hand. Behaviour-preserving: the same `Amount` tree is built, no new test (refactor; `src/terms` and `src/keywords` are `no_tests` in `crates/vocabulary/lele.toml:145-148`). Gate green.

### Touched outside the home area
- `crates/vocabulary/src/terms/amount.rs`, `crates/vocabulary/src/keywords/r702_23a_r702_23b_rampage.rs` — shared vocabulary, outside the datalog home area.
- Public API: new trait impls `Amount - u32 -> Amount`, `Count - u32 -> Amount`, `KeywordAmount * Amount -> Amount`; no type or fn signatures changed.

### Heads-up for other branches
- No existing rampage-named tests exist in any crate (`grep -rni 'rampage' crates --include='*.rs'`): `just tp vocabulary rampage` matched 0 tests, compiled green; the rule-engine BECOME_BLOCKED and `resolve_amount` tests cover the path.
- Other keyword/card text can now use the same `std::ops` impls instead of hand-built `Amount` variants; outside `crates/vocabulary`, clippy still rejects the `*` / `-` operator spelling for these types until the allow-list is extended (see `docs/branch-notes/archive/2026-12-07.md:1430-1433` for the same situation with `CounterId`).
