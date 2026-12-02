## 2026-11-30

### Job N — dead fallback cleanup (TOMORROW.md step 2)

- Removed the dead post-check in `pick_check_rules.rs`: after `card_restriction_rules(...)?`
  every `Restrict` change in the same `holder_changes` set has a matching `violates` rule
  (`card_restriction_rules.rs:21-27` loop over the identical pure query, one push per change at
  `:63-74`), or the `?` already returned `Err` — so the `Untranslatable` branch could never fire.
  `written` stays for the cross-target dedup. `Term`/`Value` imports went with the check.
- Kept `untranslated_waiver` (all 4 call sites in `pair_facts_for.rs:31,56` and
  `pick_candidate_facts.rs:55,82`): both callers are infallible facts builders
  (`project_facts` returns `Facts`; `pick_candidate_facts` returns `()` and runs at
  `pick_candidates.rs:22` before `build_pick_program(...)?` at `:23`), so no translation error
  precedes them on those routes; and its `test_usage` (`untranslated_waiver.rs:79-86`) asserts
  `true` on a reachable game, refuting "always false". `waiver_rules.rs:22-50` also skips
  (`continue`) waivers its event-arg enumeration cannot resolve, which the fallback's direct
  `holder_changes(Target::Restriction(id))` scan still sees.
- Kept the `ADDED` fallback in `pair_facts_for.rs:76-98`: same facts-route reasoning (no `Result`,
  no earlier error); unreachability is not proven.
- Gates: `just fmt` + `just check-crate verdigris-rule-engine` + `just clippy` + `just lint` +
  `just test` green (1309 passed, 9 skipped; `compile_card::test_usage` slow at ~1069s,
  pre-existing).

### Agreed with the user

- `Restriction`/`Condition` is the only legality syntax.
- `__legality_rules__` files return `Vec<Restriction>`.
- `rules!` stays as the translator target and the test oracle (`compare_rule_sets`).
- Translation failures are errors, never silently skipped.
- `vocabulary` is syntax only; CR restriction bodies move to rule-engine (`restrictions_for::<E>()`).
- The CR mismatches — 508.1a/509.1a control, 508.1a haste, and OWNS — are fixed after the migration,
  one red-first job each.
- Path ownership is lifted; any branch may edit any path.

### Changed

- `25e1befd` — translation failures in card restrictions and waivers now return errors instead of
  being skipped; the controller subject translates through a join (`translatable_restriction.rs`,
  `translate_controller_subject.rs`).
- `de54d41f` — added the `compare_rule_sets` helper and `verdict_difference` to compare verdicts
  derived from two rule sets.
- `d12f8d9e` — fixed the comparison to keep relation and tuple, not just the tuple.
- `75550ce3` — first migrated rule: 508.1a attack restrictions are `Restriction`s translated to
  Datalog via `restrictions_for::<E>()`; the old `rules!` body stays as the `expected()` test oracle.
- (pending) — `program_for_all` remaps each event's base rules with `remap_fragment_rules` from a
  running offset, so every translated base owns its own `holds_N` range; card fragments chain after.
- (pending) — `holds_N` relation names are interned on demand (`holds_name`/`holds_index`, cache in
  `holds_cache.rs`), so the 64-name table and `TooManyConditions` are gone; `program_for`/`program_for_all`
  return `Program` directly and `pick_check_rules` reports a missing rule as `Untranslatable`.
- 305.1–305.3 play restrictions are `Restriction`s translated to Datalog: `restrictions_for::<Play>()`
  returns 305.1 + 305.3 + 305.2 in vocabulary order, `registry_base`/`registry_rules` translate them
  instead of extending the hand-written files, and each file keeps its old `rules![...]` body as an
  `expected()` test oracle compared with `compare_rule_sets`.
- 601.2a cast restrictions are `Restriction`s translated to Datalog: `restrictions_for::<Cast>()`
  returns the 5 vocabulary restrictions (TIMING is one compound restriction where the hand-written
  file had three violates rules), `registry_base`/`registry_rules` translate them instead of
  extending the hand-written file, and the old `rules![...]` body stays as the `expected()` test
  oracle proved equivalent by 11 tests in the file's own test module.
- 509.1a block restrictions are `Restriction`s translated to Datalog:
  `restrictions_for::<DeclareBlocker>()` returns the 3 vocabulary restrictions,
  `registry_base`/`registry_rules` translate them instead of extending the hand-written file,
  and the old `rules![...]` body stays as the `expected()` test oracle proved equivalent by 5
  tests in the file's own test module (tapped, non-creature, off-battlefield, UNTAPPED waiver,
  flying BLOCKERS combining). `BecomeTarget`/`Discard` stay hand-written `rules!` (candidate-only,
  documented in each file).
- `compare_rule_sets` keeps caller holds apart from its own: the shared waiver + card-restriction
  rules and each caller rule set are combined with the caller side remapped by
  `Ruleset::remap_fragment_rules` at the shared `next_hold` offset, so a caller `holds_0` can no
  longer merge with the shared `holds_0` and suppress card verdicts on one side only. The
  509.1a flying-BLOCKERS test asserts `compare_rule_sets(expected(), translated)` again, and the
  oracle's tests gain a both-sides-start-at-`holds_0` DeclareBlocker case.
- All production readers of `Event::restrictions()` now read
  `legality::DatalogLegality::restrictions_for::<E>()`: `legality`, `candidate_restriction_ids`,
  `pair_facts_for`, `compile_card_waivers`, `pick_candidate_facts`, `compare_rule_sets`,
  `registry_rules` (non-migrated arm), `illegal_reasons`, `rule_registry::engine` (34 concrete +
  4 fakes), and the `rule_registry` CR-number test (repoint only).
- 120.8/701.21a/103.6 restrictions live in rule-engine (`r120_8_deal_damage`,
  `r701_21a_sacrifice`, `r103_6_opening_hand_action`): `restrictions_for` gains DealDamage,
  Sacrifice and `Hooked<OpeningHandAction>` arms, new `hook_restrictions_for::<E: HookEvent>()`
  serves `OpeningHandAction` (also repointed in `rule_registry::engine`), and the three
  `translatable_restriction` tests read through the lookups asserting lookup == vocabulary copy.
- `Event::restrictions()` / `HookEvent::restrictions()` are gone, with every vocabulary body,
  shell and forwarder: the default methods in `__traits__/event.rs` and `__traits__/hook_event.rs`,
  the `Hooked<E>` forwarder, the `#[atomic_delegate]` shells in the 8 `__events__` files, the
  inline `Sacrifice` body, and the 7 `__methods__/` body dirs (attack, play, cast,
  declare_blocker, deal_damage, assign_combat_damage, opening_hand_action). `restrictions_for`
  falls back to an empty vec for events without CR restrictions (verified: Attack, Play, Cast,
  DeclareBlocker, DealDamage, Sacrifice, AssignCombatDamage and Hooked OpeningHandAction all had
  arms before deletion). Fake restrictions moved into `restrictions_for` as
  `#[cfg(any(test, feature = "testing"))]` arms for the TestRule/AbsoluteRule/RestrictedRule IDs
  (TestStep is empty by default); `__methods__/{test_rule,absolute_rule}` deleted. Vocabulary tests
  that asserted bodies now assert IDs/args only; the rule-number tests iterate the literal
  `RestrictionId` consts; the declare-rules uniqueness test lists the literal Attack/DeclareBlocker
  ids. Rule-engine tests that compared lookup == vocabulary copy now pin literal expected values.

### Touched outside the home area

- `75550ce3` changed `crates/rule-engine/__methods__/ruleset/{base_rules,program_for,program_for_all}.rs`
  to source base rules from `restrictions_for::<E>()`; the attack migration needed it.
- This change deletes vocabulary bodies/shells/traits in `crates/vocabulary/{__events__/**,
  __methods__/{attack,play,cast,declare_blocker,deal_damage,assign_combat_damage,opening_hand_action}/**,
  __methods__/mod.rs, src/rules/{__traits__/{event,hook_event}.rs,hooked.rs}}` and rewrites the
  `test_usage`/rule-number tests in the 8 `__events__` files plus every other event test that
  asserted `restrictions()`: `ability_context, add_phase, add_turn, become_target,
  begin_the_game_on_the_battlefield, counter, create, declare_attackers, declare_blockers,
  destroy, discard, draw, draw_from_empty_library, enter_the_battlefield, exile, gain_life,
  join_combat_damage_step, lose_game, lose_life, lose_unspent_mana, mill, put_counters,
  put_into_graveyard, regenerate, regeneration_applied, remove_counters, tap, untap, win_game`.
  `RestrictionId` consts and all syntax types are untouched.

### Heads-up for other branches

- `Event::restrictions()` / `HookEvent::restrictions()` are gone — use
  `legality::DatalogLegality::restrictions_for` / `hook_restrictions_for`.
- `lele.toml` `methods_layout` exemptions at `lele.toml:143-173` now name deleted dirs
  (`crates/vocabulary/__methods__/{assign_combat_damage,attack,cast,deal_damage,
  declare_blocker,opening_hand_action,play}`); the file was NOT edited (locked config) —
  user decision needed on whether to drop them. `just lint` is still green.
- 510.1c only-blockers translates to Datalog: new `r510_1c_assign_combat_damage` served by
  `restrictions_for::<AssignCombatDamage>()`; `blocking(Blocker, Attacker)` fact projected from
  `cards::Blocking` via new `blocking_facts`; new `translate_points_to_subject` handles
  `PointsTo<Controller>` (moved out of `translate_subject_condition`) and `PointsTo<Blocking>`;
  `registry_base`/`registry_rules` translate AssignCombatDamage; the
  `assign_combat_damage_restrictions_translate` ignore is gone and the test asserts lookup ==
  vocabulary copy plus derived verdicts in a real combat.

### Job O — golden translator tests (TOMORROW.md step 3)

- Extended `of_a_compound_holds_when_the_inner_condition_holds`
  (`translate_holds.rs`) with one table-driven loop of six `rules![...]` goldens
  (Condition in, exact `Vec<Rule>` out): `Has<Attacking>`, bare `main_phase`,
  `ActivePlayer`, `InZone(Graveyard)`, `PointsTo<Owner>`, and
  `True.of(CARD.controller())`. No production code changed; no translator bug found.
- Clippy `too_many_lines` (100) forced the loop into `of_a_compound...` (46 lines)
  instead of `test_usage` (81 lines); `const PLAY` is the `"305.1/play"` literal
  because LELECORE008 bans `EventId.0` in `__methods__/`.
- Skipped shapes: `PlayerValue` (no translator arm — falls to `Untranslatable`;
  eval path supports it via `eval_player_value.rs`), waiver (not a `Condition`
  shape — `Change::Allow/AsThough` handled by `waiver_rules.rs`), and
  `PointsTo<Blocking>` (translator supports it, literal-level golden exists, but
  `relations!` declares no `blocking` relation so `rules!` cannot spell it —
  adding it would be a production change).
- Gates: `just fmt` + `just check-crate verdigris-rule-engine` + `just clippy` +
  `just lint` + `just test` green (1309 passed, 9 skipped;
  `compile_card::test_usage` slow at ~1083s, pre-existing).

### Job P0 — per-card compile_card coverage, fast

- `compile_card.rs` `test_usage`: Wind Drake asserts kept in a one-card game; the
  all-140-cards-in-one-battlefield sweep became a per-card loop (small MockGame per
  card, `pass_priority()`, compile Play/Cast/Attack/DeclareBlocker on every entity,
  failure names the card via `unwrap_or_else` panic message).
- Timing: `just t compile_card::tests::test_usage` green, test 4.775s / wall ~24s
  (was ~1070s). Fast gate green: `just fmt`, `just check-crate verdigris-rule-engine`,
  `just clippy`, `just lint`.
- Other ALL_CARDS-on-one-battlefield tests: none. `grep ALL_CARDS` hits are only the
  compile_card test (now looped), `rule_registry.rs` pure-definition loops (no game),
  and the `ALL_CARDS` definition/tests themselves.

### Job Q1 — shared equivalence checker; Play/Attack tests live with their rules

- New `__legality_rules__/assert_translation_matches.rs`: `#[cfg(test)] pub fn
  assert_translation_matches` (generic over `E: Event`) translates, asserts the
  violates count + `compare_rule_sets == Ok(())`, evaluates, returns
  VIOLATES/WAIVED verdicts. File-level test `pub fn` accepted: crate-root folder
  outside `src/` (same shape as existing `expected()` fns); `just lint` green.
- Moved 7 Play equivalence tests to `r305_1_play.rs` (plus `expected_play()`
  combining 305.1/305.2/305.3) and the Attack test to
  `r508_1a_declare_attackers.rs`, rewritten with the checker; same names,
  scenarios, verdicts. `compare_rule_sets.rs` keeps `test_usage` + the holds_0
  test (896 -> 264 lines).
- Gate: fmt/check-crate/clippy/lint green; `just t r305` (23), `r508` (28),
  `compare_rule_sets` (2), `assert_translation_matches` (1) all passed.

### Job Q2 — Cast + DeclareBlocker equivalence tests use the shared checker

- Rewrote all 11 Cast tests in `r601_2a_cast.rs` (833 -> 572 lines) and all 5
  DeclareBlocker tests in `r509_1a_declare_blockers.rs` (455 -> 326 lines) to call
  `assert_translation_matches` (expected_violates 5 for Cast, 3 for Blocker), the
  way `r305_1_play.rs` does. Same test names, same setups, same asserted verdicts
  (presence/absence of VIOLATES tuples per restriction); no test needed data the
  checker does not return, so none left behind. Checker untouched.
- One deliberate strengthening (same as Q1): tests that previously did not assert
  the translated violates count now pin it via the checker (Cast 5 / Blocker 3).
- Gate: `just fmt`, `just check-crate verdigris-rule-engine`, `just clippy`,
  `just lint` green; `just t r601_2a` (21 passed), `just t r509_1a` (20 passed).

### Job S1 — Attack / DeclareBlocker / Sacrifice carry their acting player (behaviour-preserving, uncommitted)

- Vocabulary: `Attack { attacker, player }`, `DeclareBlocker { blocker, attacker, player }`,
  `Sacrifice { permanent, cause, player }` (`players::PlayerId`, last field, `#[arg]`);
  `HOLDER` unchanged for all three; `test_usage` args lists extended.
- `event_refs` pinned explicitly per event to today's pairs
  (Attack `(ATTACKER, ATTACKER)`, DeclareBlocker `(BLOCKER, ATTACKER)`,
  Sacrifice `(PERMANENT, CAUSE)`); its test passes unchanged. Datalog candidates,
  expected() rules, verdict goldens, Why expectations unchanged.
- Production player threading: attackers from `action.player` (r508_1a);
  blocks from `action.player` = defending player (r509_1a, 509.1a);
  sacrifice from `request.player`, chosen-branch from `choice.player` (r701_21a, 701.21a);
  `validate_attackers`/`can_block_something`/`push_assignment_whys`/`legal_actions`/
  `pair_facts`/`pick_candidates`/`build_pick_program` use their in-scope player/viewer;
  `r508_1k` forwards `declared.player`.
- Non-obvious player choices: sacrifice chosen-branch uses `choice.player` (the player
  who was asked, 701.21a "a player can't sacrifice something they don't control");
  pick-site sacrifice events use `pick.player` (the choosing player, not the controller);
  `project_facts` DeclareBlocker sweep uses `viewer` (sweep is viewer-scoped, refs pinned);
  legality.rs oracle rows use the co-passed `viewer`/`other` (event player unused by datalog
  while refs are pinned); eval.rs block fixtures use the blocker-controller's id.
- Test changes (arg-count only): `from_event`/`into_event` expectations now include the
  player arg (renamed `attack_keeps_its_attacker_and_player`,
  `blocker_attacker_and_player_stay_in_order`, `attacker_round_trips_with_its_player`);
  `two_argument_attack_has_a_triple` (values() takes exactly 2 args);
  `history_facts::test_usage` HAPPENED match pinned to the ATTACKER arg row (one row per arg).
- Gate: `just fmt`, clippy `-D warnings`, `just t legality/event/candidate/r508/r509/r701_21a`
  green. `just lint` fails ONLY on pre-existing "lele.toml is out of sync" (another worker's
  rollout) — left uncommitted per job spec.

## 2026-12-01

### Agreed with the user

- Vocabulary → Datalog surface: hand-written `ToDatalog` impls in `vocabulary`, the only
  legality builder is `forbid(<Condition>).citing(<RestrictionId>)`, and `vocabulary` may depend
  on `frogmyr`.
- `Scope` owns variable naming (`C`, `P`, stable arg vars); `canonicalize` renames variables by
  first appearance (head then body) to `V0, V1, …` and sorts rules via `Rule`'s derived `Ord`.
- Lint is deferred to the end of the job and `--no-verify` is allowed when tests pass
  (user rule 2026-12-01). `lele.toml` was not changed.

### Changed

- `d48e5bae` — C1: `frogmyr::traits::to_datalog::ToDatalog`, `frogmyr::Scope`
  (`new/event/subject/player/arg/fresh_holds/canonicalize`), `EngineError::Untranslatable`,
  the `frogmyr` path dependency in `vocabulary`, and `From<RestrictionId> for frogmyr::Value`
  (`Value::Sym(id.card)`).
- (this commit) — C2: `EventId` graduated from `rules::__basic__::newtypes` to
  `rules/event_id.rs` with `From<EventId> for Value`; `rules::Forbidden` plus the `forbid`
  builder, whose `citing(id)` stores `id.restriction(!condition)`; and the
  `vocabulary::datalog` constants (`CANDIDATE`, `VIOLATES`, `WAIVED`, `CARD_VAR`, `PLAYER_VAR`,
  `HOLDS_PREFIX`).

### Touched outside the home area

- `crates/vocabulary/*` (shared): `Cargo.toml` (frogmyr dep), `src/rules/event_id.rs` (new),
  `src/rules/__basic__/newtypes.rs` (EventId removed), `src/rules/mod.rs` (same `rules::EventId`
  path re-exported from the new file, plus `Forbidden`/`forbid`), `src/rules/forbidden.rs` (new),
  `src/rules/__basic__/condition_builders.rs` (`forbid`), `src/datalog/{mod.rs,constants.rs}`
  (new), `src/lib.rs` (`pub mod datalog`) and `src/rules/restriction_id.rs` (the `From` impl).
  No other crate needed an import fix: `rules::EventId` still resolves.
- `Cargo.lock` — the new `vocabulary → frogmyr` edge.

### Heads-up for other branches

- `forbid(c).citing(id)` stores `!c` as the restriction condition (the production verdict is
  unchanged); `citing` is `fn`, not the planned `const fn`, because `!Condition` is a non-const
  trait call. `Condition::bind` is not called.
- New public names: `rules::Forbidden`, `rules::forbid`, `vocabulary::datalog::*`,
  `frogmyr::traits::to_datalog::ToDatalog`, `frogmyr::Scope`. Golden rules must be passed
  through `Scope::canonicalize` before comparison (variables become `V0, V1, …`, rules sorted).
- J1 is IR-only: no Datalog rule for 120.8 existed before and no old translator or rule-engine
  file was touched. `just lint` still fails on the pre-existing `lele.toml is out of sync`
  config check; this job did not change that config.

## 2026-12-01

### Agreed with the user

- C3 + C4 of the decided plan: hand-written `ToDatalog` impls for `Condition`/`Comparison`/
  `Statement<RestrictionId>`, a pure `assert_datalog!`, `legality::prelude`, and 120.8 as the
  pilot. The pilot's golden rule uses `A == 0` (orchestrator correction to P1), because a
  restriction stores the condition that must hold and translation emits literals of its
  negation (double negation removed).
- `just lint` is skipped in this job; `--no-verify` is allowed when tests pass.

### Changed

- `a985b11c` — C3: `impl ToDatalog for Condition` (exhaustive match, no `_` arm; only
  `True`, `Not`, `ArgAmount` translate, all other variants return explicit
  `EngineError::Untranslatable`), `impl ToDatalog for Comparison` (`OrMore → Ge`,
  `OrLess → Le`, `Exactly → Eq`, `GreaterThan → Gt`, `LessThan → Lt`), `Comparison::threshold`
  and `pub(crate) Comparison::negated_cmp_op`, and
  `impl ToDatalog for Statement<RestrictionId>` (head `violates(EVENT, C, P, id)`, body
  `candidate(EVENT, C, P)`, literals of `!condition`, `!waived(EVENT, C, P, id)`). Bodies
  live in `__methods__/condition/to_datalog.rs` and `__methods__/statement/to_datalog.rs`.
- (this commit) — C4: `legality::assert_datalog!` (canonicalizes both sides with `Scope`,
  takes the event from the first expected head term), `crate::legality::prelude`, the
  120.8 pilot through `forbid(..).citing(..)`, and the
  `NONZERO_DAMAGE → ZERO_DAMAGE` / `120.8/nonzero → 120.8/zero-damage` rename.

### Touched outside the home area

- `crates/vocabulary/*` (shared): `src/rules/condition.rs`, `src/rules/comparison.rs`,
  `src/rules/statement.rs`, `src/rules/__basic__/condition_builders.rs` is unchanged;
  `src/rules/statement.rs` gains the trait impl; `src/rules/comparison.rs` gains two methods;
  `__methods__/condition/{mod.rs,to_datalog.rs}` and `__methods__/statement/{mod.rs,to_datalog.rs}`
  are new or extended; `__events__/deal_damage.rs` renames the restriction id. No new crate
  dependency was added.
- `crates/rule-engine/__methods__/rules/illegal_reasons.rs` and
  `crates/rule-engine/__methods__/datalog_legality/translatable_restriction.rs` (the latter's
  `deal_damage_restrictions_translate` expectation now stores
  `!ArgAmount(AMOUNT, Exactly(0))`), both outside the legality home area.
- No `lele.toml` change.

### Heads-up for other branches

- Id string rename: `120.8/nonzero` → `120.8/zero-damage`; the Rust constant is now
  `events::deal_damage::ZERO_DAMAGE`. The stored condition changes from
  `ArgAmount(AMOUNT, OrMore(1))` to `!ArgAmount(AMOUNT, Exactly(0))`; the CR verdict is
  unchanged. `illegal_reasons` and `translatable_restriction` expectations were updated.
- New public names: `rules::Comparison::{threshold, negated_cmp_op}` (the latter is
  `pub(crate)`), `legality::prelude`, `legality::assert_datalog!`. The pilot uses a glob
  import of the prelude; the `lele.toml` glob-import entry is deliberately deferred to
  the final lint pass.
- 120.8 is still IR-only: `A` is not bound by the 3-ary `candidate` relation, so the new
  rule is not evaluable yet. No old translator or production behavior changed.
- Commit hooks: pre-commit's `just lint` fails on the pre-existing `lele.toml is out of sync`
  config check, so both commits used `git commit --no-verify` after fmt/clippy/filtered
  tests (C3) and the full `just test` (C4).

## 2026-12-01

### Agreed with the user

- J3: migrate 508.1a and 509.1a to `forbid(..).citing(..)`, translate them through the new
  `ToDatalog` path and check them with `assert_datalog!` against hand-written `rules![..]` goldens.
  Behaviour-preserving: the CONTROLS and haste gaps recorded in each file's `# Notes` stay.
- `just lint` stays skipped; `--no-verify` is allowed when fmt/clippy/tests pass (user rule).
  No `lele.toml` change.

### Changed

- `71231f2d` — vocabulary/frogmyr translation layer: `Condition::to_datalog_as` (subject-bound
  `Has`/`HasKeyword`/`Of`/`All`/`Any`/`Not`, helper holds rules collected in `Scope`),
  `Condition::to_datalog_holds`, `ComponentRef::datalog_symbol`, `Scope::bind`/`push_rule`/
  `take_rules`, `ArgId::is::<C>()` (the amount builder is now `is_amount`). The rule engine's
  `DatalogLegality` symbols now alias `vocabulary::datalog::constants`.
- `bd43203e` — 508/509 restriction-id renames to name the forbidden situation (strings below).
- (this commit) — 508.1a and 509.1a written through `forbid`/`citing`, `expected()` deleted,
  `assert_datalog!` goldens, the prelude extended, and the MockGame tests now compare the old
  translator's output with the new one's.

### Touched outside the home area

- `crates/vocabulary/*` (shared): `src/rules/{arg_id,component_ref,condition}.rs`,
  `src/datalog/constants.rs`, `__methods__/condition/*`, `__methods__/statement/to_datalog.rs`,
  `__events__/{attack,declare_blocker}.rs`. Public additions: `ArgId::is::<C>()`,
  `ArgId::is_amount`, `ComponentRef::datalog_symbol`, `Condition::{to_datalog_as,to_datalog_holds}`,
  `Scope::{bind,push_rule,take_rules}`, `vocabulary::datalog::constants::{HAS,HAS_KEYWORD,
  CREATURE,ON_BATTLEFIELD,TAPPED,SUMMONING_SICK,TOKEN,ATTACKING}`.
- `crates/rule-engine` outside legality: `r120_8_deal_damage.rs`, `__keywords__/r702_2c_deathtouch.rs`,
  `src/testing/__fixtures__/cards/test_painful_lessons.rs` (`is_amount` rename);
  `__rules__/r508_1a_declare_attackers.rs`, `__rules__/r509_1a_declare_blockers.rs`,
  `__methods__/datalog_legality/{build_program,legality,restrictions_for,compare_rule_sets}.rs`,
  `src/testing/__fixtures__/cards/{test_restless_watcher,test_tapped_sentry}.rs` (id rename);
  `__methods__/ruleset/base_rules.rs` (test count only).
- No `lele.toml` change; no branch created/switched/merged.

### Heads-up for other branches

- Restriction id strings renamed: `508.1a/creature` → `508.1a/not-a-creature`,
  `508.1a/controls` → `508.1a/not-controlled`, `508.1a/untapped` → `508.1a/tapped`, and the
  `509.1a/*` counterparts. Rust constants: `events::attack::{NOT_A_CREATURE,NOT_CONTROLLED,TAPPED}`
  and `events::declare_blocker::{NOT_A_CREATURE,NOT_CONTROLLED,TAPPED}`; `SUMMONING_SICK` unchanged.
  Save/network data is unaffected: no serde on these types in either crate.
- `ArgId::is(Comparison)` is now `ArgId::is_amount(Comparison)` because `is::<Component>()` was
  added. Generic `"509.1a/untapped"` strings in `RestrictionId` unit tests and skill docs are
  illustrative examples, not the renamed restriction, and were left alone.
- `forbid(c)` stores `!c`; the migrated conditions are therefore structurally double-negated
  (e.g. `Not(Not(Of(ATTACKER, Has(Creature))))`) but mean what they meant before. The old
  translator emits two extra `holds_` rules for each, so the Attack `base_rules` count moved
  12 → 16; all derived verdicts are unchanged and the new goldens match the old hand-written ones.
- `assert_translation_matches.rs` keeps its old helper for r305/r601 and gains
  `assert_new_translation_matches_old`, which compares old and new translations for 508/509.

## 2026-12-01

### Agreed with the user

- J4: migrate the seven remaining Restriction legality files exactly like J3,
  behaviour-preserving. `just lint` stays skipped and `--no-verify` is allowed
  when fmt/clippy/tests pass; no `lele.toml` change.
- 601.2a timing stays as three hand-written violates rules: it is expressed as
  three `forbid` restrictions sharing `cast::SORCERY_TIMING` so the golden is
  unchanged. `legality()` now de-duplicates repeated `Why::Restriction` ids,
  keeping the player-visible reasons identical.
- For Sacrifice and OpeningHandAction, whose restrictions the registry does not
  serve, equivalence is proven by translating the old condition directly; the
  production registry was left untouched.

### Changed

- `fcde4a95` — vocabulary/frogmyr translation layer: Datalog relation and symbol
  constants (with `Symbols`), `ArgId` builders, `Condition::{HasPriority,
  ActivePlayer, LandPlayAvailable, CardType, InZone, StepIs, StackEmpty,
  PointsTo(Owner|Blocking)}` translation, De Morgan for `Not(Any)` (main phase),
  `unwaivable` omitting the waived literal, `blocking` relation, event-argument
  binding for the remaining events.
- `c099faf9` — restriction ids renamed to name the forbidden situation (305.1,
  305.2, 305.3, 601.2a, 510.1c, 103.6), strings and all users included.
- `7001b99a` — 305.1/305.2/305.3 migrated; expected() deleted; goldens and
  old-vs-new equivalence tests added.
- `fb2bfee0` — 601.2a migrated; obsolete `assert_translation_matches()` deleted.
- `e09ec427` — 510.1c, 701.21a and 103.6 migrated; direct old-translation
  equivalence helper for the two events outside the registry.
- (this commit) — fix hook/translatable expectation conditions, de-duplicate
  reasons in `legality()`, correct the Play holds-count assertion, branch note.

### Touched outside the home area

- `crates/vocabulary/*` (shared): `src/datalog/{mod,constants,symbols}.rs` (new),
  `src/rules/arg_id.rs`, `__methods__/condition/{mod,not,supported,
  to_datalog,to_datalog_as,unsupported}.rs`, `__methods__/statement/to_datalog.rs`,
  `__events__/{play,cast,assign_combat_damage,sacrifice,opening_hand_action}.rs`,
  `__methods__/all/{play_lands_from,cast_spells_as_though_they_had_flash}.rs`.
  New public names: `vocabulary::datalog::{Symbols, constants::*}`, `ArgId::{is_a,
  is_in, is_owned_by, points_to, has_priority, is_active, can_play_a_land}`.
- `crates/rule-engine` outside legality: `__keywords__/{r702_19b_r702_19d_trample,
  r702_8a_r702_8b_flash}.rs`, `__rules__/r305_1_r305_2_r305_3_play_land.rs`,
  `__methods__/ruleset/base_rules.rs` (IR count only), plus id renames in
  `__methods__/datalog_legality/*`. No `lele.toml` change.

### Heads-up for other branches

- Restriction id strings renamed: 305.1/{priority,land-card,from-hand,main-phase,
  empty-stack,owns} → {no-priority,not-a-land-card,not-in-hand,not-main-phase,
  stack-not-empty,not-owned}; 305.2/land-plays → 305.2/no-land-plays-left;
  305.3/own-turn → 305.3/not-own-turn; 601.2a/{priority,from-hand,owns,timing} →
  {no-priority,not-in-hand,not-owned,sorcery-timing}; 510.1c/only-blockers →
  510.1c/not-a-blocker; 103.6/from-opening-hand → 103.6/not-in-opening-hand.
  601.2a/not-a-land and 701.21a/permanent are unchanged. No serde on these ids.
- Cast has 7 restrictions (three share SORCERY_TIMING); reason lists are
  de-duplicated, so player-visible illegal reasons are unchanged.
- `forbid(c)` stores `!c`; conditions are structurally double-negated. The old
  translator emits extra `holds_` rules (Play base rules 8 → 24) with identical
  verdicts. `assert_translation_matches.rs` keeps its equivalence helpers.
- All commits used `git commit --no-verify` under the user rule; `just lint` was
  not run. Full suite `just test`: 1360 passed, 9 skipped.

## 2026-12-01

### Agreed with the user

- J5 (small job): 601.2a timing is ONE `forbid` instead of three; the new
  vocabulary → Datalog translation normalises the forbidden condition to DNF
  before emitting one `violates` rule per disjunct (cap 16, else `holds_k`
  helper). The hand-written golden keeps its three timing rules unchanged.
- `just lint` stays skipped; `git commit --no-verify` is allowed when the tests
  pass. No `lele.toml` change, no old-translator change.

### Changed

- (this commit) — `refactor(legality): 601.2a timing as one forbid, DNF in
  translation`: one `forbid(!Instant & !(main & stack & active)).citing(
  SORCERY_TIMING)` in `__legality_rules__/r601_2a_cast.rs`; DNF normalisation
  with De Morgan, distribution and a 16-disjunct cap in
  `vocabulary/__methods__/statement/to_datalog.rs` (unit test added there);
  `Why` de-duplication removed from `legality()`; Cast count assertions updated
  from 7 to 5 restrictions (6 base/program violates rules with the card veto).

### Touched outside the home area

- `crates/vocabulary/__methods__/statement/to_datalog.rs` (shared crate, additive):
  statement translation now emits one rule per DNF disjunct; no new public API.
- Three test-only count assertions outside the leash, forced by the drop from
  seven to five Cast restrictions:
  `__methods__/datalog_legality/{restrictions_for,registry_base,build_program}.rs`.

### Heads-up for other branches

- 601.2a still has five restrictions, not seven; the single SORCERY_TIMING id is
  now produced by three translated Datalog rules. No serialised format changed.
- The `Why` de-duplication added in J4 is gone: reason lists come from
  `restrictions_for`, which has unique ids after this change.
- Gates: `just fmt`, `just clippy`, `just t 'r601|cast|to_datalog|legality'`
  (269/269) and `just test` (1361 passed, 9 skipped) all green; slowest test
  7.656 s. Commit used `--no-verify` under the user rule; `just lint` not run.

## 2026-12-01

### Job J6 — keyword `Restrict` abilities through the vocabulary builder

### Agreed with the user

- Surface is `THIS.as_::<E>(ARG).forbid(CONDITION).citing(ID)`; `ArgId` does not carry its event,
  so `E` is passed explicitly (the brief allows this). `forbid(c)` stores `!c` exactly as the
  legality builder does, so the stored `Modification`s keep their meaning (only the structural
  double negation changed).
- Translation is by hand, exhaustively matched with no `_` arm; a keyword's `Change::Restrict`
  emits the restriction's `violates` rules plus a `has_keyword(<holder var>, <keyword id>)` guard.
- Production still uses the old translator; this job only adds the new path and its goldens.
- `just lint` is skipped; `git commit --no-verify` is allowed when fmt/clippy/tests pass.
  No `lele.toml` change, no old-translator change.

### Changed

- `77305f6b` — `feat(vocabulary): THIS.as_(..).forbid(..).citing(..) and RuleChange to Datalog`:
  new `rules::{EventRule, ForbiddenEventRule, KeywordRuleChange}`; `This::as_` starts the builder;
  `KeywordRuleChange` implements `ToDatalog` (restriction rules plus the keyword guard, all
  other `Change` variants return explicit `Untranslatable`); `Condition::PointsTo(Controller,
  ControllerOf(..))` and `Condition::Is(ControllerOf(..))` gained Datalog translations (needed by
  hexproof); `assert_datalog!` gained the `keyword: ID, modifications, rules` arm and arg bindings
  for `BecomeTarget` and `Destroy`.
- (this commit) — `refactor(keywords): restrict keywords through THIS.as_`: flying, shadow,
  defender, hexproof, shroud and indestructible build their `Modification`s through the new
  surface; each file has `translation_matches_the_rule` with a hand-written golden; flying also
  proves old==new verdicts in one MockGame scenario (a non-flyer cannot block a flyer, reach can).

### Touched outside the home area

- `crates/vocabulary/*` (shared, additive): `src/rules/{this,mod,event_rule,forbidden_event_rule,
  keyword_rule_change}.rs`, `__methods__/mod.rs`, `__methods__/{forbidden_event_rule,
  keyword_rule_change}/**`, `__methods__/condition/supported.rs`. New public names:
  `rules::{EventRule, ForbiddenEventRule, KeywordRuleChange}`, `This::as_`.
- `crates/rule-engine/src/legality/assert_datalog.rs` (inside the datalog home area): the new
  macro arm and two extra `bind_event_arguments` entries.
- `crates/rule-engine/__keywords__/{six files}` — owned by `verdigris-rule-engine`, edited under
  this job's explicit leash; behaviour and stored meanings are unchanged. No card definition,
  `__rules__/` system, `lele.toml` or old translator was changed.

### Heads-up for other branches

- A keyword `RuleChange` is translated only when paired with its `KeywordId`, because
  `ToDatalog::to_datalog(&self, scope)` has no keyword parameter and `Scope` lives in frogmyr.
  Call sites use `vocabulary::rules::KeywordRuleChange::new(id, change)`.
- Stored keyword restrictions are now structurally double-negated (`forbid(!c)` stores `!!c`);
  verdicts are unchanged and all existing keyword behaviour tests still pass.
- Hexproof's controller atoms are now translatable in the *new* path only; the old translator is
  untouched. The old path still emits its own `holds_` helpers.
- `assert_datalog!(keyword: ID, abilities(), rules![..])` is the golden form for keyword files;
  it binds `BecomeTarget`/`Destroy` args like `event_refs`, with `C`/`P` as the first two args.
- Gates: `just fmt`, `just clippy`, `just t 'flying|shadow|defender|hexproof|shroud|
  indestructible|to_datalog|keyword'` (103/103) and `just test` (1374 passed, 9 skipped; slowest
  7.396 s) green. The pre-commit hook failed only on the pre-existing `lele.toml is out of sync`
  check; both commits used `--no-verify` under the user rule. `just lint` was not run.

## 2026-12-01

### Agreed with the user

- Both `# Notes` gaps in 508.1a/509.1a are to be closed with MTG rule correctness first;
  the haste note is stale if the existing haste tests already pass.
- Skip `just lint` during the job; `--no-verify` is allowed when fmt/clippy/tests pass and the
  only hook failure is the pre-existing `lele.toml is out of sync` config check.

### Changed

- `4e4fa7fd` — `fix(legality): 508.1a/509.1a attackers and blockers must be controlled by the
  declaring player`. `NOT_CONTROLLED` now forbids `!on_battlefield | !is_controlled_by(PLAYER)`;
  both conditions are kept because controller facts also exist for spells on the stack
  (`__rules__/r601_2a_cast.rs:78`), so control alone does not imply the battlefield.
  New `ArgId::is_controlled_by`, `datalog::constants::YOU_CONTROL`, a viewer-scoped
  `you_control(C)` fact and matching old/new translator arms; goldens gained two
  `violates` rules per control restriction. RED was proven by adding a condition-eval
  assertion to the existing `a_creature_controlled_by_the_opponent_cannot_attack` and
  `a_creature_controlled_by_the_attacker_cannot_block` tests; both failed before the fix.
- (this commit) — `docs(legality): remove the stale SUMMONING_SICK gap note`. Existing tests
  `a_creature_with_haste_can_attack_the_turn_it_entered`, `a_static_haste_grant_allows_attacking_the_turn_it_entered`
  and `oracle_matches_for_attack_as_though_it_had_haste` already pass: `r702_10a_haste` grants
  an `AsThough` waiver of `attack::SUMMONING_SICK`, so no code change was needed.

### Touched outside the home area

- `crates/vocabulary/*` (shared, additive): `src/rules/arg_id.rs`, `src/datalog/constants.rs`,
  `__methods__/condition/supported.rs` — new public names `ArgId::is_controlled_by` and
  `datalog::constants::YOU_CONTROL`.
- `crates/rule-engine/src/legality/datalog_legality.rs` — new `YOU_CONTROL` constant.
- `crates/rule-engine/__methods__/datalog_legality/{project_facts,translate_points_to_subject}.rs`
  — viewer fact and the missing old-translator arm for `PointsTo(Controller, Arg(player))`
  (the arm skips the holder itself so `translate_condition`'s existing untranslatable case is
  preserved). `legality.rs` and `ruleset/base_rules.rs` oracle/count expectations were updated to
  include `NOT_CONTROLLED`; `__rules__/r506_5_...` gained the same reason in one rejection list.
- No `lele.toml`, card definition, `__rules__/` system or game action was changed.

### Heads-up for other branches

- The Datalog candidate for `DeclareBlocker` has no declaring-player slot (`P` is the attacker),
  so `is_controlled_by(PLAYER)` is projected as the viewer-scoped `you_control(C)` fact. Every
  legality call site passes viewer == declaring player; a future caller with a different viewer
  must revisit this translation.
- `NOT_CONTROLLED` is now a disjunction, so the new path emits two `violates` rules for it and
  `assert_datalog!` goldens list both; old-vs-new equivalence still passes.
- Gates: `just fmt`, `just clippy`, `just t 'r508|r509|haste|declare|attack'` (114/114) and
  `just test` (1376 passed, 9 skipped; slowest 7.9 s) green. The pre-commit hook failed only on
  the pre-existing `lele.toml is out of sync` check; both commits used `--no-verify` under the
  user rule. `just lint` was not run.

## 2026-12-02

### Lint fixes and opt-in migration (one combined commit)

### Agreed with the user

- L4 opt-in rules plan 2026-12-02: no table = off; drop `--sync-config`; keep LELE045–048 on
  where they fit. The request is recorded in the commit's `Lele-Config-Request:` trailer.
- The planned three commits (a: vocabulary, b: rule-engine/frogmyr, c: config) had to be
  combined. With the pre-commit `just lint` hook, any subset commit is linted with the other
  uncommitted fixes hidden by prek: a config-only commit fails on `--sync-config` (before c),
  and a code-only commit fails on HEAD's 10 remaining lint findings. Without a hook bypass,
  the first commit must carry both the config migration and every code fix.

### Changed

- (this commit) — clears all lele-lint findings in `crates/vocabulary` (55), `crates/rule-engine`
  (12) and `crates/frogmyr` (3), and removes the unused root `rstest` workspace dependency.
  Gate fixes added here: `Comparison::to_datalog` is a simple inline match (delegate body
  removed) so clippy's pedantic/nursery lints and LELECORE009 both pass; one `assert!` became
  `assert_eq!`; `assert_datalog::tests::test_usage` now calls the macro with the real 305.3
  golden instead of an empty rule list.
- (this commit) — `justfile:65` drops `--sync-config`; `lele.toml` takes the header and all 19
  `# CODE · summary` lines printed by `lele-lint --check` verbatim, and gains explicit tables for
  LELE045 `no_tests`, LELE046 `docs`, LELE047 `dependency_allowlist` and LELE048
  `companion_colocation`. No level, reason or exemption changed. All 10 crates lint clean
  (7 recipe crates, plus vocabulary, frogmyr and frogmyr-macros run by hand).

### Touched outside the home area

- Root `Cargo.toml` (unused `rstest` removed), root `justfile`, root `lele.toml`, and all of
  `crates/vocabulary/` plus `crates/rule-engine/`/`crates/frogmyr/` legality paths.
  Public paths and signatures are unchanged; `Comparison::to_datalog` stays a trait impl,
  `EventRule::forbid` stays `pub const fn`, and every test assertion is unchanged except the
  repaired `assert_datalog` usage test and the `Vec::new()` equality form.

### Heads-up for other branches

- `just lint` now runs `--check` without `--sync-config`. A stale header or `# CODE · summary`
  line fails the pre-commit hook and prints the exact text to paste.
- LELE045–048 are on with no folder settings (0 findings), matching verdigris-ui 2f4c516.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1380 passed, 9 skipped) green;
  no test over 60 s (slowest 7.818 s, `compile_card::test_usage`).

## 2026-12-02

### Linter header refresh after 4790a66 (one commit)

### Agreed with the user

- Fleet lint-review job: linter commit 4790a66 dropped the `inherit_all` config key and shortened
  the lele.toml header. Apply exactly the fix printed by `--check`, nothing else; the request is
  recorded in the commit's `Lele-Config-Request:` trailer.

### Changed

- (this commit) — root `lele.toml`: replaced the old six-line header with the three-line text
  printed verbatim by `lele-lint --check`. No `inherit_all` line existed in this repo, so none
  was deleted; no level, reason, exemption, table or code change.

### Touched outside the home area

- Root `lele.toml` and this branch-notes file only. No crate file, public path or signature changed.

### Heads-up for other branches

- Each of the seven `just lint` recipe lines was run on its own, exactly as written: the
  `--check` line first (failed on the stale header, passed after the fix), then the six crate
  lines — all exit 0.
- Gate: `just ci 2>&1` green — `cargo build --workspace --all-targets --all-features` finished,
  `prek run --all-files` passed `just fmt`, `just clippy` and `just lint`.

## 2026-12-02

- Docs: lint rules are opt-in, none locked (linter `5c3a18b`); `CLAUDE.md`/`AGENTS.md` line replaced.
