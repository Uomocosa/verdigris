# verdigris-datalog

## 2026-12-13

### Agreed with the user
- Job P8-0: Datalog translates every fixed count comparison, not only
  "N or more", so exalted's "attacks alone" (`CountOf(attacking() &
  creature(), Exactly(1))`; 506.5: "A creature attacks alone if it's the
  only creature declared as an attacker during the declare attackers
  step") can go through `translate_holds` in P8. `Characteristic` and
  `PlayerQuantity` comparisons stay untranslated.

### Changed
- `feat(rule-engine): datalog translates exactly and at-most counts`
  (this commit; hash in `report-P8-0.md`): `translate_holds`'s `CountOf`
  arm accepts any comparison with a fixed threshold;
  `DatalogLegality::count_holds` now takes `&Comparison` (OrMore->Ge,
  GreaterThan->Gt, Exactly->Eq, OrLess->Le, LessThan->Lt) instead of a
  bare threshold, keeps the `OrMore(1)`/`GreaterThan(0)` existence
  shortcut, and adds a zero rule when the comparison holds at 0: a
  separate existence-helper `holds` rule over the matching atoms, negated
  by a second rule with the same holds head (frogmyr `Count` yields no
  row at zero). Always-true counts (`OrMore(0)`, `GreaterThan(<0)`)
  normalise to `head <- candidate`; never-true counts (`OrLess(<0)`,
  `Exactly(<0)`, `LessThan(<=0)`) allocate their holds index and push no
  rule (empty relation). Gate green: `just fmt`, `just clippy`,
  `just lint`, `just test` (2146 passed, 35 skipped; +7 tests).

### Touched outside the home area
- One forced extraction beyond the brief's literal leash: clippy's
  pedantic `too_many_lines` (129/100, then 115/100 after inlining) would
  need an `#[allow]` no agent may add, so the defending-player counted
  atoms moved verbatim to a new delegate `count_part_literals`
  (`mtds/datalog_legality/count_part_literals.rs`, shell beside
  `count_holds` in `src/legality/datalog_legality.rs`, two lines in
  `mtds/datalog_legality/mod.rs`). The shell signature change itself is
  the `count_holds` caller the brief named. No frogmyr, vocabulary or
  `__rules__` change: negation of the derived existence helper
  stratifies as-is.

### Heads-up for other branches
- P8 trigger matching: `ATTACK_ALONE`'s `Exactly(1)` now translates and
  evaluates (0/1/2 attackers pinned in `translate_holds` tests); the
  trigger path itself is unchanged.
- A never-true count still consumes one holds index
  (`next_hold`/`holds_used` count it) but has no defining rule; readers
  must treat an absent `holds_N` row as false, as they already do.
- The MockGame attacks-alone test was not extended: it compares no
  Datalog path today, so the unit evaluation tests carry this job.

## 2026-12-13

### Agreed with the user
- Job P7-6: `automatic_pay_mana` is a pool-only helper that never guesses a
  player choice: `variable > 0` ({X}) or `phyrexian.is_some()` answers
  `Ambiguous` with the pool unchanged; otherwise `pay` answers `Paid` /
  `Impossible` (pool unchanged on `Impossible`). It never activates a mana
  ability (601.2g: the player activates them before costs are paid), never
  picks X (107.3a), never picks Phyrexian life vs mana (107.4f, 601.2b), and
  is not wired into any `__rules__` system or MockGame in this job — a helper
  for tests/UI. Generic spending order is not asked: 107.4b generic mana
  "can be paid with any type of mana", which mana pays the generic part is
  the player's choice (601.2h), but the existing deterministic
  `GENERIC_COST_COLOR_ORDER` spend in `pay` is unchanged (its rationale is
  already at `crates/rule-engine/src/constants.rs:6`).

### Changed
- `feat(rule-engine): automatic_pay_mana pays from the pool when no choice is needed`
  (this commit; hash in `report-P7-6.md`): `ManaPool::automatic_pay_mana`
  shell (`crates/rule-engine/src/cards/mana_pool.rs:81`) with body in
  `crates/rule-engine/mtds/mana_pool/automatic_pay_mana.rs`; `cards::AutoPay`
  (`Paid` / `Impossible` / `Ambiguous`) in
  `crates/rule-engine/src/cards/__basic__/enums.rs`, re-exported flat from
  `cards`. `test_usage` covers Paid {1}{R} from {R}{G} (pool empty after),
  Impossible {R}{R} from {R} (pool unchanged), Ambiguous {X}{R} and a
  Phyrexian {R/P} cost (pool unchanged; both would have been payable by
  `pay`, which ignores `variable` and the life option, so the guard runs
  first), and Paid {C} from colorless. Gate green: `just fmt`,
  `just check-crate verdigris-rule-engine` (clippy + lint), `just test`
  (2139 passed, 35 skipped).

### Touched outside the home area
- Placement deviation from the brief's literal leash, decided by the linter
  (the brief said "AutoPay if it belongs there per lele"): a first draft with
  `AutoPay` in `mana_pool.rs` failed `LELECORE001` (one public item per
  file; 2 errors), so the enum sits in `cards/__basic__/enums.rs` (new file)
  with its flat re-export in `cards/mod.rs` and the `pub mod enums;` line in
  `cards/__basic__/mod.rs` — the container-placement home for a plain enum
  (`LELE020`). The brief's doc-comment `# Notes` likewise cannot live on the
  shell: the same draft failed `LELECORE015` (31 errors; `///` is banned in
  rule-engine `src/`/`mtds/` outside `constants.rs`), so the Notes text is in
  this entry and `report-P7-6.md` instead. No `lele.toml` change; no
  vocabulary change; no other crate's code changed.

### Heads-up for other branches
- Tests/UI may call `pool.automatic_pay_mana(cost) -> cards::AutoPay`; treat
  `Ambiguous` as "ask the player" (announce X, or life vs mana), never as a
  failure, and `Impossible` as unpayable from this pool alone (601.2h:
  "Unpayable costs can't be paid") — a player may still activate mana
  abilities first (601.2g). Rule systems must not call it yet; wiring it into
  payment is a later job, replacing the direct `pay` call sites deliberately.

## 2026-12-13

### Agreed with the user
- Job P7-3a: `{C}` is its own cost component, payable only with colorless mana
  (107.4c), instead of folding into generic (107.4b). Generic still pays with any
  mana; a colorless reduction spilling into generic (118.7d) is P7-3, not this job.

### Changed
- `feat(vocabulary): {C} is a colorless cost component` (this commit; hash in
  `report-P7-3a.md`): `Cost.colorless: u8`, `Cost::plus(Colorless)`, `cost!` `C` arm,
  `mana_value`, `printed_symbols` (Generic first, then Colorless per pip), `times`,
  and `ManaPool::pay` paying the colorless component first from `pool.colorless`.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test`
  (2123 passed, 35 skipped).

### Touched outside the home area
- `crates/vocabulary/src/card_text/macros.rs` — the `cost!` macro's `C` arm
  (one line): `cost![C]` must build the colorless component or the asserts cannot
  pass; the archived proposal (`docs/branch-notes/archive/2026-12-07.md:239`) named
  this arm. `vocabulary::logic::Cost` gained a field every crate reads; no other
  crate's code changed (all other `Cost { .. }` literals use `..Default`).

### Heads-up for other branches
- Parser: `parsed_cost` already routes `{C}` through `Cost::plus`
  (`crates/parser/mtds/oracle_card/parsed_cost.rs:38`), so parsed Eldrazi costs
  now carry `colorless` instead of `generic` — no parser change needed, and
  parsed == `cost![C]` again.
- UI: `printed_symbols` now returns `ManaSymbol::Colorless` pips (after the
  colored pips); the icon code already handled `Colorless`.
- `Cost` exhaustive literals must add `colorless` or use `..`; mana value counts
  `{C}` as 1 (202.3).

## 2026-12-13

### Agreed with the user
- Job P7-2: Datalog says WHICH cost changes apply to a spell and how many times
  (`cost_change(Spell, Source, Ordinal, Times)`), no arithmetic, no order; the
  `Cost` itself stays in Rust, read by ordinal through one shared helper.
  Helper lives in the rule engine (`DatalogLegality::ordered_cost_changes`,
  `pub(crate)`), beside `ordered_activated_abilities`, not in vocabulary:
  the only present and planned readers are rule-engine code in this crate.

### Changed
- `feat(rule-engine): datalog says which cost changes apply to a spell` (this
  commit; hash in `report-P7-2.md`): `cost_change` relation;
  `DatalogLegality::cost_changes(answers, spell) -> Vec<(source, ordinal, times)>`
  (atomic shell + `mtds/datalog_legality/cost_changes.rs`), compiler
  `compile_card_cost_changes` (continuous statics need `in_zone(src,
  "Battlefield", _)` per 113.6, the spell's own keyword needs `on_stack(spell)`
  per 702.41a), and `cost_change_count_branches` (per-count DNF atoms with
  `Eq`-to-ground substitution and counted-var renaming). Test cards Thalia,
  Guardian of Thraben, Frogmite and Ornithopter. Affinity with zero artifacts
  yields no row (frogmyr `Count` has no zero-match row), pinned by test.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area
- `crates/rule-engine/src/testing/` fixtures (+ the `mod.rs` export lists and
  `ALL_CARDS`): three real test cards. No vocabulary change: the ordinal
  helper is rule-engine `pub(crate)`, so no shared type changed and no other
  crate reads a new item.

### Heads-up for other branches
- P7-4 (payment wiring, another branch's job next): read each answer's
  `Change` back through `ordered_cost_changes(definition)[ordinal]`;
  a `TranslationError` from `cost_changes` is the fallback signal, nothing
  is silently dropped. A zero `per` count is absent, not a zero row.
- Frogmite's fixture filter spells `permanent()` out
  (`permanent() & artifact() & controlled_by(YOU)`) because today's
  `card_text::artifact()` is a bare card-type filter (109.2) and the spell
  itself would otherwise count as an artifact its caster controls.
  P7-5's `affinity_for(artifact())` should fold permanent + control in.

## 2026-12-13

### Agreed with the user
- Job P7-3: pure cost arithmetic per 601.2f / 118.7a-d (brief's decided design):
  `Cost::increased_by` / `Cost::reduced_by` in vocabulary; rule-engine
  `total_mana_cost` applies increases first, then reductions in the given
  order; not wired anywhere yet (P7-4).
- Order question, answered before coding the fold: under 118.7a-d alone the
  order of reductions cannot change the total (proof and brute force in
  `report-P7-3.md`), so a P7-3b player-order choice is NOT needed. Increases
  before reductions DO matter and are pinned by a test.

### Changed
- `feat(vocabulary): cost increases and reductions per 601.2f and 118.7` (this
  commit; hash in `report-P7-3.md`): `Cost::increased_by` (component-wise
  saturating add) and `Cost::reduced_by` (118.7a-d spill into generic,
  saturating at {0}) as shells in `crates/vocabulary/src/logic/cost.rs` with
  bodies in `crates/vocabulary/mtds/cost/increased_by.rs` /
  `reduced_by.rs`; `DatalogLegality::total_mana_cost(base, increases,
  reductions)` shell in `crates/rule-engine/src/legality/datalog_legality.rs`
  with body in `crates/rule-engine/mtds/datalog_legality/total_mana_cost.rs`.
  Gate green: `just fmt`, per-crate clippy+lint (`check-crate` for vocabulary
  and verdigris-rule-engine), `just test` (2133 passed, 35 skipped).

### Touched outside the home area
- `crates/vocabulary/` (shared, no branch owns it): two additive methods on
  `vocabulary::logic::Cost` that every crate reads; no field or shape change,
  and no other crate's code changed.
- Placement deviation from the brief's example (`mtds/mana_pool/`): an orphan
  free function there produced `dead_code` + `unused_import` warnings
  (`total_mana_cost.rs:3`, "function `total_mana_cost` is never used"), which
  fail the `-D warnings` clippy gate; every `mtds/` body in this crate is a
  delegate of a `src/` shell (LELECORE016). It therefore sits on
  `DatalogLegality` beside `cost_changes` (P7-2 pattern, cf.
  `ordered_cost_changes`), in this branch's home area. The shell line in
  `datalog_legality.rs` is beyond the brief's literal "one new file + its
  mod.rs" leash; flagged in `report-P7-3.md`.

### Heads-up for other branches
- P7-4: at `UnpaidCost` lock-in call
  `DatalogLegality::total_mana_cost(base, increases, reductions)` with the
  reductions in any order (118.7a-d make order irrelevant); increases-first
  is load-bearing (`{1}` + `{R}` - `{R}` = `{1}`; reductions-first would
  give `{R}`, pinned in `total_mana_cost.rs` tests).
- `{X}` is untouched by reductions (no announced value is an input; 107.3a,
  601.2b) and `ManaPool::pay` still ignores `variable`
  (`crates/rule-engine/mtds/mana_pool/pay.rs:5`): substituting the announced
  X before payment is P7-4's, pre-existing.
- 118.7e (hybrid half choice) and 118.7g (snow) remain not modelled —
  `Cost::plus` rejects both (`crates/vocabulary/src/logic/cost.rs` in the new
  `# Notes`); 118.7f needs no case (the Phyrexian symbol already counts in
  its color field). `Cost::phyrexian` still names one color only:
  `increased_by` keeps the increase's flag (`other.or(self)`, as `plus`
  concatenation does), so a second, different Phyrexian symbol keeps its
  color count but loses its life-payment flag (pre-existing limit,
  `printed_symbols`).

## 2026-12-13

### Agreed with the user
- Job P7-4: 601.2f locks in the total cost between announcing targets (601.2c)
  and paying (601.2g/601.2h). The base is what 601.2c inserted (printed cost, or
  the alternative cost for flashback, so 118.9d applies increases/reductions to
  the alternative cost); Datalog says which changes apply and how many times,
  each change is read back by ordinal, and `total_mana_cost` applies increases
  before reductions. Reduction order is the answered order: P7-3 proved order
  cannot change the total under 118.7a-d.

### Changed
- `feat(rule-engine): 601.2f locks in the total cost` (this commit; hash in
  `report-P7-4.md`): new `__rules__/r601_2f_total_cost.rs` (asks
  `cost_changes`, reads each change back through `ordered_cost_changes`,
  multiplies by `times`, calls `total_mana_cost`, rewrites `UnpaidCost.mana`
  and inserts the new `stack::TotalCostLockedIn` marker, which is what stops
  any recomputation), registered in `__rules__/mod.rs` and scheduled after
  601.2c and before 119.4/601.2h in `add_priority_action_systems` (the first
  five priority-action systems now run as one chained group: Bevy tuples cap
  at 20 systems and the flat list reached 21; the system count test goes
  39 -> 40). A `TranslationError` is pushed to `LegalityFailure`, traced at
  `verdigris::datalog::fallback`, and the base cost locks in unchanged.
  Tests: `noncreature_spells_cost_one_more_with_thalia` (Lightning Bolt needs
  {1}{R} under Thalia and is rejected `CannotPay` with only {R}; Grizzly Bears
  is unaffected) and `frogmite_costs_two_less_for_two_artifacts` ({2} casts
  Frogmite with two Ornithopters, {1} cannot).
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area
- `crates/rule-engine/src/stack/` (`TotalCostLockedIn` marker component in
  `__basic__/components.rs`, re-exported from `stack/mod.rs`): the marker is
  chosen over a field on `UnpaidCost` so the insert sites in 601.2c and 602.2
  stay untouched; a stack entity is spawned fresh per zone change
  (`zones::move_object`), so the marker can never outlive its cast. No
  vocabulary change; `r601_2c_targets.rs` unchanged.

### Heads-up for other branches
- Activated abilities are NOT locked in yet: 602.2b’s analog of 601.2f waits
  until the Datalog cost-change compiler answers for ability objects (today it
  compiles only Cast-target changes, `compile_card_cost_changes.rs:39`), and
  no card changes an activation cost yet. The new rule also leaves
  `AbilityOnStack` objects alone, so their printed activation cost is paid as
  before.
- Announced X is still not substituted before payment (pre-existing, flagged
  by P7-3): reductions leave `Cost.variable` untouched and `ManaPool::pay`
  ignores it.

## 2026-12-13

### Agreed with the user
- Jobs P7-5 + P7-5b: cost changes name the event they change. One Oracle
  sentence = one ability: `.to(pattern)` returns one `Continuous` whose rule
  change targets a `Target::CostPattern` (cast and/or activate, `|` unions,
  optionally narrowed by origin zone `cast().from(..)` / `cast().from(!HAND)`,
  601.2a). The P7-5 keyword-shaped both-events ability was rejected (no CR
  counterpart). "For each" is an amount: `cost![1] * Count::Matching(..)`.
  Affinity adds "permanent ... you control" itself (109.2 + 702.41a), so card
  text passes only the printed [text].

### Changed
- `feat(vocabulary): cost changes name the event they change` (this commit;
  hash in `report-P7-5.md` P7-5b appendix): `Change::CostIncrease/CostReduction`
  carry `CostAmount { mana, per }` (`From<Cost>`, `Mul<Count> for Cost`);
  builders `all(f).costs_more(amount).to(pattern)` / `costs_less(..)` replace
  `costs_more_to_cast`/`costs_less_to_cast`/`costs_less_to_cast_for_each`;
  `Target::covers` answers pattern lookups (plain `Event` covers only itself);
  `Rules::changes` evaluates origin zones from `CastFromZone` (601.2a);
  `compile_card_cost_changes` returns `Untranslatable(ZoneIs(..))` for
  zone-narrowed patterns (no cast-origin Datalog fact yet) and compiles
  zone-free cast patterns as before. Tests: builder unit tests for
  cast/activate/both/from shapes, `covers` asserts, counted-increase branches,
  `origin_zone_pattern_applies_only_from_that_zone` (TEST_GRAVEYARD_COST +
  Think Twice flashback), existing Thalia/Frogmite/P7-2 tests green.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area
- `crates/vocabulary` (shared): new `CostAmount`, `CostPattern`, `OriginZone`,
  `CostEvents` terms; `Target::CostPattern` variant + `covers`; builders
  renamed (above); affinity filter now wraps permanent+control; `cast()`/
  `activate()` exported from the vocabulary prelude only (glob ambiguity with
  the `events::cast`/`activate` modules keeps them out of `card_text::*`, so
  fixtures still write `vocabulary::terms::cast()`).
- `crates/rule-engine`: `mtds/rules/changes.rs` (covers + origin evaluation),
  `mtds/rules/replacements.rs` and `mtds/card/restriction.rs` (covers),
  `rule_registry.rs` (pattern resolution), `compile_card_cost_changes` split
  into `compile_cost_change_entry`, new `TEST_GRAVEYARD_COST` fixture.

### Heads-up for other branches
- `activate()` patterns are data only: cost changes still apply only to
  casting (activation lock-in per 602.2b is future work; noted in
  `r601_2f_total_cost.rs`).
- Zone-narrowed cost patterns are `Untranslatable` to Datalog until a
  cast-origin fact exists; `r601_2f` then locks the base cost and records the
  failure. The Rust path already evaluates them.
- Parser/UI branches: `costs_more_to_cast` and friends are gone; card text now
  writes `all(f).costs_more(cost![1]).to(cast())`.

## 2026-12-13

### Agreed with the user
- P8 trial decisions (plan-P8 §6, all accepted): intervening-if is part of
  "matches" (CR 603.4); YOU is the source ability's controller via the
  `controller` fact, never legality's acting-player `PLAYER_VAR`;
  `DatalogLegality::match_cast_triggers` as an `#[atomic_delegates]` method;
  read-only parity helper (`MockGame::read_rules` style, rule 7); snapshot is
  the same one Rust uses at cast; output is `(source, ability_ordinal, holder)`.
  Rust stays the live detector path; performance is measured later (P8-4).

### Changed
- This commit `feat(rule-engine): datalog matches the prowess cast trigger
  (trial, parity with rust)`: `DatalogLegality::match_cast_triggers(answers,
  &events::Cast) -> Result<Vec<TriggerMatch>, TranslationError>` compiles each
  on-battlefield source's `Provided` cast-trigger ability (subject +
  definition + intervening-if) to Datalog rules over `project_facts` plus a
  `cast_trigger_candidate` fact, and returns sorted `TriggerMatch` rows.
  New `legality::TriggerMatch` in `__basic__/structs.rs`; helpers
  `compile_cast_trigger`, `translate_trigger_condition` (+compound/atom),
  `trigger_controlled_by_literals`, `trigger_leaf`, `trigger_of_subject`,
  `trigger_event_is_matches`. Prowess subject `Spell & !Creature &
  ControlledBy(You)` (702.108a) translates via `on_stack`, negated
  `card_type`, and a `controller(Spell, SourceController)` +
  `controller(Source, SourceController)` join. Red-first: the prowess test in
  `r601_2i_cast_triggers.rs` gained two parity asserts (own-cast bolt and
  opponent-cast bolt) through the new read-only
  `MockGame::assert_cast_trigger_parity`, which runs the live
  `push_provided` into a throwaway queue and compares sets. `push_provided`
  itself is unchanged (no factoring needed). Gate: `just tp
  verdigris-rule-engine prowess`, `just check-crate verdigris-rule-engine`,
  `just test`.

### Touched outside the home area
- `crates/rule-engine/__rules__/r601_2i_cast_triggers.rs` (tests only:
  parity asserts + opponent-cast segment in the existing prowess test).
- `crates/rule-engine/src/testing/__app__/mock_game.rs` +
  `crates/rule-engine/mtds/mock_game/assert_cast_trigger_parity.rs` (+ its
  `mod.rs`): the read-only parity helper; the delegate body lives in
  `mtds/mock_game/` because MockGame methods are atomic delegates.
- Everything else is inside the legality home area (`src/legality/`,
  `mtds/datalog_legality/`). No vocabulary or frogmyr change.

### Heads-up for other branches
- Untranslatable trigger conditions fail loudly with
  `TranslationError::Untranslatable` (no silent drop): `ControlledBy(All)`,
  bare atoms in an intervening-if (Rust evaluates those with viewpoint
  `None`), nested `Defines`, `Of` against anything but the cast spell/caster,
  and atoms whose existing translation would bind legality's `PLAYER_VAR` or
  the viewer-relative `YOU_CONTROL`. Attack/exalted matching (the `Exactly`
  count) is still P8-2; `Spell` translates as `on_stack` (the
  `AbilityOnStack` exclusion of `eval_spell` is not modelled).

## 2026-12-13

### Agreed with the user
- P8-2 is the exalted mirror of P8-1: same `TriggerMatch` type, same
  YOU = source-controller binding, same read-only parity helper shape, Rust
  detector stays live. The attacks-alone count is evaluated on the
  post-declaration snapshot Rust uses (plan-P8 open question 5).

### Changed
- This commit `feat(rule-engine): datalog matches the exalted attack trigger
  (trial, parity with rust)`: `DatalogLegality::match_attack_triggers(answers,
  &events::Attack) -> Result<Vec<TriggerMatch>, TranslationError>` mirrors
  `match_cast_triggers` over an `attack_trigger_candidate(attacker, player)`
  fact (viewer = attacker's controller). Exalted (CR 702.83a) subject
  `creature() & controlled_by(YOU)` over the attacker joins
  `controller(Attacker, SourceController)` with the ground
  `controller(Source, SourceController)` fact, so YOU is the exalted
  permanent's controller; Rogue Kavu's `THIS` subject compiles to
  `Attacker == Source`. The `ATTACK_ALONE` definition (CR 506.5/702.83b)
  expands to `EventIs(Attack)` plus `CountOf(attacking() & creature(),
  Exactly(1))`, translated by reusing P8-0's `count_holds` (head terms
  remapped onto the trigger candidate). Trigger holds heads
  (`trigger_leaf`, `translate_trigger_compound`) now take their terms from
  the candidate atom instead of hard-coding Spell/Caster, and a nested
  `Defines` inside a definition default expands to its default (this is how
  `ATTACK` sits inside `ATTACK_ALONE`). Red-first: parity asserts added to
  the existing attacks-alone tests in
  `r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs` (lone attacker, two
  attackers on both events, two exalted sources) plus one new test for the
  opponent's exalted permanent, which no existing test reached (clippy's
  100-line limit also kept it out of the already-long multi-segment exalted
  test). Gate: `just tp verdigris-rule-engine attacks_alone`, `just tp
  verdigris-rule-engine trigger` (83/83), `just check-crate
  verdigris-rule-engine`, `just test`.

### Touched outside the home area
- `crates/rule-engine/__rules__/r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs`
  (tests only: parity asserts in three existing tests + the new
  opponent-exalted test).
- `crates/rule-engine/src/testing/__app__/mock_game.rs` +
  `crates/rule-engine/mtds/mock_game/assert_attack_trigger_parity.rs` (+ its
  `mod.rs`): the read-only parity helper, same delegate-body shape as P8-1.
- `translate_trigger_condition.rs`, `translate_trigger_leaf`/`trigger_leaf.rs`,
  `translate_trigger_compound.rs`, `trigger_event_is_matches.rs`,
  `trigger_of_subject.rs` are inside the legality home area but are shared
  with the cast matcher; their changes are additive (candidate-term heads,
  attack event arms, `CountOf` and `THIS` arms, nested-`Defines` expansion).
  No vocabulary or frogmyr change.

### Heads-up for other branches
- Nested `Defines` now expand to their default in trigger matching (P8-1
  listed them as untranslatable); a nested definition's waived/widened
  (`counts_as`) meaning is still not modelled — the top-level definition's
  waived check in `compile_*_trigger` is the existing cast behaviour. The
  `TEST_ATTACK_ALONE` widening segment of the exalted test therefore has no
  parity assert. `CountOf` in an intervening-if (viewpoint `None`) stays
  `Untranslatable`, as do `THIS` atoms there. This CR printing has no
  702.83c; multiple exalted instances match because each source compiles its
  own ability ordinal (702.83a per instance, cf. 603.2c once per event).

## 2026-12-13

### Agreed with the user
- Job P8-3 (plan-P8 §4/§5 Commit 6): measure the P8-1/P8-2 Datalog trigger
  matching against the Rust collector and report the numbers; performance is
  a report, not a pass bar, and no optimisation is done in this job. One
  `#[ignore = "perf: manual P8 measurement"]` test, MockGame scenarios for
  prowess (Monastery Swiftspear + Lightning Bolt) and exalted (lone attack),
  warm once then N=1000 per series (Rust collector, Datalog matcher total,
  and `project_facts` timed separately; compile+evaluate is the residual).

### Changed
- `test(rule-engine): measure datalog vs rust trigger matching (manual)`
  (this commit; hash in `report-P8-3.md`): one ignored measure test in
  `crates/rule-engine/__legality_rules__/measure_trigger_matching.rs`
  (+ `pub mod` line in `__legality_rules__/mod.rs`). Inside one read-only
  `MockGame::read_rules` per scenario it warms once, asserts both paths find
  the one match, then times 1000 iterations of `push_provided` into a
  throwaway queue (Rust), `match_cast_triggers`/`match_attack_triggers`
  (Datalog total) and `project_facts`, printing median/mean µs.
  Debug medians: prowess Rust 20.8µs vs Datalog 17395.4µs (836x;
  projection 17252.7µs, compile+evaluate residual 142.8µs); exalted Rust
  48.5µs vs Datalog 10934.6µs (225x; projection 10762.7µs, residual 171.9µs).
  Release medians: prowess 1.9µs vs 1470.8µs (774x; projection 1425.1µs);
  exalted 3.4µs vs 956.2µs (281x; projection 886.5µs). `just test` summary
  before `Summary [45.821s] 2161 passed, 35 skipped`, after
  `Summary [45.591s] 2161 passed, 36 skipped` (the measure test is ignored).
  Gate green: `just fmt`, `just check-crate verdigris-rule-engine`,
  `just test` (both runs).

### Touched outside the home area
- Placement deviation from the brief's literal "next to the matchers"
  (lint-forced, verified): a first draft in `mtds/datalog_legality/` failed
  LELECORE014 (orphan method file) and LELE023/LELETEST004 (`#[cfg(test)]`
  mod in mod.rs), and any `src/`/`mtds/` placement fails LELE033 —
  `std::time::Instant` is banned by the "rule-engine is headless" boundary
  (`folders = ["src"]`, `cannot_use = ["std::time", ...]`) even inside
  `#[cfg(test)]` (probe in `src/legality/datalog_legality.rs` confirmed,
  then reverted). `__legality_rules__/` already hosts test-only files
  (`arg_id_tests.rs` et al.) outside that boundary, so the test lives there
  with the same `#[cfg(test)] mod tests` shape. Net diff touches only that
  folder plus this note; no production code changed.

### Heads-up for other branches
- The cost is projection, not evaluation: 93-99% of every Datalog match call
  is `project_facts` (full legality projection: per-visible-entity facts,
  visible x players `pair_facts`, visible^2 `pair_facts_for`, history), while
  compile+evaluate+extraction is 46-172µs median. Anyone wiring the Datalog
  matcher live should project only the relations trigger rules read
  (candidate, controller, card_type/has/on_stack) and/or cache the compiled
  trigger program like `Ruleset::program_for`; sharing one projection per
  detector tick is the P8-1/P8-2 open question, now quantified.
- Timing a manual perf test inside `src/` needs a boundary decision first:
  `Instant` in a `#[cfg(test)]` mod under `src/` trips LELE033 today.

## 2026-12-14

### Agreed with the user
- Job P9-0 (plan P9): rule-engine card fixtures write bare `cast()` /
  `activate()` cost patterns instead of `vocabulary::terms::cast()`. The
  cause is the rule-engine prelude never re-exporting them
  (`crates/vocabulary/src/prelude.rs:40` already exports both;
  `crates/rule-engine/src/testing/prelude/mod.rs:1` re-exports the crate
  prelude), not a clash with `events::cast` — `crates/vocabulary/src/events/cast.rs:23`
  holds only `struct Cast`. `crates/rule-engine/src/legality/prelude.rs:15`
  exports the `events::cast` module, but no file glob-imports both it and
  the crate/testing prelude (the full `check-crate` build confirms no
  ambiguity).

### Changed
- `refactor(rule-engine): bare cast()/activate() cost patterns in fixtures`
  (this commit; hash in `report-P9-0.md`):
  `pub use vocabulary::terms::{activate, cast};` added to
  `crates/rule-engine/src/prelude/mod.rs:44`; Thalia
  (`crates/rule-engine/src/testing/__fixtures__/cards/thalia_guardian_of_thraben.rs:14`)
  and the graveyard-cost fixture
  (`crates/rule-engine/src/testing/__fixtures__/cards/test_graveyard_cost.rs:8`)
  now write `.to(cast())` / `.to(cast().from(GRAVEYARD))`. Gate green:
  `just fmt`, `just check-crate verdigris-rule-engine`,
  `just tp verdigris-rule-engine thalia`, `origin_zone_pattern`,
  `compile_cost_change_entry`, and `just test`.

### Touched outside the home area
- The brief named `crates/rule-engine/src/prelude.rs`; the actual file is
  `crates/rule-engine/src/prelude/mod.rs` (directory module). No vocabulary
  change (its own tests untouched) and no other crate changed.

### Heads-up for other branches
- Fixtures and any `crate::prelude` / `testing::prelude` glob importer can
  now write `.to(cast())` and `.to(activate())` bare; `activate()` has no
  fixture user yet but is exported alongside `cast()`.

## 2026-12-14

### Agreed with the user
- Job P9-1 (plan P9): trigger matchers project only the relations their
  compiled program reads. The brief's name `Program::base_relations`
  (body relations minus head relations) wins over plan.md's
  `body_relations()` wording. Legality keeps the full `project_facts`.
  A needed relation with no projector is
  `TranslationError::UnprojectedRelation`, never an empty fact set; the
  matchers strip only their own candidate relation
  (`cast_trigger_candidate` / `attack_trigger_candidate`) before
  projecting. `controller` stays projected: `entity_facts` produces it,
  so the matcher-added per-source controller facts are on top of, not
  instead of, the projected ones.

### Changed
- `perf(rule-engine): trigger matching projects only the relations its
  program reads` (this commit; hash and timings in
  `report-P9-1.md`): frogmyr `Program::base_relations`
  (`crates/frogmyr/src/program.rs:24`, body in
  `crates/frogmyr/mtds/program/base_relations.rs:7`); a 12-entry
  `DatalogLegality::PROJECTORS` table
  (`crates/rule-engine/src/legality/datalog_legality.rs:760`) with
  `project_facts` reimplemented as run-every-projector
  (`crates/rule-engine/mtds/datalog_legality/project_facts.rs:12`, fallback
  debug block kept) and `project_facts_for(answers, viewer, needed)`
  running only intersecting projectors
  (`crates/rule-engine/mtds/datalog_legality/project_facts_for.rs:10`,
  trace target `verdigris::datalog::projection`); both matchers compile
  first and project `base_relations` minus their candidate
  (`match_cast_triggers.rs:52`, `match_attack_triggers.rs:58`). Self-check
  `projectors_emit_only_the_relations_they_claim`
  (`datalog_legality.rs:1188`) runs every projector alone on a
  battlefield/hand/stack/graveyard board. Release timing
  (`measure_trigger_match_rust_vs_datalog`): prowess_cast datalog
  1470.8µs → 81.0µs median, exalted_lone_attack 956.2µs → 94.8µs (the
  test's projection column still times the full `project_facts`).
  Gates: `just fmt`, `just check-crate frogmyr`,
  `just check-crate verdigris-rule-engine`, `just test` (2166 passed).

### Touched outside the home area
- Inside the leash folders but beyond the parenthetical shell/error
  files: `crates/rule-engine/src/legality/mod.rs` (one re-export) and
  `crates/rule-engine/src/legality/__basic__/structs.rs`
  (`FactProjector`, lint-forced: LELECORE001 one-item-per-file and
  LELE020 behaviour-free types in `__basic__/`). 15 files touched in
  total; the extra projector delegate files (`project_facts_for.rs`,
  `project_source.rs`, `project_you_control.rs`) are LELECORE009-forced
  splits of the wrapper bodies. No vocabulary change.

### Heads-up for other branches
- New API other crates can read: `frogmyr::Program::base_relations`,
  `DatalogLegality::project_facts_for`,
  `TranslationError::UnprojectedRelation(Rel)`, and
  `legality::FactProjector` (re-exported from `__basic__/structs.rs`).
- A future trigger condition that translates to a relation no projector
  produces now fails trigger matching with `UnprojectedRelation`
  instead of silently matching nothing; add the relation to a
  projector's `produces` (and to its `run`) when that happens.
- Both current trigger programs also run `history_facts`, solely
  because buried cards' `card_type` rows are produced there; splitting
  burial facts into their own projector is a possible P9 follow-up.

## 2026-12-14

### Agreed with the user
- Job P9-2a (plan P9): `compile_cast_trigger` / `compile_attack_trigger`
  no longer read the event (603.2 matching unchanged; only where the
  event-dependent values are computed moves). The brief allowed either
  two scalar params or a named binding type; chosen: the named type
  (below), because the binding computation had to leave the matchers
  anyway (see Touched) and P9-2b's cache key will want the pair as one
  `Hash` value. Bool field named `is_definition_waived` (question form)
  instead of the brief sketch's `definition_waived`.

### Changed
- `refactor(rule-engine): compile trigger rules without the event`
  (this commit; hash in `report-P9-2a.md`): `answers.resolve(holder, event)`
  (subject var) and `answers.waived(event, Target::Definition(id), ..)`
  moved out of both compiles into new delegates
  `cast_trigger_binding` (`mtds/datalog_legality/cast_trigger_binding.rs:8`)
  and `attack_trigger_binding` (`mtds/datalog_legality/attack_trigger_binding.rs:8`),
  each returning `Option<TriggerBinding>` (`Ok(None)` = helper's
  non-`Provided` / no matching event id in `definition.events()` /
  `resolve` gives no entity-or-player; the subject-var mismatch still
  returns the same `Untranslatable(definition_condition.clone())`).
  `legality::TriggerBinding { subject_var, is_definition_waived }`
  (Debug/Clone/Copy/PartialEq/Eq/Hash) lives in
  `src/legality/__basic__/structs.rs` (LELE020-forced, same as P9-1's
  `FactProjector`), re-exported from `src/legality/mod.rs:23`.
  `compile_cast_trigger` / `compile_attack_trigger` now take
  `(source, ability, ability_ordinal, binding)` — no `answers`, no event
  (`compile_cast_trigger.rs:12`); the waived guard is
  `Condition::Defines(_) if is_definition_waived` (`:54`). Matchers call
  helper then compile (`match_cast_triggers.rs:41`,
  `match_attack_triggers.rs:47`). Waived is computed via
  `definition.named()` + `is_some_and` (only for a bare `Defines`, as
  before) and now runs before subject translation in compile (pure
  predicate, no `Result`; no observable change). `compile_*` no longer
  re-finds the holder in `definition.events()` — that gate moved to the
  binding helpers; a direct compile caller must pass a binding that
  could have come from them (only the matchers call compile in prod).
  Gates: `just fmt`, `just check-crate verdigris-rule-engine`,
  `just tp verdigris-rule-engine prowess` (2), `exalted` (3),
  `compile_` (90), `trigger_binding` (2 new `test_usage`), `just test`
  (2168 passed = 2166 + the 2 new binding tests). No test assertion
  changed: the two compile `test_usage` call sites now pass a literal
  `TriggerBinding` (`SPELL_VAR`/`ATTACKER_VAR`, `false`) — verified
  correct by the new binding tests asserting the full binding on the
  same boards; all parity/agreement assertions untouched.

### Touched outside the home area
- Inside the leash folders but beyond the enumerated files, lint/clippy-forced:
  `mtds/datalog_legality/{cast,attack}_trigger_binding.rs` (new) and
  `mtds/datalog_legality/mod.rs` (registration) — putting the moved
  binding code inline in the matchers broke clippy `too_many_lines`
  (115/100 cast, 121/100 attack), so it became two delegates (shells at
  `datalog_legality.rs:557`/`:563`); `src/legality/__basic__/structs.rs`
  (`TriggerBinding`, LELE020; the brief's "new type file" is this
  container file instead of a new `trigger_binding.rs`).
  `src/legality/mod.rs` gained the one re-export (in leash).
  10 code files + this note. No vocabulary, frogmyr or config change;
  `lele.toml` untouched (banner's 8 relaxes are the pre-existing set,
  unchanged).

### Heads-up for other branches
- P9-2b can now cache `compile_*` results keyed by
  `(source, ability_ordinal, ability hash, TriggerBinding)`:
  `TriggerBinding` derives `Hash`. Note `is_definition_waived` is
  event-dependent, so two events of the same type can legitimately bind
  the same ability differently — the binding must stay in the key (or
  the cache must be cleared whenever a waiver could change).
- `compile_*` direct-call contract changed: previously it returned
  `Ok(None)` for an ability whose definition has no cast/attack event;
  now the caller (binding helper) owns that gate.

## 2026-12-14

### Agreed with the user
- Job P9-2b (plan P9): `match_cast_triggers` / `match_attack_triggers`
  reuse compiled trigger rules from a global memo instead of
  recompiling on every event; behaviour unchanged. Design as decided
  for this job: follow `holds_cache.rs`
  (`OnceLock<Mutex<..>>`), key = full `TriggeredAbility` value (no
  u64 hash — a collision would silently return another ability's
  rules), only `Ok` results cached, clear-at-4096 cap instead of an
  end-of-turn hook, debug-only recompile-and-compare on a hit,
  poisoned mutex falls back to compiling without the cache.

### Changed
- `perf(rule-engine): memoize compiled trigger rules`
  (this commit; hash in `report-P9-2b.md`):
  `legality::TRIGGER_RULES_CACHE`
  (`src/legality/trigger_rules_cache.rs:6`,
  `OnceLock<Mutex<TriggerRulesMap>>`, the map alias at
  `src/legality/__basic__/type_aliases.rs:8` — clippy
  `type_complexity`-forced) keyed by
  `legality::TriggerRulesKey { event: *Cast::ID / *Attack::ID, source,
  ability: TriggeredAbility (full value), ability_ordinal, binding }`
  (`src/legality/__basic__/structs.rs:25`, LELE020-forced placement as
  in P9-1/P9-2a). New delegate `DatalogLegality::trigger_rules_cache`
  (shell `src/legality/datalog_legality.rs:557`, body
  `mtds/datalog_legality/trigger_rules_cache.rs:11`) takes the key and
  the differing compile step as an `impl FnOnce` (the
  `pick_check_rules` shape), returns `CachedTriggerRules { rules:
  Arc<Option<Vec<Rule>>>, is_cache_hit, cache_size }`
  (`structs.rs:34`) so hit/miss and size are reported to the caller,
  not only logged. On a hit it clones the `Arc`, logs
  `verdigris::datalog::trigger_cache` (`?source, ordinal, hit, size`;
  body `:30`), and under `#[cfg(debug_assertions)]` recompiles and
  `debug_assert_eq!`s against the cached rules ("trigger rules cache
  stale for {source:?}#{ordinal}", `:23-29`). On a miss it compiles
  (errors propagate uncached), inserts, and logs the same fields
  (body `:60`); when the map exceeds 4096 entries it clears first and
  logs the clear (`:46-55`). A poisoned lock (`map_or` fallback at
  `:18` and `:45`) compiles without the cache and reports size 0 —
  no `unwrap`/`expect` in production code. Both matchers build the
  key per ability (binding helper still per-event) and extend the
  program with clones of the cached rules
  (`match_cast_triggers.rs:46`, `match_attack_triggers.rs:52`).
  Purity premise re-confirmed from the code before building on it:
  `compile_cast_trigger.rs:12` / `compile_attack_trigger.rs:12` take
  exactly `(source, ability, ability_ordinal, binding)`;
  `TriggeredAbility` derives `Eq+Hash`
  (`crates/vocabulary/src/terms/triggered_ability.rs:8`).
  Gates: `just tp verdigris-rule-engine trigger_rules_cache` (1 new
  `test_usage`: first prowess key misses, same key hits with size
  unchanged and equal rules, exalted-ability key misses and grows
  the cache by one — `trigger_rules_cache.rs:96`),
  `just tp verdigris-rule-engine prowess` (2), `... exalted` (3),
  `just check-crate verdigris-rule-engine` (clippy + lint clean,
  banner's 8 relaxes unchanged), `just test` (2169 passed =
  2168 + the new test; 36 skipped). Release
  `measure_trigger_match_rust_vs_datalog` (n=1000): prowess
  81.0 -> 81.5 µs, exalted 94.8 -> 94.1 µs vs P9-1 — no detectable
  change. Trace evidence the cache hits in that loop:
  2004 lookups, 2 misses (first call per case), 2002 hits. The
  measure test's `projection` column still times the full
  `project_facts`, so its `compile_evaluate` residual is negative
  and meaningless since P9-1; the datalog column is the matcher
  end-to-end either way.

### Touched outside the home area
- Nothing outside `src/legality/` + `mtds/datalog_legality/` +
  this note. Inside those folders but beyond the brief's literal
  enumeration, lint/clippy-forced (same pattern as P9-1/P9-2a):
  `src/legality/__basic__/structs.rs` (`TriggerRulesKey`,
  `CachedTriggerRules`; LELE020) and new
  `src/legality/__basic__/type_aliases.rs` (`TriggerRulesMap`;
  LELE020 sent the alias there, clippy `type_complexity` required
  it), `src/legality/__basic__/mod.rs` (one `pub mod` line),
  `mtds/datalog_legality/mod.rs` (delegate registration). 10 code
  files + this note. No vocabulary, frogmyr or config change;
  `lele.toml` untouched.

### Heads-up for other branches
- P9-4's timings will show ~no compile saving to attribute:
  after P9-1 the remaining ~81-95 µs is selective projection
  (`entity_facts` + `history_facts` via burial `card_type`),
  canonical+evaluate, source enumeration/`characteristics`, and
  now per-call ability clone+hash for the key plus a rules clone
  into the program. Compiling was already ≲ run noise at this
  scale (cache proven hot: 2002/2004 hits in the measure loop).
- The global cache is process-wide (like `HOLDS_CACHE`): keys are
  pure-function inputs, so a key collision across two `App`s in
  one process can only return identical rules (the debug
  recompile-assert guards exactly this); the 4096-clear bounds
  growth across games/tests. `is_definition_waived` stays in the
  key via `TriggerBinding`, so waiver changes still miss.

## 2026-12-14

### Agreed with the user
- Job P9-4: per-phase timings (`compile_us`/`project_us`/`eval_us`/`extract_us`) on the
  `verdigris::603.2/datalog` trace, only when TRACE is enabled for that target. Measure only.

### Changed
- `test(rule-engine): datalog trigger matching phase timings` (this commit; `report-P9-4.md`):
  release eval dominates — prowess 81.1µs (compile 12.2, project 8.1, eval 58.6, extract 0.1),
  exalted 96.0µs (12.8, 8.4, 72.3, 0.1) vs rust 1.9/3.1µs; `just test` 2169 passed (44.969s).

### Heads-up for other branches
- Clock is `bevy::platform::time::Instant`: literal `std::time` trips LELE033 (headless boundary).
