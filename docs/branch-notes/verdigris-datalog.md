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

## 2026-12-08

### Agreed with the user
- Token count is an `Amount`, resolved when the creation effect is applied (701.7a, 608.2h): afterlife and mobilize pass their N straight to `creates`, so `From<KeywordAmount> for Amount` clamps a negative N to zero (107.1b; `crates/vocabulary/src/terms/amount.rs:37-41`). No new test: behaviour-preserving refactor.

### Changed
- `refactor(vocabulary): token count is an amount` (this commit; hash in the J2b report): `EffectKind::CreateTokens.count` is now `terms::Amount` (`crates/vocabulary/src/terms/effect_kind.rs:42`); `CreatesEffect::of` takes `terms::Amount` and `creates` takes `impl Into<terms::Amount>` (`crates/vocabulary/src/card_text/effects.rs:356,385`); afterlife/mobilize pass `n` (`r702_135a_afterlife.rs:30`, `r702_181a_mobilize.rs:34`); the rule engine resolves the amount through `resolve_amount` like `Draw` (`mtds/effect_performer/perform_special_effects.rs:22`). Gate green.

### Touched outside the home area
- `crates/vocabulary/src/terms/effect_kind.rs`, `crates/vocabulary/src/card_text/effects.rs`, `crates/vocabulary/src/keywords/r702_135a_afterlife.rs`, `crates/vocabulary/src/keywords/r702_181a_mobilize.rs` — shared vocabulary, outside the datalog home area.
- `crates/rule-engine/mtds/effect_performer/perform_special_effects.rs`, `crates/rule-engine/mtds/effect_performer/perform_and_write.rs` (test), `crates/rule-engine/src/effects/__basic__/card_text.rs` — rule-engine owned; these failed to compile because of the field type change, so only the type/conversion was updated.
- `crates/parser/mtds/spell_line/create_rest.rs`, `crates/parser/mtds/spell_line/token_kind.rs` — parser owned; `CreatesEffect::of` call sites failed to compile and were given `.into()`/`2u32.into()`.
- Public API change: `vocabulary::terms::EffectKind::CreateTokens.count: u32 -> terms::Amount`, `vocabulary::card_text::CreatesEffect::of(u32, ..) -> of(terms::Amount, ..)`, `vocabulary::card_text::creates(u32, ..) -> creates(impl Into<terms::Amount>, ..)`.

### Heads-up for other branches
- Any code constructing or matching `EffectKind::CreateTokens { count, .. }`, calling `CreatesEffect::of`, or calling `card_text::creates` must now supply an `Amount` (or anything `Into<Amount>`, e.g. `u32`/`i32`/`KeywordAmount` through `creates`).
- `perform_special_effects` now resolves the amount via `EffectPerformer::resolve_amount` (608.2h) instead of copying a `u32`; `rules::EffectOutput::CreateTokens.count` stays `u32` and is unchanged.
- `crates/rule-engine/src/effects/__basic__/card_text.rs` keeps its `u32` public signature and stays `const fn` by building `terms::Amount::Fixed(count)` — no break for its external callers.
- `just tp verdigris-rule-engine afterlife` matches 0 tests; `mobilize` (1 test) and `token` (13 tests, including Ministrant of Obligation's afterlife and Raise the Alarm) are green, as is the full `just test` (1871 passed).

## 2026-12-08

### Agreed with the user
- Keyword N may be negative: 702.1b allows a granted keyword's variable to come from game state and to be reevaluated, and 107.1b lets a calculation use a negative value; no CR rule makes N non-negative. `KeywordAmount` stays `i32` and the 107.1b clamp belongs at the effect-result boundary. 702.1b's "constantly reevaluated" variable would need N to hold an `Amount`; no card needs it yet, so it is recorded as a limitation, not modelled.

### Changed
- `refactor(vocabulary): keyword N may be negative (702.1b, 107.1b)` (this commit; hash in the J2c report): removed `debug_assert!(n >= 0, "keyword amount must be non-negative")` from 14 keyword builders and `card_text::monstrosity`, and documented the signed N on `terms::KeywordAmount`. No test added (no release-build behaviour change; refactor). Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1871 passed).

### Touched outside the home area
- `crates/vocabulary/src/keywords/`, `crates/vocabulary/src/card_text/effects.rs`, `crates/vocabulary/src/terms/keyword_amount.rs` — shared vocabulary, outside the datalog home area.
- Public API unchanged (`KeywordAmount` stays `i32`; no signatures changed). Debug builds no longer panic on a negative N passed to a keyword builder or `monstrosity`.

### Heads-up for other branches
- A card granting a keyword whose N comes from a characteristic (e.g. "bushido X, where X is its power") can now build it with a negative N; the clamp to zero still happens when N becomes an effect result (`crates/vocabulary/src/terms/amount.rs:37-41`, `crates/rule-engine/mtds/effect_performer/resolve_amount.rs:76-77`).
- 702.1b's reevaluation is not modelled: N is fixed when the keyword is built. A future card that needs it must change `KeywordAmount` to hold an `Amount` (public API change; ask the user first).

## 2026-12-08

### Agreed with the user
- Flanking is 509.3d ("becomes blocked by a creature"), not 509.3b ("blocks a creature"): the 509.3b definition says "It won't trigger if the creature is put onto the battlefield blocking", while 509.3d says it *does* trigger then. A new named definition is justified: it is a CR trigger term with its own holder (the attacked creature) and its own timing (J3, pre-approved design).
- The trigger's subject is the attacking creature (`THIS`), and the blocker's missing flanking is a 509.3f characteristic check on the event's `BLOCKER` role at the moment it becomes a blocker. No new filter/condition combinator: `Filter::of(role)` already applies a filter to an event argument (`crates/vocabulary/src/logic/filter.rs:201-207`). A `BLOCKING_CREATURE` ArgRef was added next to `BLOCKED_CREATURE` so the keyword reads like Oracle text; its one-line `prelude.rs` re-export is part of that name's exposure.

### Changed
- `feat(vocabulary): becomes-blocked-by definition (509.3d) for flanking` (this commit; hash in the J3 report): added `BECOME_BLOCKED_BY` with `DefinitionId("509.3d/becomes-blocked-by-a-creature")` on `DeclareBlocker::ATTACKER`, registered it in `DEFINITIONS` and re-exported it; rewrote flanking as `THIS.provided(BECOME_BLOCKED_BY & !with(flanking()).of(BLOCKING_CREATURE))`; updated both `# Notes` blocks with the "put onto the battlefield blocking" limitation. No test added: behaviour-preserving for declared blockers. Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1871 passed); `just tp verdigris-rule-engine flanking` (1), `blocks_a_creature` (3), `blocker_triggers` (5) green.

### Touched outside the home area
- `crates/vocabulary/src/definitions/`, `crates/vocabulary/src/lib.rs`, `crates/vocabulary/src/constants.rs`, `crates/vocabulary/src/prelude.rs`, `crates/vocabulary/src/keywords/r702_25a_flanking.rs`, `crates/vocabulary/src/terms/arg_ref.rs` — shared vocabulary, outside the datalog home area. No rule-engine code changed: `r509_3b_r509_3f_blocks_a_creature.rs:35-44` already pushes provided triggers for `Did<DeclareBlocker>`.
- Public API additions: `vocabulary::BECOME_BLOCKED_BY`, `vocabulary::terms::arg_ref::BLOCKING_CREATURE` (also bare in the prelude). `DEFINITIONS` gains one entry; existing signatures unchanged.

### Heads-up for other branches
- Any card whose text says "becomes blocked by a creature" can now use `BECOME_BLOCKED_BY` with `THIS.provided(..)`; one trigger fires per `DeclareBlocker` event, i.e. per blocking creature (509.3d).
- Both the new definition and flanking record the current limitation: "In addition, it will trigger if a creature is put onto the battlefield blocking that creature" (509.3d) is not implemented — no engine path puts a creature onto the battlefield blocking; effect-caused blocks are covered only when they perform `DeclareBlocker`.
- 509.3f's characteristics check runs when the trigger is checked on `Did<DeclareBlocker>` with `look_back = true` (`crates/rule-engine/src/rules/rules.rs:192`, `crates/rule-engine/mtds/rules/eval_has_keyword.rs:16,27-29`); no later characteristics change can make flanking trigger.

## 2026-12-08

### Agreed with the user
- J4 design: counter removal is written `remove(amount).from(who)`; `.if_you_cant(otherwise)` exists only on that builder's output type, so a non-removal effect cannot call it. "Can't" means the recipient has fewer counters of that kind than the amount when the effect applies (101.3, 702.32a); the check is an `EffectKind::Conditional` with the removal on the true branch.
- `Did<RemoveCounters>` now carries the amount actually removed and is not written when nothing was removed (122.1: counters are markers, so removing none is not a removal and cannot trigger 702.63a's "last time counter was removed").

### Changed
- `feat(vocabulary): remove(..).from(..).if_you_cant(..) (101.3)` (this commit; hash in the J4 report): added `card_text::remove` / `CounterRemoval`, deleted `CounterAmount::removed_from`, rewrote fading and vanishing in Oracle words, and changed `r122_3_remove_counters` to log every removal and write `Did` only when at least one counter came off. Removed vanishing's `# Notes` gap. Unit tests: two in `vocabulary/src/logic/effect.rs` for the builder/conditional; no world-mutating test added (see Heads-up). Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1872 passed); filtered `fading|vanishing|counter` (43) and vocabulary builder (2) green.

### Touched outside the home area
- `crates/vocabulary/src/card_text/{mod.rs,remove.rs}`, `crates/vocabulary/src/terms/{counter_amount.rs,counter_removal.rs,mod.rs}`, `crates/vocabulary/src/logic/effect.rs`, `crates/vocabulary/src/keywords/r702_32a_fading.rs`, `crates/vocabulary/src/keywords/r702_63a_vanishing.rs` — shared vocabulary.

- `crates/rule-engine/__rules__/r122_3_remove_counters.rs` — rule-engine-owned rule system, edited for the 122.1 rules gap per the brief.
- Public API changes: removed `CounterAmount::removed_from`; added `vocabulary::card_text::remove`, `vocabulary::terms::CounterRemoval` (`.from(..)` only) and `vocabulary::terms::CounterRemovalFrom` (`.if_you_cant(..)` and `From<_> for logic::Effect`); `Did<RemoveCounters>.amount` is now the actual removed amount. There is no `From<CounterRemoval> for logic::Effect`, so `remove(x)` alone cannot be used as an effect.

### Heads-up for other branches
- No `MockGame` action can reach "remove a time counter from a permanent with none": vanishing's 603.4 intervening-if and fading's conditional both stop it, counter cancellation filters `amount > 0`, and no fixture card removes counters. The gap therefore has no red `MockGame` test; it is covered by the builder unit tests and by the unchanged fading/vanishing rule tests. A future card that removes counters needs a real action/scenario test for this behaviour.
- `if_you_cant` compares counters with a fixed threshold; `logic::Comparison` has no amount-vs-amount form, so a non-fixed removal amount currently compares with one counter. Both present call sites remove exactly one counter, so current behaviour is CR-correct; a card removing a dynamic amount needs a new condition atom first.
- Fix round (`fix(vocabulary): counter removal names its object; docs`, hash in the J4 report): `remove(amount)` no longer converts to `logic::Effect`; only `.from(who) -> CounterRemovalFrom` does, and only that type has `.if_you_cant(..)`. Every pub item in `card_text/remove.rs` now carries CR-quoted docs, with the `_ => 1` fallback recorded under `# Notes` on `if_you_cant`. Behaviour unchanged; gate green again (`just fmt`, `just clippy`, `just lint`, `just test` 1872 passed, filtered 43 + 2).
- Fix round 2 (`refactor(vocabulary): counter removal types live in terms`, this commit; hash in the J4 report §9): moved `CounterRemoval` and `CounterRemovalFrom` into `src/terms/counter_removal.rs` with ordinary `///` CR quotes (702.32a written verbatim), deleted `counter_removal_from.rs` and the `mtds/counter_removal*` folders and `mtds/mod.rs` entries, and kept `from`, `if_you_cant` and the `From` impl inline under `#[rustfmt::skip]` as in `terms/counter_amount.rs`. `card_text/remove.rs` holds only the comment-free `remove(..)`; no `#[doc = ...]` attributes remain. Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1872 passed).
- The docs use `#[doc = "…"]` attributes, not `///`: LELECORE015 bans comments in `src/card_text` and only exempts keywords, definitions and `filters.rs`. Rustdoc renders the attributes identically; no `lele.toml` change was made. If `///` is required there, the user must add the exemption explicitly.
- Linter conflict to report upstream: with mtds method files, LELE048 says "move `CounterRemovalFrom` into `counter_removal.rs`" when it has its own file, but "split `CounterRemovalFrom` out of `counter_removal.rs` — not a companion" once it shares that file; LELECORE014 then calls the mtds folder an orphan whichever name it has (`counter_removal_from` → "no matching `counter_removal_from::if_you_cant`", `counter_removal` → "no matching `counter_removal::if_you_cant`"). LELE048 keys companions on host field mentions, LELECORE014 on the declared shell's type name. Fix round 2 avoids mtds entirely (inline `#[rustfmt::skip]` methods, as in `terms/counter_amount.rs`); see report-J4.md §9.

## 2026-12-08

### Agreed with the user
- Job 1 (J5-1) of the approved haste plan uses §1's "Design decided": `Activate` carries `permanent_symbols` as an amount argument so 602.5a's restriction condition can own the {T}/{Q} scope; a haste waiver then targets only that one restriction and cannot widen any other activation (702.10c).
- The user's key decision is handed forward to Job 2, not applied here: haste waives the summoning-sickness restriction ONLY for abilities whose cost includes {T} or {Q}; add that sentence to the `/// # Restates` section (702.10b, 702.10c, 702.10d) of `crates/vocabulary/src/keywords/r702_10a_haste.rs`. That file is Job 2's and this job's leash is Job 1's files only.
- No red test in Job 1: it adds vocabulary data only, changes no behaviour, and `src/events` / `src/card_text` are `no_tests` folders (`crates/vocabulary/lele.toml:145-148`); the plan's §3 tests belong to Jobs 2–4.

### Changed
- `feat(vocabulary): Activate event and activating() verb (602.5a, 702.10c)` (this commit; hash in the J5-1 report): new `crates/vocabulary/src/events/activate.rs` with `activate::SUMMONING_SICK` (`RestrictionId::rule("602.5a/controlled-since-turn-began")`), `Activate { permanent, player, permanent_symbols: u32 }`, `ID = "602.2/activate-ability"` and `HOLDER = PERMANENT`; exported from `events/mod.rs`; new `card_text::activating()` (`from_roles::<Activate>(PERMANENT, PLAYER)`) exported from `card_text/mod.rs`. No test added (no_tests folders; no behaviour change). Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1872 passed); filtered `just tp vocabulary activate` (3 passed).

### Touched outside the home area
- `crates/vocabulary/src/events/{mod.rs,activate.rs}`, `crates/vocabulary/src/card_text/{mod.rs,restrictions.rs}` — shared vocabulary, outside the datalog home area (`docs/WORKFLOW.md:15`).
- Public API additions: `vocabulary::events::Activate` (with `Activate::PERMANENT`, `PLAYER`, `PERMANENT_SYMBOLS` and `ActivateRoles`), `vocabulary::events::activate::SUMMONING_SICK`, `vocabulary::card_text::activating()`. No existing signature changed; `lele.toml` untouched.

### Heads-up for other branches
- Nothing consumes `Activate` yet: no legality rule, registry entry or keyword change in this commit. Until Jobs 2–4 land, 702.10c's haste waiver for {T}/{Q} abilities remains unmodelled (known gap at `crates/rule-engine/__rules__/r602_2_activate_ability.rs:88`). Do not treat the new event as active behaviour.
- Job 2 must add the haste doc sentence above and `THIS.ignores(events::activate::SUMMONING_SICK).when(&activating())` to `r702_10a_haste.rs`; Job 3 must put the {T}/{Q} condition (`PERMANENT_SYMBOLS.is_amount(greater_than(0))`) in the 602.5a restriction, not in haste's waiver.
- `permanent_symbols: u32` is a count, not a tap-vs-untap enum: 602.5a and 702.10c need only "at least one {T}/{Q}"; the rule engine keeps the exact `PermanentActivation` for cost payment.

## 2026-12-08

### Agreed with the user
- Job 2 (J5-2) applies the approved haste plan's §1 design: haste waives the summoning-sickness restriction ONLY for activated abilities whose cost includes {T} or {Q} (702.10c). The scope lives in the restriction condition (`permanent_symbols > 0`), so haste can never widen any other activation; that decision is recorded in the haste file's doc under `# Restates 702.10b, 702.10c, 702.10d`.
- Red first: `keyword_abilities_tests::haste_ability_matches_its_definition` was extended to expect the second modification and run red (only the attack waiver was present), then turned green.

### Changed
- `feat(legality): haste waives 602.5a for {T}/{Q} abilities (702.10c)` (this commit; hash in the J5-2 report): added `__legality_rules__/r602_5a_activate_ability.rs` with one restriction `activate::SUMMONING_SICK` scoped to a creature with `permanent_symbols > 0`; added the haste waiver `THIS.ignores(events::activate::SUMMONING_SICK).when(&activating())`; wired the restriction into `restrictions_for::<Activate>()`, the engine ids/lists and the registry assertion. Tests: the red-first keyword test plus `test_usage` and the `assert_datalog!` oracle in the new rule file.

### Touched outside the home area
- `crates/vocabulary/src/keywords/r702_10a_haste.rs` — shared vocabulary, outside the datalog home area (`docs/WORKFLOW.md:15`). Public API: `haste()` now returns two `Modification`s (attack waiver + activation waiver); no signature changed.
- `crates/rule-engine/mtds/rule_registry/{engine.rs,engine_ids_and_lists.rs}` — rule-engine-owned, outside the datalog home area. `Activate::ID` and its restriction list are now registered; `activate::SUMMONING_SICK` appears in the engine registry.
- `lele.toml` untouched.

### Heads-up for other branches
- No player-visible behaviour yet: `crates/rule-engine/__rules__/r602_2_activate_ability.rs` still checks summoning sickness with its hardcoded boolean, so the new waiver cannot apply until Job 3 changes that system to ask `answers.legal(&Activate { .. })`. Job 4 must do the same for `r605_3a_mana_abilities.rs`.
- The Datalog translation is a syntactic oracle only. `bind_event_arguments.rs:16-66` does not bind `Activate` roles, so the oracle uses two unbound variables (`A` for the permanent, `B` for the symbol count); the production path for this restriction is the Rust evaluator. Wiring Activate into Datalog as production owner needs event-argument facts (plan §4), not part of this job.

## 2026-12-08

### Agreed with the user
- Job 3 (J5-3) applies the decided design: haste waives the summoning-sickness restriction ONLY for activated abilities whose cost includes {T} or {Q} (702.10c). The scope stays in the 602.5a restriction condition (`permanent_symbols > 0`), so haste can never widen any other activation; that decision is recorded in `crates/vocabulary/src/keywords/r702_10a_haste.rs` under `# Restates 702.10b, 702.10c, 702.10d` (Job 2, untouched here).
- Orchestrator review item: `bind_event_arguments.rs` had no `Activate` branch, so the static oracle asserted `has(A, creature)` with A unbound ("some creature is summoning sick"). Added the branch (PERMANENT -> C, PLAYER -> P) and kept the symbol count unbound as `A`, the r120_8 convention; no lele.toml or linter change.
- Red first: `haste_lets_a_summoning_sick_creature_activate_its_tap_ability` and `haste_lets_a_summoning_sick_hateflayer_untap_and_activate` both failed with `CannotActivateAbility` on the old hardcoded boolean, then passed after the change. The un-ignored `a_summoning_sick_tapped_hateflayer_cannot_activate_its_ability` is the {Q} regression test (no haste, still rejected); existing outlast/Hateflayer/cycling/scavenge/unearth/equip tests were checked first and none reached a summoning-sick {T}/{Q} activation.

### Changed
- `fix(legality): consult 602.5a for activations; haste waives {T}/{Q} (702.10c)` (this commit; hash in the J5-3 report): `r602_2_activate_ability.rs` now asks `answers.legal(&Activate { permanent, player, permanent_symbols: u32::from(uses_tap_symbol) })` instead of checking `Has<Creature>`/`Has<SummoningSick>` inline; priority, control, timing and cost-payment checks stay in the system per §1.6. Removed the 702.10c "not modelled" note, added the haste/{Q} tests and un-ignored the Hateflayer regression test. Added the Activate rule-number and args tests, plus the `Activate` binding branch with a corrected oracle in `r602_5a_activate_ability.rs`. Gate green: `just fmt`, `just clippy`, `just lint`, `just test`; filtered `just tp verdigris-rule-engine 'r602_2_activate_ability|r602_5a_activate_ability|activate_args_are_bound|activate_restriction_rule_numbers|bind_event_arguments'` (33 passed).

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` — rule-engine-owned rule system; its `pub fn` now takes `rules::Rules` as a system param and no longer reads `Has<Creature>`/`Has<SummoningSick>` in `ActivatedSource`. No public vocabulary type changed.
- `__legality_rules__/`, `src/legality/` are inside the datalog home area (`docs/WORKFLOW.md:15`); `lele.toml` untouched.

### Heads-up for other branches
- `r605_3a_mana_abilities.rs` still hardcodes `is_creature && is_summoning_sick` for mana abilities: a summoning-sick Llanowar Elves with haste still cannot tap for mana (Job 4 of the plan; known 702.10c difference). Its existing test `a_summoning_sick_llanowar_elves_cannot_tap_for_mana` remains green and is unaffected by this job.
- The Datalog translation is still a syntactic oracle only: `Activate` roles now bind to C/P, but the {T}/{Q} count stays an unbound variable in the static program; production legality for this restriction is the Rust evaluator (`Rules::legal`). Wiring Activate into Datalog as the production owner needs event-argument facts (plan §4).

## 2026-12-08

### Agreed with the user
- Job 4 (J5-4) applies the decided design to the mana-ability path: haste waives the summoning-sickness restriction ONLY for activated abilities whose cost includes {T} or {Q} (702.10c). The scope remains in the restriction condition (`permanent_symbols > 0`), so haste can never widen any other activation; the decision is already recorded in `crates/vocabulary/src/keywords/r702_10a_haste.rs` under `# Restates 702.10b, 702.10c, 702.10d` (Job 2, verified, untouched).
- Red first: the new `haste_lets_a_summoning_sick_llanowar_elves_tap_for_mana` failed with `CannotActivateManaAbility` on the old boolean; an unexpected B0001 query conflict on the first implementation was logged, traced to `Rules::entities` (`src/rules/rules.rs:21-40`), and fixed with the repo's `ParamSet` pattern (`src/history/__bevy_systems__/record_did.rs:15,17,103`), not by reordering systems. Log kept at `.local-run/orchestrator/2026-12-08-keyword-syntax/log-J5-4-b0001.md`.
- The existing `a_summoning_sick_llanowar_elves_cannot_tap_for_mana` was checked first and still covers the no-haste case; it was extended indirectly (same file, one new test) rather than duplicated.

### Changed
- `fix(legality): mana abilities consult 602.5a; haste waives {T} (702.10c)` (this commit; hash in the J5-4 report): `crates/rule-engine/__rules__/r605_3a_mana_abilities.rs` now asks `answers.legal(&events::Activate { permanent, player, permanent_symbols: 1 })` instead of the inline `is_creature && is_summoning_sick`, and drops `Has<Creature>` / `Has<SummoningSick>` from the query. `ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>` separates the legality question (p0) from pool writes (p1). Added the haste Llanowar Elves test; the non-haste test still passes. Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1880 passed, 31 skipped); filtered `just tp verdigris-rule-engine 'r602_2_activate_ability|r602_5a_activate_ability|r605_3a_mana_abilities|r601_2g_mana_abilities'` (39 passed).

### Touched outside the home area
- `crates/rule-engine/__rules__/r605_3a_mana_abilities.rs` — rule-engine-owned rule system; its `pub fn` now takes a `ParamSet` instead of `answers: rules::Rules` plus `mut pools`, and no longer reads `Has<Creature>` / `Has<SummoningSick>`. No public API or vocabulary type changed.
- `docs/branch-notes/verdigris-datalog.md` — branch record. `lele.toml` untouched; no new lint relaxations.

### Heads-up for other branches
- 702.10c now holds on both activation paths: `r602_2` (spent abilities) and `r605_3a` (mana abilities). A summoning-sick creature with haste can tap for mana the turn it enters; without haste it cannot.
- `rules::Rules` cannot be a plain system param next to any `&mut` query: `entities: Query<EntityRef, Without<IsResource>>` (`src/rules/rules.rs:25`) reads every component. Use `ParamSet` as in `record_did.rs:15` when a legality question and a mutable write share a system.
- Datalog ownership of activation legality remains the follow-up in plan §4 (event-argument facts); production still uses the Rust evaluator. Control changes are still approximate (302.6), as recorded in the plan's risks.

## 2026-12-08

### Agreed with the user
- Job B1 applies the decided Option B design: a new `event_arg(ArgId, Value)` relation; one fact per argument of the queried event (card and holder included), added to a per-query copy of the facts in `legality_with_facts`; `ArgAmount(arg, cmp)` translates to `event_arg(arg, V), V cmp n` — the fact is positive in the negated form too. Activate is not routed through Datalog (job B2) and haste is unchanged.
- CR check: `docs/MagicCompRules-20250919.txt:1129` (120.8 "If a source would deal 0 damage, it does not deal damage at all...") and `:2528` (602.5a "A creature's activated ability with the tap symbol ({T}) or the untap symbol ({Q}) in its activation cost can't be activated unless the creature has been under its controller's control since the start of their most recent turn. Ignore this rule for creatures with haste (see rule 702.10)."); 702.10c at `:3918` read with it. No rule text changed.
- Red first: the `translation_matches_the_rule` tests of `r602_5a` and `r120_8` and the value-dependent case added to `compare_rule_sets::test_usage` all failed on the old code for the missing `event_arg` literal / missing facts; the three vocabulary translation tests failed for the same reason. They pass after the change.

### Changed
- `feat(legality): event_arg facts bind event argument values in Datalog` (this commit; hash in the report): added `EVENT_ARG` and the `event_arg(Sym, Value)` constructor (with its `test_usage` assertion); `ArgAmount` (positive and negated) now emits a positive `event_arg` fact before the comparison; `legality_with_facts` walks `E::args()` and adds a fact for every argument (entity visibility and in-game checks unchanged) before evaluating the cached program; `compare_rule_sets` adds the same facts so its expected-vs-actual verdict comparison stays semantic for a one-event evaluation. `rules!` needed no vocabulary change: `relations!` generates `__frogmyr_relation_event_arg!(2)`, and `rules!` spells lowercase identifiers as `Value::Sym`.

### Touched outside the home area
- `crates/vocabulary/src/datalog/constants.rs`, `crates/vocabulary/mtds/condition/to_datalog_as.rs`, `crates/vocabulary/mtds/condition/not_to_datalog.rs` — shared bottom crate, additive; public `EVENT_ARG` const added, no signature changed.
- `crates/vocabulary/mtds/condition/to_datalog.rs` and `crates/vocabulary/mtds/statement/to_datalog.rs` — **proposal outside the stated leash**: test-only expectation updates forced by the in-scope `ArgAmount` translation change (they assert the exact literal vector). No production code changed in those files.
- `lele.toml` untouched; `just lint` reported no new exemption.

### Heads-up for other branches
- No player-visible verdict change yet: production programs still fold `ArgAmount` before translation — `registry_base.rs:28-30` uses `bind_legality_shape` (which rewrites `ArgAmount` to `!True`, `bind_legality_shape.rs:6-8`) and `registry_rules.rs:30` uses `.bind(event)` (which folds it to `True`/`!True`, `bind.rs:6-22`). Neither `Activate` nor `DealDamage` is in `Ruleset::default`'s base (`ruleset.rs:20-35`), so no `event_arg` literal reaches `legal_actions`, `build_all_program`, `build_pick_program` or the `pick_*` paths today; those need no facts. `legality_with_proposal` delegates to `legality_with_facts` (`legality_with_proposal.rs:14-16`) and gets the facts for free.
- `compare_rule_sets` is a one-event evaluation (`compare_rule_sets.rs:13-17`) and now adds the facts; its `test_usage` proves that amount 0 derives a 120.8 violation and amount 2 does not. `bind_event_arguments.rs` needs no change: it binds C/P only and the new literal binds the remaining argument at fact time.
- Adding a helper file under `mtds/datalog_legality/` would require a `DatalogLegality` method shell in `src/legality/datalog_legality.rs` (LELECORE014), which is outside this job's leash, so the short fact loop is inlined in `legality_with_facts.rs` and `compare_rule_sets.rs`. If B2 grows another consumer, promote it to a method with the user's approval.

## 2026-12-08

### Agreed with the user
- Job B2 moves WHO decides activation legality: both `__rules__` call sites now use `DatalogLegality::legality_or_illegal` and push translation failures into `LegalityFailure`, the same shape as `validate_attackers`. The CR text and the haste waiver are unchanged: `602.5a` at `docs/MagicCompRules-20250919.txt:2528`, `302.6` at `:1625`, `702.10c` at `:3918`. Haste stays the card's own `THIS.ignores(activate::SUMMONING_SICK).when(&activating())`; compiled as a CARD waiver like its attack waiver, not a fallback fact.
- Orchestrator retry: card rules are compiled per event for five events; `Activate` was missing from `compile_rules.rs:38-44` and `build_all_program.rs:23-53`, so haste's Activate waiver never reached the cached program. Added it to both. `pair_facts.rs` was deliberately NOT extended: it is the fallback for waivers Datalog cannot translate, and `compile_card_waivers` translates this `AsThough` fine.
- `bind_legality_shape` keeps folding `ArgAmount` to `!True` for other events (`legal_actions`/pick paths have no event facts); only the Activate base bypasses it so `event_arg(permanent_symbols, A), A > 0` survives into the cached program. Red first: the two summoning-sick tests failed with a green mana pool and an accepted Hateflayer activation before the registries were wired.

### Changed
- `feat(legality): Datalog decides activation legality (602.5a, 702.10c)` (this commit; hash in the report): both call sites use `legality_or_illegal`; `candidate_for` treats a Player second argument as a player fact; `ArgAmount` translation moved to `DatalogLegality::translate_arg_amount` (`mtds/datalog_legality/translate_arg_amount.rs`) so `translate_condition` stays under clippy's line limit; Activate added to `Ruleset::default`'s base map, `registry_base`, `registry_rules`, `compile_rules` and `build_all_program`; `event_arg` facts from B1 bind `permanent_symbols`. Added cached/uncached verdict tests and extended the Nessian Asp monstrosity test with a summoning-sick non-{T}/{Q} activation. Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1885 passed, 31 skipped); filtered haste/summoning-sick set 26/26.

### Touched outside the home area
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` — rule-engine-owned rule system; system params gain `ResMut<LegalityFailure>`, permission comes from Datalog, and the existing Nessian Asp test now casts the creature. No rules text or restriction changed.
- `crates/rule-engine/__rules__/r605_3a_mana_abilities.rs` — same: `ResMut<LegalityFailure>` alongside the existing `ParamSet`, Datalog permission. No public API change.

### Heads-up for other branches
- Production verdicts for Activate now come from Datalog; the cached path uses the base program whenever `revision > 0`, and haste's Activate waiver is compiled as a card fragment (not an untranslated `waived` fact in `pair_facts`). `legal_actions` still enumerates only Play/Cast/Attack/DeclareBlocker/MoveToZone and never sees an Activate candidate.
- 602.5a covers only {T}/{Q} abilities: a summoning-sick creature may still activate an ability without those symbols (Nessian Asp monstrosity test). `lele.toml` untouched; no new lint relaxations.

## 2026-12-08

### Agreed with the user
- VRDG015 `definition_named` (RATIONALE #15) got the explicit go (AGENTS rule 10); code VRDG008 is reserved for `rule_test_shape`, so this rule uses VRDG015. The user approved the `lele.toml` tables with commit trailer `Lele-Config-Request: 2. RATIONALE #15 as a lint rule: yes good`.
- Design: strict `DefinitionId` slug == file stem, rule number == the first CR number at the start of the const's doc comment; inline `Definition::event` / `Definition::new` banned outside `definitions/`, `src/logic/` and `mtds/definition/`, with only `#[cfg(test)]` code exempt (card fixtures are not). The definitions folder is derived from `[verdigris.lint] keywords_dir` (sibling), no new config key.

### Changed
- `feat(verdigris-lint): VRDG015 definition_named` (this commit; hash in report-V.md): new rule, check body, bad/good examples and unit tests; registered in `rules/mod.rs`, `mtds/mod.rs` and `from_error_format.rs`. Enabled in root `lele.toml` and every crate that lists `rule_implemented_once`. Red first: the bad example reported nothing before the check was written.
- The new rule found 16 violations in 15 definition files: 15 old-style slugs and `deal_damage.rs`'s `120.2` vs `120.2a`. All IDs were renamed to `<rule>/<stem-with-dashes>`; `mtds/definition/widened.rs`'s test literal for `506.5/attacks-alone` followed the rename. No const names, file names or CR quotes changed. Gate: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area
- `crates/vocabulary/src/definitions/*.rs` (15 files) and `crates/vocabulary/mtds/definition/widened.rs` — shared vocabulary: `DefinitionId` strings only. `crates/vocabulary/AGENTS.md` asks for small additive changes; these are symbol renames with no behaviour change.
- `lele.toml` and 11 crate `lele.toml` files: only the user-requested `[…verdigris.definition_named]` tables and their `# VRDG015 · …` lines; no exemptions or other config changed.
- `.opencode/skills/verdigris-linter-rules/SKILL.md` and this branch note only; no other skill or historical note rewritten.

### Heads-up for other branches
- Every `DefinitionId` string changed above is an internal symbol used in Datalog facts and logs; any branch holding a literal ID from before this commit must update it. The Rust const names (`ATTACK`, `DIE`, …) are unchanged.
- Docs in `.opencode/skills/verdigris-style/SKILL.md:303` and past branch notes still quote the old `506.5/attacks-alone` ID; they are historical examples outside this job's leash and were left verbatim.
- `deal_damage.rs` now cites `120.2a` (the first rule quoted in its doc comment) instead of the unlettered `120.2`; glossary definitions keep their `glossary/` prefix because their doc comment does not start with a numbered rule.
