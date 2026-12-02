# verdigris-datalog

## 2026-12-02

### Agreed with the user
- Editing job from the orchestrator: add `horsemanship` (CR 702.31) to `vocabulary`, wire it wherever flying/shadow are wired, add a red-first test that proves a block is rejected in a real game, run the gate, and make one commit on `verdigris-datalog`.
- Leash and stop rule were in `.local-run/orchestrator/2026-12-02-keyword-feasibility/worker-env.md`. No stop-rule condition arose: the keyword needs no new logic/terms variant, no new engine concept, no rule/config change, and follows the CR exactly (702.31b is flying minus reach).

### Changed
- `feat(vocabulary): 702.31b horsemanship` (this commit) — new keyword file `crates/vocabulary/src/keywords/r702_31b_horsemanship.rs` (`THIS.cant_be(blocked()).except_by(creatures().with(ID)).per(BLOCKERS)`), registration in `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`, `terms/keyword_all.rs`; real reference card `WEI_ELITE_COMPANIONS` (Portal Three Kingdoms, printed Oracle text) in the shared vocabulary fixtures; red-first real-game test in `__rules__/r509_1a_declare_blockers.rs`, definition test in `__legality_rules__/keyword_abilities_tests.rs`, and one more assertion in `keyword_restriction_ids.rs::test_usage`. The real-game test first failed with `702.9b/blockers` (flyer stand-in) instead of `702.31b/blockers`; all 1070 vocabulary + rule-engine tests pass after the keyword was added.

### Touched outside the home area
- `crates/vocabulary/src/**` — shared bottom data layer, no branch owns it; all edits are additive (keyword file, aliases, `ALL`, reference card and its re-exports).
- `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs` — test added to the CR 509.1a file.
- `crates/rule-engine/__legality_rules__/keyword_abilities_tests.rs` — definition test added.
- `crates/rule-engine/__methods__/rule_registry/keyword_restriction_ids.rs` — assertion added; no production change needed because the ID set is derived from `terms::ALL`.
- `docs/branch-notes/verdigris-datalog.md` — this entry.
- No new fixture card under `crates/rule-engine/src/testing/__fixtures__/cards/`: the test uses the shared vocabulary reference card through `testing::Card::from_reference`, because the rule-engine fixture re-export chain (`src/testing/mod.rs`, `src/testing/__fixtures__/mod.rs`) is outside this job's leash.

### Heads-up for other branches
- `vocabulary::terms::ALL` now includes `card_text::horsemanship`; every consumer of `ALL` (rule registry, restriction-ID set, keyword target checks) picks it up automatically.
- `vocabulary::keywords::horsemanship::{ID, BLOCKERS}` and `vocabulary::card_text::horsemanship()` are available. `crates/rule-engine/src/keywords/mod.rs` and `src/prelude/mod.rs` were NOT edited (outside the leash), so rule-engine code must use the fully qualified vocabulary path until that branch adds the re-export.
- `vocabulary::testing::WEI_ELITE_COMPANIONS` is a new shared reference card (Wei Elite Companions, {4}{B}, 3/3, Human Soldier, horsemanship). The parser's GREEN list and oracle JSON were not touched.

## 2026-12-02

### Agreed with the user
- Editing job from the orchestrator: add `fear` (CR 702.36) to `vocabulary`, wire it wherever flying/shadow are wired, add a red-first test that proves the blocking rule works in a real game, run the gate, and make one commit on `verdigris-datalog`.
- Syntax decided with the user: `EventRule`/`THIS.as_::<E>` is deprecated and was not used. Fear uses the rules-wording builder `THIS.cant_be(blocked()).except_by(...).per(...)`.
- Filter design decided with the user: `.by`/`.except_by` now accept a general `logic::Filter` through one new `logic::RestrictionFilter::Matching(logic::Filter)` variant and `impl From<logic::Filter> for logic::RestrictionFilter`; no per-quality builder methods were added to `CreatureFilter`.
- No stop-rule condition arose: no new terms variant or engine concept beyond the allowed `RestrictionFilter` growth, no rule/config change, and the behaviour is exactly CR 702.36b. The feasibility report's `EventRule` sketch was treated as a hint only and rejected in favour of the decided syntax.

### Changed
- `feat(vocabulary): 702.36b fear` (this commit) — new keyword file `crates/vocabulary/src/keywords/r702_36b_fear.rs` (`THIS.cant_be(blocked()).except_by(creature() & (artifact() | black())).per(BLOCKERS)`), registration in `keywords/mod.rs`, `card_text/keywords.rs`, `card_text/mod.rs`, `terms/keyword_all.rs`; new general filter arm in `logic/restriction_filter.rs` (plus `card_text::artifact()`/`black()` filter helpers); real reference card `RAZORTOOTH_RATS` (Razortooth Rats, {2}{B}, 2/1, Creature — Rat, Fear) in the shared vocabulary fixtures; red-first real-game test in `__rules__/r509_1a_declare_blockers.rs`, definition test in `__legality_rules__/keyword_abilities_tests.rs`, condition assertion in `restriction_filter.rs::test_usage`, and one more assertion in `keyword_restriction_ids.rs::test_usage`. The real-game test first failed with `last_rejection() == None` while the new filter arm was a placeholder that matched everything; all 1072 vocabulary + rule-engine tests pass with the real arm (2 skipped).

### Touched outside the home area
- `crates/vocabulary/src/**` — shared bottom data layer, no branch owns it; all edits are additive (keyword file and aliases, `RestrictionFilter` variant + `From`, two filter helpers, `ALL`, reference card and its re-exports).
- `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs` — test added to the CR 509.1a file (leash-granted).
- `crates/rule-engine/__legality_rules__/keyword_abilities_tests.rs` — definition test added (leash-granted).
- `crates/rule-engine/__methods__/rule_registry/keyword_restriction_ids.rs` — assertion added; no production change needed because the ID set is derived from `terms::ALL`.
- `docs/branch-notes/verdigris-datalog.md` — this entry.
- No new fixture card under `crates/rule-engine/src/testing/__fixtures__/cards/`: the test uses the shared vocabulary reference card through `testing::Card::from_reference`, matching the horsemanship test.

### Heads-up for other branches
- `vocabulary::terms::ALL` now includes `card_text::fear`; every consumer of `ALL` (rule registry, restriction-ID set, keyword target checks) picks it up automatically.
- New public items: `vocabulary::keywords::r702_36b_fear` (+ alias `vocabulary::keywords::fear`), `r702_36b_fear::{ID, BLOCKERS}`, `vocabulary::card_text::{fear, artifact, black}`, `vocabulary::logic::RestrictionFilter::Matching`, `impl From<vocabulary::logic::Filter> for vocabulary::logic::RestrictionFilter`, and `vocabulary::testing::RAZORTOOTH_RATS`.
- `crates/rule-engine/src/keywords/mod.rs` and `src/prelude/mod.rs` were NOT edited (outside the leash), so rule-engine code must use the fully qualified `vocabulary::keywords::fear` path until that branch adds the re-export.
- `vocabulary::testing::RAZORTOOTH_RATS` is a new shared reference card (Razortooth Rats, {2}{B}, 2/1, Creature — Rat, fear). The parser's GREEN list and oracle JSON were not touched.
