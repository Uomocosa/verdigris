# verdigris-datalog

## 2026-12-04

### Agreed with the user

- Bushido 1 uses one shared `terms::KeywordAmount(i32)` parameter type, never a bushido-specific type
  (vocabulary §0b); the user decided the keyword/`pt!` shape in job 1a and the retry scenario in the
  orchestrator answer.
- 702.45a owns the trigger; 702.45b ("each triggers separately") is quoted under `# Restates`.

### Changed

- `feat: add bushido keyword with shared KeywordAmount` (this commit): `terms::KeywordAmount`, four
  signed-expression arms on `pt!`, `bushido(n)` with `BLOCK | BECOME_BLOCKED`, wiring through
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
- Bushido triggers use the existing `BLOCK | BECOME_BLOCKED` definition; no engine change.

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

## 2026-12-04

### Agreed with the user

- Annihilator N (702.86a) is a keyword with `THIS.provided(ATTACK)` and
  `DEFENDING_PLAYER.sacrifice(N, permanent())`; it reuses `terms::KeywordAmount` and first-person
  verbs. 702.86b ("each triggers separately") is quoted under `# Restates`.
- Sacrifice takes the filter as data: `card_text::sacrifice(count, filter)`,
  `EffectKind::Sacrifice { count, filter }`, `SacrificeRequest.filter`, and the 701.21a choice
  (`request.filter & controlled_by(You)`). Diabolic Edict now spells out `creature()`.
- Scryfall's current Eldrazi Devastator text is only "Trample"; the real fixture is Ulamog's
  Crusher ({8} 8/8 Eldrazi, annihilator 2 and "attacks each combat if able", expressible with
  `this().must_attack()`).

### Changed

- `feat: add annihilator keyword and generalise sacrifice with a filter` (this commit):
  `annihilator(n)`, `permanent()`, `ArgRef::sacrifice`, the filter-carrying sacrifice effect and
  request, an `ELDAZI` subtype constant, a real Ulamog's Crusher fixture, and a red-first extension
  of the existing `declared_creatures_become_attacking` test (land and creature both sacrificed).
  Red: no trigger source with the keyword stubbed; GREEN after implementation. Gate: `just fmt`,
  `just clippy`, `just lint`, `just test` (1577 passed, 23 skipped).

### Touched outside the home area

- `crates/vocabulary/src/**`: shared keyword, builder, verb, effect/request types, constants and
  test-fixture additions; every branch reads these types.
- `crates/rule-engine/__rules__/r701_21a_sacrifice.rs`: choice filter now comes from the effect;
  helper names renamed from creature to permanent.
- `crates/rule-engine/mtds/effect_performer/perform_card_effects.rs`: carries the filter into
  `SacrificeRequest`.
- `crates/rule-engine/__rules__/r508_1k_becomes_attacking.rs`: test only; uses a local
  `Card::from_reference` const rather than adding a rule-engine fixture wrapper outside the leash.

### Heads-up for other branches

- `EffectKind::Sacrifice` is now a struct variant `{ count, filter }` and
  `card_text::sacrifice` / `Target::sacrifice` / `ArgRef::sacrifice` take a filter argument;
  `SacrificeRequest` gained a `filter` field. Any downstream card or tool constructing these must
  pass the filter (`creature()` restores the old behaviour).
- `annihilator` uses the `DEFENDING_PLAYER` resolution fixed in the previous commit, so no new
  engine rule was needed; the pick already uses `Count::exactly(count)` (CR 701.21a).
- `ELDAZI` is a new subtype constant in `crates/vocabulary/src/constants.rs` / `lib.rs`.

## 2026-12-04

### Agreed with the user

- Toxic N (702.164a–c) is a static Hook, not a replacement: 702.164c says “in addition to the damage’s
  other results”, so the player still loses life and gets N poison counters from the same damage.
- The narrowing is general: `deals_damage().provided(DEAL_COMBAT_DAMAGE & player().of(recipient()))`.
  `DamageHook::provided` asks the definition of `DealDamage::SOURCE`, which gives the hook condition a
  viewpoint without changing any rule-engine file (`mtds/rules/hooks.rs` evaluates with `None`).
- The keyword file is `r702_164a_toxic.rs`: clippy's `too_long_first_doc_paragraph` rejects the
  42-word 702.164c as the first doc paragraph; 702.164a (the static ability) is the owning rule and
  702.164c stays verbatim under `# Restates`. VRDG003 also excludes the CR's 702.164b example line,
  so that line is quoted in the report, not in the keyword doc.

### Changed

- `feat: add toxic keyword and a general narrowable damage hook` (this commit): `toxic(n)`,
  `DamageHook::provided`, a real Scryfall-verified Bilious Skulldweller fixture, `INSECT`/`PHYREXIAN`
  subtype constants, vocabulary wiring, and a red-first extension of the existing
  `damage_is_announced_so_a_damage_trigger_fires` test. RED: poison counters `None` vs `Some(1)`;
  GREEN after the keyword body. Gate: `just fmt`, `just clippy`, `just lint`, `just test`
  (1578 passed, 23 skipped).

### Touched outside the home area

- `crates/vocabulary/src/logic/replacement.rs` and `card_text/replacements.rs`: `DamageHook` is now a
  single-field newtype carrying the hook's condition; every branch's lifelink hook still has
  `Condition::True` and is unchanged in behaviour.
- `crates/vocabulary/src/constants.rs` / `lib.rs`: new `INSECT` and `PHYREXIAN` subtype constants for
  the fixture's printed type line; every branch reads these types.
- `crates/rule-engine/__rules__/r120_3_damage_results.rs`: test only; uses a local
  `Card::from_reference` const instead of a wrapper fixture outside the leash. No rule-engine hook
  evaluation file was changed.

### Heads-up for other branches

- `logic::DamageHook` is no longer a unit struct and no longer `Copy`; callers that construct it
  directly must use `DamageHook(Condition::True)` (normal cards call `card_text::deals_damage()`).
  `DamageHook::provided(definition)` is the general way to narrow a hook to a defined term.
- `toxic(n)` bridges `KeywordAmount`'s `i32` to `terms::Amount::Fixed(u32)` with
  `u32::try_from(..).unwrap_or_default()`, like afflict and annihilator; no new amount type.
- Multiple toxic instances are not deduplicated: each keyword in `CardDefinition::keywords()`
  contributes its own `abilities()` (`mtds/rules/mods.rs:8-13`), so two instances add their N values
  to the same damage event, which is 702.164b's total toxic value.

## 2026-12-04

### Agreed with the user

- Job 1e is a refactor with no behaviour change: card text keeps reading like card text. The
  conversion chosen is `u32::try_from(..).unwrap_or_default()`, the exact fallback the three keyword
  call sites already used; `Damage::signed_amount` (`logic/damage.rs:15`) is the opposite direction
  (`u32 -> i32`, `unwrap_or(i32::MAX)`) and was not copied.
- No rules check was needed: no CR text, card effect, keyword behaviour or definition changed; the
  quoted CR text in every touched keyword file stays verbatim.

### Changed

- `refactor(vocabulary): convert KeywordAmount into Amount` (this commit): added
  `From<terms::KeywordAmount> for Amount` (`terms/amount.rs`), made `terms::KeywordAmount` `Copy`,
  and simplified toxic to `POISON.counters(*n).on(recipient())` and afflict to
  `DEFENDING_PLAYER.lose_life(*n)`. No test added (repo rule 6). Gate: `just fmt`, `just clippy`,
  `just lint`, `just test` (1578 passed, 23 skipped).

### Touched outside the home area

- `docs/branch-notes/verdigris-datalog.md` (this entry) only. All code changes are under
  `crates/vocabulary/src/**`; no rule-engine, parser or UI file changed.

### Heads-up for other branches

- `terms::Amount::from(KeywordAmount)` is now available: negative or overflowing keyword N maps to
  `Amount::Fixed(0)`, identical to the old inline conversion. Any `impl Into<Amount>` slot now
  accepts `*n`.
- `terms::KeywordAmount` is now `Copy` (a wrapper over `i32`); additive only.
- Annihilator still uses `u32::try_from(**n).unwrap_or_default()` because `sacrifice(count: u32, ..)`
  (`terms/arg_ref.rs:80`, `card_text/effects.rs:281`) takes a bare `u32`, not `Amount`; bushido still
  uses `pt!(+**n, +**n)` with no `Amount`. Neither had a conversion to simplify.
- `lele.toml` unchanged: the lint banner still shows the same four vocabulary relaxations, none new.

## 2026-12-04

### Agreed with the user

- Job 1f is a mechanical rename to first-person verbs (verdigris-vocabulary §0b point 1):
  `gains_life` -> `gain_life`, `takes_an_extra_turn` -> `take_an_extra_turn` (free fn and
  `Target` method), `This::deals` -> `deal`, `Replacement::puts` -> `put`, `This::joins` -> `join`.
- Conditions, states and questions (`controls`, `is_*`, `has_*`, `enters_tapped`, `counts_as`,
  `as_long_as`) are out of scope. No behaviour change: a refactor adds no test (repo rule 6).
- No name clash: no `put`, `deal`, `join` or `take_an_extra_turn` item existed in any crate;
  `ArgRef::gain_life` matches the existing `Target`/`You`/`Each`/`card_text::gain_life` family.
- Archived branch notes are append-only (`docs/branch-notes/README.md:1`), so their historical
  `THIS.deals(..)` / `THIS.joins(..)` prose and CR/Oracle quotes were not rewritten; the live
  snippet in `.opencode/skills/verdigris-vocabulary/SKILL.md` was updated.

### Changed

- `refactor: first-person verbs (ArgRef, This, Target, InsteadOf, extra turn)` (this commit):
  renamed the five builders and updated every caller in vocabulary, rule-engine and parser plus
  the vocabulary skill's code snippet. 27 files, no delegate-body file renamed (no `mtds/<type>/<method>.rs`
  matched any old name). Gate: `just fmt`, `just clippy`, `just lint`, `just test`
  (1578 passed, 23 skipped).

### Touched outside the home area

- `crates/vocabulary/**` is shared: only method names changed, no type, field, event, definition,
  card text or behaviour; callers in rule-engine (`mtds/effect_performer/perform.rs`,
  `src/effects/mod.rs`) and parser (four files) were updated mechanically.
- `.opencode/skills/verdigris-vocabulary/SKILL.md`: one live code snippet now uses `gain_life`.
- `docs/branch-notes/verdigris-datalog.md` (this entry); no `lele.toml`, `clippy.toml`, justfile
  or hook changed.

### Heads-up for other branches

- Any out-of-tree caller of these five names must rename to the first-person form; the old names
  no longer exist in this crate. The rules check (§3 step 1) was not needed: no CR text, event,
  definition, keyword behaviour, filter or condition changed.
- `card_text::deals_damage()`, the `GAIN_LIFE` definition and `GainLife` event keep their names:
  they are a definition and an event, not action verbs on a builder. Parser string literals such
  as `"it deals "` remain, because they parse printed Oracle text.

## 2026-12-04

### Agreed with the user

- Step 2 job 1 of `plan-step2.md` agrees with the orchestrator's amendment: internal names approved,
  and the job is plumbing only — carry the whole triggering event as flat data (`TriggerEventArgs`)
  on `PendingTrigger` and `AbilityOnStack`, with no behaviour change. CR 603.2 (`docs/MagicCompRules-20250919.txt:2544`)
  and 603.3 (`:2567`) govern when an ability triggers and goes on the stack; this job changes
  neither.
- Two deviations from the plan's file list are mechanical, not design: the new type lives at
  `crates/rule-engine/src/stack/trigger_event_args.rs` (not `stack/__basic__/event_args.rs`) because
  LELE020 says "a type with an `impl` keeps its own file" and LELETEST001 forbids tests in
  `__basic__/`; and `r602_2_activate_ability.rs:119` plus `mtds/targeting/is_legal_target.rs:59`
  needed `event_args: TriggerEventArgs::EMPTY` in their existing `AbilityOnStack` literals to keep
  the crate compiling. `push_checked` cannot be overloaded in Rust, so the four-argument wrapper
  delegates to a new `push_checked_with_event_args`; `TriggerEventArgs::EMPTY` replaces the plan's
  `empty()` because verdigris-style §2 prefers named values.

### Changed

- `refactor: carry the triggering event snapshot on pending triggers` (this commit): added
  `stack::TriggerEventArgs { event, args }`, built from `E::args()`/`E::arg(id)` in `push_provided`,
  copied through both trigger-to-stack rules, and gave step/activated abilities an empty snapshot.
  Red first: one assert added to `mtds/trigger_queue/push_provided.rs::test_usage` failed to compile
  with "no field `event_args` on type `PendingTrigger`" before the field existed. Gate: `just fmt`,
  `just clippy`, `just lint`, `just test` (1579 passed, 23 skipped).

### Touched outside the home area

- `crates/vocabulary/**` untouched. The new public type is in `crates/rule-engine/src/stack/`:
  `stack::TriggerEventArgs`, with fields `event: vocabulary::terms::EventId` and
  `args: Vec<(vocabulary::terms::ArgId, vocabulary::logic::ArgValue)>`, plus `EMPTY`, `Default`,
  `arg` and `From<&E>` for any `vocabulary::logic::event::Event`.
- `crates/rule-engine/__rules__/r602_2_activate_ability.rs` and
  `crates/rule-engine/mtds/targeting/is_legal_target.rs` (the two literal sites above) are the
  allowed extra files; no parser, UI or frogmyr file changed.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; the lint banner still shows the same eight rule-engine relaxations, none new.

### Heads-up for other branches

- `stack::PendingTrigger` and `stack::AbilityOnStack` now have a fourth field `event_args`; any
  out-of-tree struct literal for either type must set it (`TriggerEventArgs::EMPTY` when there is
  no triggering event). No other branch reads these types today (grep across the workspace found
  only the rule-engine literals listed above).
- The snapshot stores entity/player ids, amounts and event ids only, never characteristics; LKI
  still flows through `Rules::characteristics` (plan §3). The field is currently write-only —
  job 3 of the plan will read it when resolving `TriggerArg` roles.

## 2026-12-04

### Agreed with the user

- Step 2 job 2 of `plan-step2.md`: type-level event roles as closure handles, with the orchestrator's
  approved internal names (`RoleSet`, `NoRoles`, generated `<Event>Roles`, `ArgRef::TriggerArg`).
  No behaviour change: 603.2 (`docs/MagicCompRules-20250919.txt:2544`) says the ability does nothing
  when it triggers, and 608.2b (`:2774`) applies to targets only, so a role is a symbolic non-target
  reference. CR 608.2k (`:2799`) is why the eventual value is an entity id, not characteristics.
- Mechanical deviations from the plan are recorded in
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-2-2.md`: `AttackRoles.attacker()`
  needs a receiver (E0061); `Definition::event::<E>()` and `BitAnd` stay erased so the 14 definition
  files and the job-3-owned `attacks_alone.rs` keep compiling; `ATTACK` stays erased because typing
  it needs three files outside the leash. Job 3 types `ATTACK_ALONE` via `Definition::new`'s
  inferred `E`.

### Changed

- `refactor: add type-level event roles and TriggerArg references` (this commit): new
  `vocabulary::logic::RoleSet`/`NoRoles` and derive-generated `<Event>Roles` handles, a defaulted
  role-set parameter on `logic::Definition`, `ArgRef::TriggerArg`, and the affected-player dispatch.
  Red first: `mtds/arg_ref/get.rs::test_usage` gained two asserts that failed to compile before the
  handle and variant existed. Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1581 passed,
  23 skipped).

### Touched outside the home area

- `crates/vocabulary/**` is shared: additive changes only — one new `ArgRef` variant, one new trait
  plus marker and generated zero-sized role handles, and a defaulted type parameter on `Definition`.
  No card definition, prelude, keyword or existing definition changed.
- `crates/rule-engine/mtds/rules/resolve.rs` (job 3's file) gained three temporary compile-only
  `TriggerArg` arms; job 3 replaces them with the real snapshot lookup.
- `crates/vocabulary/src/logic/mod.rs` re-exports `RoleSet`/`NoRoles` at `logic::`, matching the
  planned public path. Both are the two allowed extra files.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; lint banners show no new relaxation.

### Heads-up for other branches

- `vocabulary::logic::Definition` is now `Definition<E: RoleSet = NoRoles>`; existing uses need no
  change, and typed definitions erase through `From<Definition<E>> for Definition` for the registry.
- `vocabulary::logic::RoleSet` / `NoRoles` are new public names; generated `events::<E>Roles` handles
  are public in their event modules. Role methods take `self`, so call them on a handle value.
- `THAT_CREATURE` and `ArgRef::TriggeringObjectOf` still exist; job 3 removes them.

## 2026-12-04

### Agreed with the user

- Step 2 job 3 of `plan-step2.md`: the orchestrator approved typing `ATTACK_ALONE`, keeping `&`'s
  role set, replacing job 2's temporary `TriggerArg` arms with the job-1 snapshot lookup, and
  deferring prelude cleanup if the 9-file leash was over budget.
- CR 702.83a (`docs/MagicCompRules-20250919.txt:4551`): exalted's "that creature" is the attacker of
  the triggering `Attack`; 603.2 says the ability does nothing when it triggers, so the closure runs
  once at card-build time.

### Changed

- `refactor: resolve exalted's role from the triggering event snapshot` (this commit): new
  `TypedTrigger<E>`, a `pub(crate) whenever_roles` with a direct `FnOnce(E::Handle)` bound, exalted
  rewritten to name `Attack::ATTACKER` through the closure, and `ArgRef::TriggerArg` resolved from
  `AbilityOnStack.event_args` (the context event's spell/ability). Gate: `just fmt`, `just clippy`,
  `just lint`, `just test` (1581 passed, 23 skipped; exalted and `resolve::test_usage` both pass).

### Touched outside the home area

- `crates/vocabulary/**` is shared: one additive new type in `terms/typed_trigger.rs`, one additive
  `pub(crate)` builder in `card_text/abilities.rs`, and the exalted keyword's effect rewritten to an
  equivalent role reference. No card fixture, prelude, definition registry or `lele.toml` changed.
- `crates/rule-engine/mtds/rules/resolve.rs` (job 3's file): `TriggerArg` now reads the job-1
  snapshot instead of the on-stack object slot.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No extra files were needed.

### Heads-up for other branches

- The closure form is `|attack| attack.attacker().get(..)`, but the trigger must be wrapped explicitly
  as `TypedTrigger::<events::Attack>::from(<plain trigger>)`; a trait-based `EffectArg` cannot infer
  an unannotated closure parameter (E0282), and a generic `provided`/`whenever` breaks several
  out-of-leash callers. Evidence and the two follow-up options are in
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-2-3.md`.
- `ATTACK_ALONE` stays erased; `ArgRef::TriggeringObjectOf`, `THAT_CREATURE` and both prelude
  re-exports stay until a later job with a wider leash. Typing `&`'s role set is deferred too.
- `impl Default for AttackRoles` lives in `terms/typed_trigger.rs`; another event's role handle needs
  the same impl (or a `Default` derive from `event-derive`) before its closure builder can run.

## 2026-12-04

### Agreed with the user

- Step 2 jobs 4a + 4b of `plan-step2.md` run together, with the orchestrator's added scope: delete
  `THAT_CREATURE`, `ArgRef::TriggeringObjectOf`, both prelude re-exports, and the `object` slot on
  both stack components. No new test (refactor); card syntax is untouched (the `whenever_roles`
  wrapper stays pending a user decision).
- CR 608.2c (`:2778`) and 608.2k (`:2799`) still govern the self-target fallback: an untargeted
  object named by a trigger condition is affected after it changes characteristics, so the fallback
  reads entity ids from the job-1 `event_args` snapshot instead of a stored `object`.

### Changed

- `refactor: delete the trigger object slot and resolve roles from the snapshot` (this commit):
  both stack components lose `object`; `push_checked`/`push_checked_with_event_args` and their
  callers drop the slot; both trigger-to-stack rules, step triggers and activated abilities stop
  copying it; `resolve.rs`'s `TriggeringObjectOf` arms, the variant, `THAT_CREATURE`, both prelude
  exports and the vocabulary test that used it are gone; `self_target_on_battlefield` now builds its
  candidate list from `AbilityOnStack.event_args`. Gate: `just fmt`, `just clippy`, `just lint`,
  `just test` (1581 passed, 23 skipped), including exalted, the 608.2b suite and Hateflayer LKI.

### Touched outside the home area

- `crates/vocabulary/**` is shared: this job **removes** public items (`ArgRef::TriggeringObjectOf`,
  `terms::arg_ref::THAT_CREATURE`, and both prelude re-exports). Every branch reads these types; no
  card, keyword or definition uses them today (grep across `crates/` was clean after the change).
- `crates/rule-engine/__rules__/r603_4_intervening_if.rs` (one extra file): the only remaining
  `push_checked` caller outside the leash; it dropped its `None` object argument so the queue API
  change compiles.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; lint banners show the same 8 rule-engine and 4 vocabulary relaxations.

### Heads-up for other branches

- `vocabulary::terms::ArgRef` now has five variants; `TriggeringObjectOf` and `THAT_CREATURE` are
  gone. Use `ArgRef::TriggerArg(<event ArgId>)` (resolved from the triggering event snapshot) for
  "that creature" in new card text.
- `stack::PendingTrigger` and `stack::AbilityOnStack` lose `.object`; constructors now pass only
  `source`, `ability`/`intervening_if`/`effect` and `event_args`.
- `TriggerQueue::push_checked` is now `(source, ability, answers)`;
  `push_checked_with_event_args` is `(source, ability, answers, event_args)`.
- `r608_2_r608_2c_resolve::self_target_on_battlefield` tries the ability's source first, then entity
  ids from the snapshot; a role that has left the battlefield still needs the LKI path (608.2k).

## 2026-12-04

### Agreed with the user

- Job R: the user decided first-person verbs also for these two names (verdigris-vocabulary §0b
  point 1): `ArgRef::controls` -> `control`, card-text `enters_tapped()` -> `enter_tapped()`,
  `CardDefinition::enters_tapped` -> `enter_tapped`, `with_enters_tapped` -> `with_enter_tapped`.
- Mechanical only: no behaviour, CR text, event, definition, filter or condition changed, and a
  refactor adds no test (repo rule 6). The §3 step 1 rules check was not needed: nothing model-level
  changed. `controls_creature`, the local `controls` variable in `mtds/datalog_legality/legality.rs`,
  `RestrictionId("508.1a/controls")`, English CR/Oracle prose and behaviour-named tests keep their
  names; archive branch notes are append-only.

### Changed

- `refactor: first-person control and enter_tapped` (this commit): renamed the two delegate files
  (`mtds/arg_ref/controls.rs` -> `control.rs`, `mtds/card_definition/enters_tapped.rs` ->
  `enter_tapped.rs`), their `mod`/`pub use` indexes, the two shells, `card_text::enter_tapped()`,
  its two re-exports and every caller in vocabulary and rule-engine. 14 files, no new test.
  Gate: `just fmt` (two rustfmt line-wrap fixes applied first), `just clippy`, `just lint`,
  `just test` (1581 passed, 23 skipped). Zero failing tests, so the 3-run cap was not reached.

### Touched outside the home area

- `crates/vocabulary/**` is shared: public method names changed, no type, field, event, definition,
  card text or behaviour. Callers updated: `crates/vocabulary/mtds/condition/substitute_this.rs`,
  `crates/vocabulary/src/keywords/r702_14c_landwalk.rs`, `crates/rule-engine/src/statics/mod.rs`
  and `crates/rule-engine/__rules__/r110_5b_enters_untapped.rs`. The two rule-engine files belong to
  branch `verdigris-rule-engine` (crates/rule-engine/AGENTS.md); this is a mechanical caller update.
- `.opencode/skills/verdigris-style/SKILL.md` and `.opencode/skills/verdigris-vocabulary/SKILL.md`:
  four live snippets now use `control`. Left alone: `docs/MagicCompRules-20250919.txt`,
  `.opencode/skills/*/references/**`, `docs/branch-notes/archive/**`, and the historical note at
  `docs/branch-notes/verdigris-datalog.md:211` (prose, CR text and history, not code snippets).
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; lint banners show the same 8 rule-engine and 4 vocabulary relaxations.

### Heads-up for other branches

- The old names no longer exist: out-of-tree callers must use `ArgRef::control(filter)`,
  `card_text::enter_tapped()`, `CardDefinition::enter_tapped()` and `with_enter_tapped()`. No alias
  was added.
- Test names containing `enters_tapped` (e.g. `card_macro_accepts_an_enters_tapped_replacement`)
  describe the printed behaviour, not the method; they were deliberately left unchanged.

## 2026-12-04

### Agreed with the user

- Job S1: decision (A) — `whenever` will always take a closure (`whenever(trigger, |roles| effect)`,
  `|_|` when unused). This job types the trigger side only; S2 sweeps the cards and changes
  `whenever` itself. No behaviour or printed-text change here. Internal names `RoleSet`, `NoRoles`,
  `TypedTrigger`, `EffectArg`, `TriggerEventArgs`, `ArgRef::TriggerArg` and `<Event>Roles` were
  already approved by the orchestrator.
- Red-first rule relaxed to a compile-level check as the job directs: extend the existing
  `mtds/filter/provided.rs::test_usage` with a typed `&` case, not a new scenario test (refactor).

### Changed

- Typed shared definitions: all 14 `src/definitions/*.rs` consts are `logic::Definition<E>` for their
  one backing event; `default()` stays erased. `Definition<E> & Condition` and
  `Definition<E> & Definition<F>` keep `E`; `|` erases to `Definition` (`NoRoles`).
- Trigger constructors (`Filter::provided`, `This::provided`, `You::provided`, `YOU.cast`,
  `Players::cast`, `BeginningOf::of`) return `TypedTrigger<E>`, which converts to the old
  `terms::Trigger` / `TriggerEvent`; event-role handles derive `Default` in `event-derive`.
- `DEFINITIONS` is now a `LazyLock<Vec<Definition>>` (erased copies) because const-context drop
  rules forbid erasing a typed const in place; ids/defaults are unchanged.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1581 passed, 23 skipped).
  Report: `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-S1.md`.

### Touched outside the home area

- `crates/parser/mtds/ability_line/trigger_event.rs`: six parser branches and three test literals
  convert the typed triggers back to `terms::TriggerEvent` at the parser boundary. Forced by the
  `provided` signature change; the parser crate is not in this job's leash and had to be edited for
  the workspace to compile.
- `crates/rule-engine/src/rules/rules.rs` and `mtds/rules/defines.rs`: `Rules::defines` is generic
  over the definition's role set and erases a clone for `eval`.
- `crates/rule-engine/src/stack/trigger_queue.rs`: one test literal adds `.into()`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; lint banners show the same 8 rule-engine and 4 vocabulary relaxations.

### Heads-up for other branches

- `vocabulary::DEFINITIONS` changed from `pub const &[Definition]` to
  `pub static LazyLock<Vec<Definition>>`; `.iter()` still works, but `const` users must adapt.
- `Rules::defines` now takes `&Definition<D>` for any `RoleSet`; out-of-tree callers passing
  typed definitions compile without an explicit erasure.
- S2 must change `whenever`/`at`/`when` to closure-only and sweep every card. The compile-level
  test in `mtds/filter/provided.rs::test_usage` shows both target lines compile unannotated with
  `whenever_roles` today.

### Job S2 (decision A) — closure-only trigger words

- `card_text::{whenever, when, at}` and the `CardDefinition` forwarders now take
  `(impl Into<TypedTrigger<E>>, impl FnOnce(E::Handle) -> Effect)`; `whenever_roles` is deleted.
  The closure still runs once at card-build time; the stored `TriggeredAbility` is unchanged.
- Swept all 44 Rust call sites (keywords, reference cards, rule-engine fixtures, parser and tests)
  plus code snippets in `.opencode/skills/**` and `docs/**` (not `docs/branch-notes/archive/**`).
  Exalted uses `|attack| attack.attacker().get(..)`, every unused role uses `|_|`; prowess now
  writes `YOU.cast(noncreature_spell())` and Waylay uses `TypedTrigger::beginning_of_next_cleanup()`.
- `TypedTrigger<NoRoles>` now has concrete `From` impls for plain `TriggerEvent` and `Trigger`, and
  `NoRoles::Handle` is `NoRoles` instead of `()` so clippy's `ignored_unit_patterns` accepts `|_|`.
- Gate green: `just fmt`, `just clippy`, `just lint`, `just test` (1581 passed, 23 skipped).
  Report: `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-S2.md`.

### Heads-up for other branches (S2)

- Any out-of-tree caller of `card_text::whenever`/`when`/`at` or `CardDefinition::{at,when,whenever}`
  must pass a closure; a plain `Effect` no longer compiles. `whenever_roles` no longer exists.
- Plain `TriggerEvent`/`Trigger` triggers infer `TypedTrigger<NoRoles>`; an event-role closure
  needs a typed trigger (e.g. `subject.provided(DEFINITION)`), no type annotations in card text.
- `NoRoles::Handle` changed from `()` to `NoRoles`; out-of-tree code binding the handle to `()`
  must use `NoRoles`.

## 2026-12-04

### Agreed with the user

- 5a was dropped by the orchestrator: flanking (702.25a) triggers once per blocker on that
  blocker's own `DeclareBlocker` event, not on `BecomeBlocked`; the closure's role is the blocker.
- Mtenda Herder is the fixture, verified on Scryfall (`{W}`, Human Scout 1/1, reminder text
  "Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1
  until end of turn.").

### Changed

- (this commit): `feat: add flanking keyword with blocker role`. New
  `keywords/r702_25a_flanking.rs` with the CR 702.25a/b quotes and one `whenever` ability on
  `BLOCK_A_CREATURE`; the subject is a creature without flanking that is blocking THIS, and the
  effect uses the event's BLOCKER role to give it -1/-1.
- Red first: extended the existing `a_blocker_triggers_then_grows_once_the_trigger_resolves` with
  a Mtenda Herder / Grizzly Bears scenario (2/2 -> 1/1) and a second scenario where the blocker
  also has flanking (no trigger). The first run failed on `trigger_sources().len() == 1` (0 found).
- Updated the stale note in `r509_3b_r509_3f_blocks_a_creature.rs` and ticked 702.25 in
  `docs/KEYWORDS.md` (25 / 187).
- Gate: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area

- `crates/vocabulary/src/testing/cards/mod.rs` and `crates/vocabulary/src/testing/mod.rs` (two
  extra files): register and re-export the new reference card so the rule-engine test can name
  `vocabulary::testing::MTENDA_HERDER`. Vocabulary is shared by every branch.
- `crates/rule-engine/__rules__/r509_3b_r509_3f_blocks_a_creature.rs`: doc-only note update.
- `docs/KEYWORDS.md`: documentation checklist.

### Heads-up for other branches

- New public API `keywords::flanking()`. It is deliberately not added to the `card_text::keywords`
  re-export list (outside the leash), so card fixtures call `keywords::flanking()` qualified.
- The vocabulary `REFERENCE_CARDS` registry does not list Mtenda Herder (leash limit); add it in a
  follow-up if parser-fixture coverage is wanted. The card itself builds and is used by the test.
- Flanking's condition uses `points_to::<Blocking>(THIS)` in the trigger subject rather than
  `is(THIS).of(BLOCKED_CREATURE)`: `THIS` resolves against the `AbilityContext` used to evaluate a
  trigger's subject, not against the triggering event, so the direct `is` form is always false.

## 2026-12-04

### Agreed with the user

- FL2 (orchestrator brief): flanking must trigger on THIS block event's attacker, so a blocker
  that blocks Mtenda Herder and another attacker via High Ground triggers flanking only for the
  block of the Herder. The brief permits rule-engine files only if the condition needs engine
  support (max 2).

### Changed

- (this commit): `fix: flanking triggers on the block of this creature (702.25a)`. The keyword now
  writes `(creature() & !with(flanking())).provided(BLOCK_A_CREATURE & is(THIS).of(BLOCKED_CREATURE))`
  with the blocker-role closure; RED first: the High Ground scenario found 0 triggers instead of 1.
- `Rule-engine support (1 file)`: `mtds/trigger_queue/push_provided.rs` evaluates a trigger's
  definition against a new `vocabulary::logic::EventWithSource` view, so `THIS` in a definition
  condition resolves to the ability's source while event roles still resolve from the event. The
  subject check and the stored `TriggerEventArgs` still use the original event/context.
- Registry hygiene: Mtenda Herder added to `REFERENCE_CARDS`; `SCOUT` subtype constant added and
  exported (Mtenda Herder's type line now uses it); `flanking()` re-exported in
  `card_text::keywords`. Gate: `just fmt`, `just clippy`, `just lint`, `just test`
  (1583 passed, 23 skipped). Report:
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-FL2.md`.

### Touched outside the home area

- `crates/vocabulary/src/keywords/r702_25a_flanking.rs`, `constants.rs`, `lib.rs`, `logic/mod.rs`,
  new `logic/event_with_source.rs`, `card_text/keywords.rs`, `testing/cards/all_cards.rs`,
  `testing/cards/mtenda_herder.rs`: shared crate, additive only; all changes listed above.
- `crates/rule-engine/__rules__/r509_1i_r509_2a_r509_3a_r509_3c_blocker_triggers.rs`: new
  behaviour-named test (event-based flanking trigger with a dual blocker). The original flanking
  test was left unchanged because clippy's `too_many_lines` (deny) rejects an extended version.

### Heads-up for other branches

- New public API `vocabulary::logic::EventWithSource<E>`: a check-time event view that adds the
  ability's source as `AbilityContext::SPELL_OR_ABILITY`. Its `args()` is the wrapped event's args
  (the source is not enumerated); do not store it as a trigger snapshot — `push_provided` still
  snapshots the original event.
- Trigger definitions can now use `THIS` in a condition (e.g. `is(THIS).of(BLOCKED_CREATURE)`);
  previously such a condition always evaluated false. Existing definitions are unchanged.
- `flanking()` is now also available bare from the prelude via the `card_text::keywords`
  re-export; `keywords::flanking()` still works.

## 2026-12-04

### Agreed with the user

- Job E1 is Option 2 stage 1 of the persist plan: land only the two reusable seams (last-known
  counters and an object counter condition). No keyword, no zone-move effect, no new card fixture.
- Card-facing form chosen: reuse `counters(K).of(<role>).is(V)` (existing `card_text::conditions`
  builder) and let the same condition atom answer for a player or an object; no persist-only helper
  and no vocabulary change.

### Changed

- (this commit): `feat: last-known counters and an object counter condition`.
  - `zones::LastKnown` is now a named struct with `#[deref] characteristics` (so every existing
    caller keeps working) plus a frozen `counters::Counters` snapshot; `freeze_last_known` writes it
    when `LeftZone` is added.
  - `mtds/rules/eval_player_value.rs` answers `counters(K)` on a non-player entity from
    `LastKnown.counters` first, then the live component, so `THIS` on a dead creature reads LKI.
  - Red first: extended `test_last_stand_uses_last_known_power` with Battlegrowth (+1/+1 counter),
    an LKI power assertion (1/1 -> 2/2) and the new counter condition on the dead creature's LKI.
    The new assert failed at `r603_6c...:225` before the engine change and passed after it.
  - Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1583 passed, 23 skipped). Report:
    `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-E1.md`.

### Touched outside the home area

- `crates/rule-engine/src/zones/__basic__/components.rs`, `src/zones/__bevy_systems__/freeze_last_known.rs`,
  `mtds/rules/eval_player_value.rs`, `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`: owned by
  `verdigris-rule-engine`; changed under the E1 leash. `LastKnown` is read by every branch.
- No `crates/vocabulary` file, `lele.toml`, `clippy.toml` or justfile was changed.

### Heads-up for other branches

- `LastKnown` is no longer a tuple newtype. Construct it with
  `LastKnown { characteristics, counters }`; field access through deref (`last_known.power_toughness`,
  `.colors`, `.keywords`) is unchanged.
- `rules::counters(K).of(<object role>).is(V)` now evaluates on objects as well as players; on an
  object that has left its zone it reads the frozen LKI snapshot, not the live `Counters` component.
- Known limit recorded in the report: if 704.5q cancels counters in the *same* SBA pass that kills
  the permanent, `freeze_last_known` runs at the start of the next pass and sees post-cancellation
  counters, where 704.8 requires pre-SBA values. A pre-SBA snapshot source is a follow-up, not in E1.

## 2026-12-04

### Agreed with the user

- Job E1b closes the 704.8 limit recorded in E1 §5: LKI for a permanent that leaves the battlefield
  during a state-based-action pass must come from the game state before any of that pass's SBAs.
- Leash limited the change to rule-engine LKI/SBA scheduling files, one test and this branch note;
  no card, keyword, vocabulary block, fixture, `lele.toml` or config change.

### Changed

- (this commit): `fix: state-based actions use pre-SBA last known information (704.8)`.
  - New `zones::LastKnownBeforeStateBasedActions` resource holds a `HashMap<Entity, LastKnown>`
    of each battlefield permanent's characteristics and counters, refreshed at the start of every
    `StateBasedActions` pass before 611.3a/layers.
  - New `freeze_last_known_after_state_based_actions` freezes from that snapshot (then clears it)
    for permanents that gained `LeftZone` in SBAs. The original `freeze_last_known` stays on the two
    `Update` registrations for objects that left outside SBAs.
  - Red first: `last_known_counters_are_from_before_state_based_actions` in
    `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs` (Grizzly Bears + Battlegrowth + Hateflayer
    wither damage: 704.5f death and 704.5q cancellation in the same pass). The +1/+1 LKI condition
    failed on `bcadd60f` and passes with the snapshot.
  - Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1584 passed, 23 skipped). Report:
    `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-E1b.md`.

### Touched outside the home area

- `crates/rule-engine/src/zones/` (`__basic__/resources.rs` new, `__basic__/mod.rs`, `mod.rs`,
  `__bevy_systems__/snapshot_last_known_before_state_based_actions.rs` new,
  `__bevy_systems__/freeze_last_known_after_state_based_actions.rs` new, `__bevy_systems__/mod.rs`),
  `crates/rule-engine/mtds/rules_plugin/add_last_known_systems.rs`, and
  `crates/rule-engine/__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`: owned by
  `verdigris-rule-engine`; changed under the E1b leash. `zones::LastKnown` and the new resource are
  public and readable by every branch.
- No `crates/vocabulary` file, `lele.toml`, `clippy.toml` or justfile was changed.

### Heads-up for other branches

- `zones::LastKnownBeforeStateBasedActions` is a new public Bevy `Resource` (a map from the old
  permanent entity to its pre-SBA `LastKnown`). It is initialized by `add_last_known_systems` and is
  only populated while the `StateBasedActions` schedule is running; don't read it from other sets.
- `StateBasedActions` now has two leading systems instead of one: a snapshot system and the
  snapshot-based LKI freeze, chained before 611.3a. The two `Update` `freeze_last_known`
  registrations are unchanged.
- Hateflayer 702.80b LKI tests, E1's Last Stand LKI test and deathtouch LKI test all stay green.

## 2026-12-04

### Agreed with the user

- Job E2 lands stage 2 of persist: ONE general zone-move effect `put(x).into(ZONE)` (no "Return"
  verb), reusing `zones::move_object` and the normal ETB path, with Unsummon as its first card.
- `.under(OWNER)` and `.with(counters)` were explicitly optional this job and are NOT carried yet;
  the BATTLEFIELD branch uses the 610.3c owner-control default and announces `Attempt<ETB>`.
- Leash: `crates/vocabulary/src/**`/`mtds/**`, rule-engine effect-performer/zone/rule files, tests,
  this note. Stop rule: a new engine concept beyond one EffectKind + its performer requires two
  options and a stop; none fired (the new `PutIntoZone` event is the performer's pipeline carrier).

### Changed

- (this commit): `feat: put(x).into(zone), the general zone-move effect (Unsummon)`.
  - `vocabulary`: `EffectKind::PutIntoZone { zone }`, `events::PutIntoZone { object, cause, zone }`,
    `put(object).into(zone)` with `PutEffect`/`PutObject`, and the Unsummon reference card.
  - `rule-engine`: performer arm → `AnyEvent::PutIntoZone`; new `__rules__/r400_3_put_into_zone.rs`
    reuses `zones::move_object` (non-battlefield) or announces `Attempt<EnterTheBattlefield>` after
    inserting `Controller(owner)` (battlefield); event registration, pipeline, registry id/args.
  - Red first: `doom_blade_destroys_a_green_creature` extended into
    `instant_spells_move_creatures_to_their_owners_corresponding_zones` (creature owned by P2,
    controlled by P1): failed on `game.moved(owned_bears).to(HAND).of(p2)` before the engine arm.
  - Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1588 passed, 23 skipped). Report:
    `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-E2.md`.

### Touched outside the home area

- All `crates/rule-engine` paths touched by this job (`__rules__/`, `src/rules/`, `mtds/`,
  `src/testing/`, `__legality_rules__/`) are owned by `verdigris-rule-engine` or its legality paths;
  changed under the E2 leash. No `lele.toml`, `clippy.toml`, justfile or hook was changed.
- `crates/vocabulary` is shared: every additive change is listed under `### Changed` above and in
  the report; no existing type signature was changed (only new variants, items and re-exports).

### Heads-up for other branches

- New shared names: `vocabulary::terms::EffectKind::PutIntoZone { zone }`,
  `vocabulary::events::PutIntoZone` (id `400.3/put-into-zone`, args `object`/`cause`, `zone` is not
  an `#[arg]`), `vocabulary::card_text::put`, `vocabulary::logic::{PutEffect, PutObject}`, and
  `testing::UNSUMMON`. Don't rely on `.under`/`.with` yet: they are E3 work.
- A BATTLEFIELD `put` enters under its owner's control and goes through the normal ETB pipeline
  (so ETB triggers/replacements apply), but no card reaches that branch yet; it is untested until
  E3 adds persist. Replacement conditions cannot yet ask about the destination zone.

## 2026-12-04

### Agreed with the user

- Persist uses the user-decided syntax
  `when(THIS.provided(DIE).if_(counters(MINUS_ONE_MINUS_ONE).of(THIS).is(exactly(0))),
  |died| put(died.new_object()).into(BATTLEFIELD).under(OWNER).with(MINUS_ONE_MINUS_ONE.counters(1)))`.
- `OWNER` is the moved object's owner, resolved at rule time (`OwnerOf(PutIntoZone::OBJECT)`).
  `.with` takes the card-text counter template, so fixtures keep their Oracle spelling.
- The E2 pipeline-order fix (PutIntoZone resolver before the ETB resolver) is bundled into this
  commit: without it the `Attempt<EnterTheBattlefield>` written by `r400_3` was never read.
- The orchestrator chose Option 1 for the E3 retry (fix assertion, doc, counter spelling, deref).

### Changed

- `feat: persist (702.79a)` (this commit): `persist()` keyword (702.79a), `OWNER`, `Effect::under` /
  `Effect::with`, `EffectKind::PutIntoZone { zone, under, counters }` and the matching event fields,
  `CounterTemplate -> CounterAmount` conversion for fixed counts, `ELF` subtype const, real Safehold
  Elite fixture (both crates), and a red-first extension of `spore_crawler_draws_a_card_when_it_dies`
  (dies without a counter → returns under its owner's control with one -1/-1 counter, dies again →
  stays in the graveyard). Also generalised `r122_6a` to carry effect-supplied counters onto the new
  battlefield object and reordered the resolution pipeline. Gate: `just fmt`, `just clippy`,
  `just lint`, `just test` (1588 passed, 23 skipped). Report:
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-E3.md`.

### Touched outside the home area

- `crates/vocabulary/src/**`: shared additive keyword, consts, effect/event fields, conversion and
  reference-card wiring; every change is listed in the report.
- `crates/rule-engine/{__rules__,mtds,src}/**` and `__legality_rules__/event_args_tests.rs`: rule
  systems, pipeline, performer, preludes, fixtures and tests under the E3 leash. Legality paths are
  owned by this branch; the other rule-engine paths were changed under the job leash.
- No `lele.toml`, `clippy.toml`, justfile or hook was changed; the lint banner is unchanged.

### Heads-up for other branches

- `EffectKind::PutIntoZone` and `events::PutIntoZone` gained `under: ArgRef` and
  `counters: Vec<CounterAmount>`; existing `put(x).into(zone)` calls still compile and default to
  `OWNER` with no counters.
- `Effect::under` / `Effect::with` are no-ops on non-put effects.
- `CounterTemplate -> CounterAmount` reads the count only for `Amount::Fixed(n)`; variable counter
  amounts are not supported by "enters with counters" yet.
- `Attempt::<EnterTheBattlefield>::resolved_by(r110_1)` now runs *after* the PutIntoZone resolver;
  this fixes E2's previously untested battlefield-arrival path for every caller.


## 2026-12-04

### Agreed with the user

- Job 4 design preview adapted to the approved wording: `each(filter)` is written with the existing
  general `another_creature()` filter (`creature() & !source()`) instead of adding a `!THIS`
  operator, so "other" excludes the source exactly as `card_text/filters.rs` already does.
- Names (user preview, adapted): `EffectKind::Each(filter, Box<EffectKind>)` for the general
  "each [object filter] gets/does X" group effect, `logic::Each::{Players, Objects}`,
  `keywords::battle_cry()`, fixture `GOBLIN_WARDRIVER`. The keyword file is named
  `r702_91a_battle_cry.rs` (702.91b is quoted under `# Restates`) because VRDG003 requires every
  rule id in a file name to have its own implemented doc paragraph.

### Changed

- `feat: battle cry and each(filter) group effects` (this commit): general object-filter group
  effect (`each(filter).get(pt!(..))`), resolution-time expansion in `EffectPerformer::perform`
  (one `ModifyPowerToughness` event per matched permanent, so 611.2c captures a fixed set), real
  Goblin Wardriver fixture and battle cry keyword, and a red-first extension of
  `an_attack_trigger_waits_on_the_stack_then_pumps_the_attacker`. Gate: `just fmt`,
  `just clippy`, `just lint`, `just test` (1588 passed, 23 skipped). Report:
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-4.md`.

### Touched outside the home area

- `crates/vocabulary/src/**` is shared: new `EffectKind::Each`, `logic::Each::{Players, Objects}`,
  `From<Filter>/<You> for Each`, `From<Players> for Subject`, keyword + fixture + re-exports;
  `From<Each> for Players` and `From<Each> for Subject` were removed (the latter had no users after
  `Each` became an enum; `mtds/rules/eval.rs` tests now pass `Players` straight to `.of(..)`).
- `crates/rule-engine/mtds/effect_performer/perform.rs` is owned by `verdigris-rule-engine`;
  changed under the Job 4 leash. The three `mtds/rules/eval.rs` test call sites were adapted to the
  removed conversion. No `lele.toml`, `clippy.toml`, justfile or hook was changed; the banner is
  unchanged.

### Heads-up for other branches

- `EffectKind::Each(filter, inner)` is a new general effect kind. The performer expands it at
  resolution against the battlefield and the ability context, so nested effects that use a single
  `permanent_target` (get/gain keyword/become color/destroy/etc.) apply once per matching object.
  A group with nested follow-ups applies only the main kind per object.
- `logic::Each` is now an enum (`Players(logic::Players)` / `Objects(logic::Filter)`) and is no
  longer `Copy` or `Deref<Target = Players>`; callers that pattern-match or move it must adapt.
  `card_text::each(..)` still accepts anything `Into<logic::Each>` (Players, You, Filter), so
  `each(OPPONENT).draw(1)` is unchanged.
- `From<Each> for Subject` and `From<Each> for Players` are gone; `From<Players> for Subject`
  produces `Subject::Each(players)` for condition `.of(..)` calls.


## 2026-12-04

### Agreed with the user

- Job C (user decision): every counter in card text is written `N * COUNTER`. One `CounterAmount`
  type holds a `terms::Amount` (fixed or in-game); `Mul<CounterId>` is implemented for `u32`,
  `terms::Amount`, `terms::KeywordAmount` and `&terms::KeywordAmount`; `.on(who)` lives on that
  type. `CounterTemplate` and `CounterId::counters` are removed.

### Changed

- `refactor: one counter amount, written N * COUNTER` (this commit): rewritten card text for
  infect, wither and toxic; every struct literal replaced by `N * KIND` where permitted; the
  engine's fixed-count readers keep the old non-fixed fallback of 0; stale skill snippet updated.
  Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1587 passed, 23 skipped). Report:
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-C.md`.

### Touched outside the home area

- `crates/vocabulary/src/**` and `crates/vocabulary/mtds/**` are shared: `CounterAmount.count` is
  now `terms::Amount`, `CounterTemplate` / `CounterId::counters` / their delegate files and the
  `From<CounterTemplate>` impl are gone, plus three re-export/index lines.
- `crates/rule-engine/__rules__/r122_6a_enters_with_counters.rs` (owned by `verdigris-rule-engine`)
  reads `Amount::Fixed` at both `PutCounters` write sites; changed under the Job C leash.
- `crates/parser/{src/grammar/spell_line.rs,mtds/spell_line/gets_counters_phrase.rs,mtds/spell_line/targeted_rest.rs}`
  (owned by `verdigris-parser`): struct literals now use `count: n.into()`. `N * KIND` cannot be
  written here: the `clippy.toml` arithmetic allowance is crate-relative
  (`terms::counter_id::CounterId`) and only applies inside `crates/vocabulary`.
- `.opencode/skills/verdigris-rules-style/references/CHANGEABLE_RULES.md`: infect example now reads
  `(card_text::damage_amount() * counters::POISON).on(card_text::recipient())`.
- No `lele.toml`, `clippy.toml`, justfile or hook was changed; the lint banner is unchanged.

### Heads-up for other branches

- `terms::CounterAmount.count` is now `terms::Amount`, not `u32`. Code that needs the fixed count
  (printed "enters with", `.with(..)` on put) must read `Amount::Fixed`; `FromArg` /
  `Characteristic` still resolve to 0 there, exactly as the old `From<CounterTemplate>` did.
- Write counters in card text as `N * KIND` followed by `.on(who)` where a recipient is named.
  `CounterId::counters(..)`, `CounterTemplate` and `From<CounterTemplate> for CounterAmount` no
  longer exist; the `mtds/counter_id/` delegate folder was deleted.
- `Mul<CounterId>` is available for `u32`, `terms::Amount`, `terms::KeywordAmount` and
  `&terms::KeywordAmount`. Outside `crates/vocabulary` clippy still rejects the multiplication
  unless the user extends the crate-relative `arithmetic-side-effects-allowed` entry; parser
  therefore keeps struct literals with `count: n.into()`.
- The suite went from 1588 to 1587 tests: the `CounterId::counters` delegate's `test_usage` was
  removed with the API. No behaviour test was added or deleted.

## 2026-12-04

### Agreed with the user

- Undying mirrors persist exactly: the user-decided dies/intervening-if syntax
  `when(THIS.provided(DIE).if_(counters(PLUS_ONE_PLUS_ONE).of(THIS).is(exactly(0))),
  |died| put(died.new_object()).into(BATTLEFIELD).under(OWNER).with(1 * PLUS_ONE_PLUS_ONE))`.
  There is no 702.93b in the 2025-09-19 Comprehensive Rules; only 702.93a exists.
- Young Wolf is the real fixture ({G}, Creature — Wolf, 1/1, Undying), verified on Scryfall
  (`ed2ca825-b029-495f-83fc-54366229d417`); the CR's own 704.8 example uses the same card.

### Changed

- `feat: undying (702.93a)` (this commit): `undying()` keyword (702.93a), `WOLF` subtype const,
  real Young Wolf reference card and rule-engine fixture, and a red-first extension of the existing
  `spore_crawler_draws_a_card_when_it_dies` test (dies with no +1/+1 counter → returns under its
  owner's control with one +1/+1 counter, dies again → stays in the graveyard). RED on the first
  run (Young Wolf battlefield count 0 vs 1 with the keyword stubbed), GREEN after the body landed.
  Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1587 passed, 23 skipped). Report:
  `.local-run/orchestrator/2026-12-04-keyword-vocab-plan/report-U.md`.

### Touched outside the home area

- `crates/vocabulary/src/**`: shared additive keyword, `WOLF` constant and reference-card wiring;
  every change is listed in the report.
- `crates/rule-engine/{__rules__,src}/**`: prelude/keywords/cards re-exports, fixture registration
  and one test under the Job U leash.
- No `lele.toml`, `clippy.toml`, justfile or hook was changed; the lint banner is unchanged.

### Heads-up for other branches

- `undying()` is available from the vocabulary prelude and the rule-engine card-prelude; no new
  event, definition, filter, condition or effect kind was added, and no engine code changed.
- `WOLF` is a new public subtype constant (`205.3m/wolf`); existing subtype paths are unchanged.

## 2026-12-04

### Agreed with the user

- Job 1 is a refactor: every card-text verb counting objects/cards takes `impl Into<terms::Amount>`
  so keyword code passes `terms::KeywordAmount` directly; annihilator reads
  `DEFENDING_PLAYER.sacrifice(*n, permanent())` with no `u32::try_from(..)`. No behaviour, CR text,
  card, keyword effect or definition changed, so a refactor adds no test and no rules check was
  needed.
- `terms::KeywordAmount` stays `i32`; the existing clamping `From<KeywordAmount> for Amount`
  (`terms/amount.rs:13-16`) is kept. The four keyword constructors taking `n: i32` gain
  `debug_assert!(n >= 0, "keyword amount must be non-negative")`.
- Out of scope: `target(count, ..)`, `play_additional_lands`, `limit_draws_per_turn`,
  `logic/counters.rs`; no lint/clippy config, justfile or hook was changed.

### Changed

- `refactor(vocabulary): count verbs take impl Into<Amount>` (this commit): `EffectKind::Sacrifice.count`
  becomes `terms::Amount`; `card_text::sacrifice`, `ArgRef::sacrifice`, `Target::sacrifice`, and the
  `draw`/`discard`/`mill` methods on `Target`, `You` and `Each` take `impl Into<terms::Amount>`;
  annihilator passes `*n`; one mechanical performer line mirrors Draw's `amount(..)` bridge.
  Gates: `just fmt`, `just check-crate vocabulary`, `just t annihilator` (0 matching tests),
  `just t sacrifice` (11 passed), `just t declared_creatures_become_attacking` (1 passed, the test
  that actually exercises annihilator). Full suite is the orchestrator's gate.

### Touched outside the home area

- `crates/vocabulary/src/**` is shared: 10 files (effect kind, four verb wrappers, four keyword
  files, one test literal); every change is listed in the report. No card, fixture, event,
  definition or prelude changed.
- `crates/rule-engine/mtds/effect_performer/perform_card_effects.rs` (owned by
  `verdigris-rule-engine`): one line — `SacrificeRequest.count` now uses the performer's existing
  `amount(..)` closure, exactly as Draw/Mill/Discard already do. `SacrificeRequest.count` stays `u32`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; the lint banner shows the same four vocabulary relaxations, none new.

### Heads-up for other branches

- `EffectKind::Sacrifice.count` is now `terms::Amount`, not `u32`: fixed-count readers must match
  `Amount::Fixed` (or use the performer's `amount(..)` closure). Out-of-tree code reading or
  constructing that field must adapt; downstream `SacrificeRequest.count` is unchanged.
- The public verb signatures above now take `impl Into<terms::Amount>`; existing calls with `u32`
  literals still compile unchanged. `card_text::draw`/`mill`/`discard` already had this signature.
- `just check-crate verdigris-vocabulary` is rejected by this repo's justfile (`justfile:47`);
  the supported name is `just check-crate vocabulary`. `just t annihilator` matches no test name;
  the annihilator behaviour is covered by `declared_creatures_become_attacking`.

## 2026-12-04

### Agreed with the user

- Job 2 (orchestrator decision): keyword `abilities` lists use a declarative `modifications![a, b]`
  macro that expands to `vec![terms::Modification::from(a), ...]`; `whenever`'s return type and
  `CardDefinition::triggered` (`crates/vocabulary/src/logic/card_definition.rs:58`) stay unchanged.
  The macro mirrors `pt!`/`cost!`: `#[macro_export]` in `src/card_text/macros.rs`, re-exported from
  `src/prelude.rs:37`. No CR text, card, definition, keyword behaviour or engine code changed, so
  this refactor adds no test and needed no rules check.

### Changed

- `refactor(vocabulary): modifications! macro for keyword abilities` (this commit): added the
  exported `modifications!` macro and its prelude re-export, replaced all 31 keyword `vec![ ... ]`
  ability lists with `modifications![ ... ]`, and dropped the nine `.into()` calls on
  `whenever`/`when` results (prowess, bushido, afflict, annihilator, flanking, undying, persist,
  exalted, battle cry). `grep -rn '\.into()' crates/vocabulary/src/keywords` is now empty.
  Gates: `just check-crate vocabulary`, `just fmt`, `just t keyword` (54 passed, 1556 skipped);
  the full suite runs on pre-push.

### Touched outside the home area

- `docs/branch-notes/verdigris-datalog.md` (this entry) only. Every code change is under
  `crates/vocabulary/src/**`; no rule-engine, parser, UI, `lele.toml`, `clippy.toml` or justfile
  changed. The lint banner shows the same four vocabulary relaxations, none new.

### Heads-up for other branches

- `vocabulary::modifications!` is a new exported macro, available bare from the prelude: it accepts
  a comma-separated list (optional trailing comma) of anything convertible into
  `terms::Modification`, including `terms::TriggeredAbility`, and returns `Vec<terms::Modification>`.
- Keyword ability lists now read without `.into()`; no public type, field or method signature
  changed, so no downstream caller needs an edit. `enchant` still supplies `Vec::new()` directly
  (it has no `abilities` list).

## 2026-12-04

### Agreed with the user

- Job 3 (decided with the user): a keyword's `abilities` fn receives its typed params directly, so
  no keyword file calls `keyword.params::<..>()` or `map_or_else(Vec::new, ..)`. `from_plain` takes
  `fn() -> Vec<Modification>`; `from_params<P>` takes `fn(&P) -> Vec<Modification>` and downcasts
  its stored params once, inside the core (`logic/keyword.rs`). `params::<P>()` stays: the enchant
  filter reader (`mtds/card_definition/enchant.rs:7`) and rule-engine tests still use it.
  The `KeywordAmount`, `LandwalkFilter` and `EnchantFilter` newtypes are out of scope. Refactor:
  no new test, only the existing `keyword.rs` `test_usage` updated to the new API.

### Changed

- `refactor(vocabulary): keyword abilities take typed params` (this commit): `Keyword.abilities`
  is now a private `KeywordAbilities` alias for
  `Arc<dyn Fn(&dyn KeywordParams) -> Vec<Modification> + Send + Sync>`; `from_plain` wraps its
  `fn()` and `from_params` wraps a downcast to `P` (impossible mismatch returns `Vec::new()`, no
  panic). `abilities()` passes `self.params.as_ref()`; equality/hash/Debug remain id + params.
  All 26 plain keyword files use `fn abilities()`; landwalk takes `&LandwalkFilter`, and the four
  amount keywords take `KeywordAmount` by value with a `|n| abilities(*n)` bridge at the
  `from_params` call site (clippy `trivially_copy_pass_by_ref` forbids the decided `&KeywordAmount`
  shape). Ten test helpers now pass `Vec::new` instead of `|_| Vec::new()` (clippy
  `redundant_closure` also rejected `|| Vec::new()`).
  Gates: `just check-crate vocabulary`, `just fmt`, `just clippy`, `just lint`, `just t keyword`
  (54 passed, 1556 skipped), plus focused tests for the affected keywords (21 passed).

### Touched outside the home area

- `crates/vocabulary/**` (shared): `logic/keyword.rs`, 32 keyword files, 7 `mtds` test helpers and
  3 `logic` test helpers. No CR text, card, fixture, event, definition or prelude changed.
- `crates/rule-engine/__legality_rules__/event_args_tests.rs` (home area): one test literal,
  `|_| Vec::new()` → `Vec::new`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; every lint banner shows the same relaxations, none new.

### Heads-up for other branches

- `Keyword::from_plain` now takes `fn() -> Vec<Modification>` (no parameter); `from_params` still
  takes the params value plus `fn(&P)`. Existing calls passing `|_| Vec::new()` to `from_plain`
  must become `Vec::new`. Out-of-tree code reading `keyword.abilities()` is unchanged.
- The `KeywordAmount` abilities fns take the amount by value; the keyword files bridge with
  `|n| abilities(*n)`. This is a linter-forced deviation from the agreed `&KeywordAmount` shape,
  not a behaviour change.
- `Keyword::params::<P>()` is kept and still downcasts the stored params, so enchant-filter readers
  and tests continue to work.

## 2026-12-04 — rename combat damage step definitions

- `FIRST_COMBAT_DAMAGE_STEP` → `FIRST_STRIKE_DAMAGE_STEP` (id `510.4/first-strike-damage-step`),
  `ASSIGNS_AGAIN` → `REGULAR_DAMAGE_STEP` (id `510.4/regular-damage-step`); files renamed to match.
  Pure rename, no behaviour change.

### Heads-up for other branches

- Uses of the old constant names in `crates/rule-engine/__rules__/r510_4_combat_damage_steps.rs`
  and keyword files must use the new names.

## 2026-12-04 — one-shot effects have Instant duration

### Agreed with the user

- Decision: add `terms::Duration::Instant` (CR 610.1: a one-shot effect does something just once
  and has no duration) and use it for every vocabulary effect constructor that does NOT create a
  continuous effect. Continuous constructors keep `UntilEndOfTurn` in this job; a later job makes
  their duration explicit. Refactor: no new test, only existing test literals updated.

### Changed

- `refactor(vocabulary): one-shot effects have Instant duration` (this commit): 19 one-shot
  constructors in `card_text/effects.rs`, plus `put_effect`, `arg_id::exile`,
  `DealsDamage::to`, the `get` constructor for non-continuous `Gets` kinds, and the one-shot
  test literals in `you::may`, `effect::to`, `effect_deals_damage` and two rule-engine tests.
  `get` now picks `UntilEndOfTurn` for `ModifyPowerToughness`/`GainKeyword`/`BecomeColor` kinds
  and `Instant` otherwise. Continuous constructors `gain`, `become_color`, `regenerate`,
  `double_power` keep `UntilEndOfTurn`. No behaviour change: `logic::Effect.duration` is read
  only by `mtds/effect_performer/perform_continuous_effects.rs:24` for `ModifyPowerToughness`.
  Gates: `just check-crate vocabulary`, `just fmt`, `just clippy`, `just lint`, focused
  `just t` (73 passed).

### Touched outside the home area

- `crates/vocabulary/**` (shared): `src/terms/duration.rs` (new enum variant — a type every
  crate reads), `src/card_text/effects.rs`, `src/logic/put_effect.rs`,
  `src/terms/effect_deals_damage.rs`, `mtds/arg_id/exile.rs`, `mtds/you/may.rs`,
  `mtds/effect/to.rs`.
- `crates/rule-engine/__legality_rules__/arg_id_tests.rs` (home area) and
  `crates/rule-engine/mtds/effect_performer/resolve_effect_inputs.rs`: one test literal each.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile
  or hook changed; every lint banner shows the same relaxations, none new.

### Heads-up for other branches

- `terms::Duration::Instant` is new and re-exported as `effects::Duration::Instant` by
  `crates/rule-engine/src/effects/mod.rs:16`. There is no vocabulary→engine conversion function
  and no exhaustive `match` on `Duration`; cleanup, combat and static-effect rules use equality
  checks, so `Instant` falls through without changing their behaviour.
- `get(PowerToughness)`, `gain`, `become_color`, `regenerate` and `double_power` still carry
  `UntilEndOfTurn` by decision; a later job makes continuous durations explicit. Callers reading
  `Effect.duration` for a one-shot effect must not: nothing in the engine does today.

## 2026-12-04 — resolving get/gain must state a duration

### Agreed with the user

- A resolving `get` / `gain` / `become_color` that creates a continuous effect must state its
  duration as the Oracle text does; omitting it is a compile error. `logic::Lasting` is the builder
  for such an effect, with only `until_end_of_turn()` / `until_end_of_combat()` returning an
  `Effect`. One-shot counter `get` keeps no duration. Static `All::gain` / `All::get_pt` are
  untouched. Refactor: no new test, only existing call sites and assertions updated.

### Changed

- `refactor(vocabulary): resolving get/gain must state a duration` (this commit): added
  `src/logic/lasting.rs` (`logic::Lasting`, CR 611.2/611.2a/611.2b), moved `until_end_of_combat`
  off `Effect` onto `Lasting`, gave `logic::Gets` an associated `Output` and a `build` step, and
  propagated the output through every `get` wrapper. `gain` and `become_color` return `Lasting`.
  Every resolving call site in `crates/vocabulary`, `crates/parser` and `crates/rule-engine` now
  states its duration; counter gets are unchanged. Gates: `check-crate vocabulary`, `fmt`,
  `clippy`, `lint`, two focused `just t` runs (98 + 11 passed) green; pre-push runs the full suite.

### Touched outside the home area

- `crates/vocabulary/**` (shared): `src/logic/lasting.rs` (new type every caller of `get` sees),
  `src/logic/{mod,effect,gets,each,target,you}.rs`, `src/card_text/effects.rs`,
  `src/terms/{this,arg_ref,power_toughness,counter_amount}.rs`, `mtds/arg_ref/get.rs`,
  `mtds/effect/{mod,until_end_of_combat}.rs`, five keyword files, nine test cards and two tests.
- `crates/parser/**` (other branch's home, mechanical call-site updates only): five files.
- `crates/rule-engine/src/testing/__fixtures__/cards/**`: six keyword/spell fixtures.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile
  or hook changed; the lint banners show the same pre-existing relaxations.

### Heads-up for other branches

- `card_text::get(PowerToughness)`, `card_text::gain`, `card_text::become_color`,
  `THIS/ArgRef/YOU/Target/Each::get`, `Target::gain` and `Target::become_color` now return
  `logic::Lasting`, not `logic::Effect`. New call sites must end with `.until_end_of_turn()` or
  `.until_end_of_combat()`; `get(CounterAmount)` still returns `Effect` and takes no duration.
- `Effect::until_end_of_combat` was removed; use `Lasting::until_end_of_combat`. There is no
  `From`/`Into<Effect>` for `Lasting` (only `From<Effect>` for `Lasting`), so forgetting a duration
  is a type error. `Lasting` is re-exported at `logic::Lasting`.

## 2026-12-04 — CreateTokens is a one-shot effect

- `crates/rule-engine/src/effects/__basic__/card_text.rs` `creates`: duration `UntilEndOfTurn` → `Instant`
  (CR 610.1), completing the one-shot duration change. No behaviour change.

### Touched outside the home area

- `crates/rule-engine/src/effects/__basic__/card_text.rs` (one literal).

## 2026-12-04 — trample 702.19d characterization and same-step scenario

### Agreed with the user

- Job 7a is tests and notes only: no production change. The GREEN test guards the trample refactor
  that follows; it characterizes current behaviour, it is not a red-first fix.
- The plan's RED step in §4 was ignored: a Raging Goblin cannot block two attackers (CR 509.1a), so
  the 702.19b same-step-damage scenario is written as a realistic ignored MockGame test instead
  (repo rule 7). Verified by grep that no fixture can block an additional creature.
- Existing trample tests checked first (repo rules 6/8): `trample_assigns_excess_damage_to_the_defending_player`,
  `trample_assigns_excess_damage_past_two_blockers_to_the_defending_player` and
  `deathtouch_assigns_one_damage_to_a_blocker_and_tramples_the_rest` (same file, previously at
  :315, :355, :401). None reaches "attacker blocked, blocker gone before damage".
- The characterization test casts a real Lightning Bolt off a Mountain: unspent mana empties at a
  step start (500.4), and the defending player keeps priority after declaring blockers (117.3c), so
  preloaded mana plus an immediate cast by the active player is rejected.

### Changed

- `test(rule-engine): trample 702.19d characterization and same-step scenario` (this commit):
  added `trample_with_no_blockers_left_assigns_all_damage_to_the_defending_player` (GREEN: Garruk's
  Companion blocked by Raging Goblin, Lightning Bolt removes the blocker after blockers, life 17,
  blocker in the graveyard) and ignored
  `trample_counts_damage_from_another_creature_in_the_same_damage_step` (one 2/2 blocker of a 1/1
  and a 3/3 trampler, CR 702.19b's own example, expected life 18), plus a `# Notes` section on the
  trample keyword quoting the unmodelled 702.19b words and naming 702.19c/e/f as unmodelled.
  Gate: `just t trample` (4 passed, 1 ignored; the three pre-existing trample tests stay green),
  `just fmt`, `just clippy`, `just lint` green.

### Touched outside the home area

- `crates/rule-engine/__rules__/r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage.rs`:
  test-only changes in a file owned by `verdigris-rule-engine`, added under this job's leash.
- `crates/vocabulary/src/keywords/r702_19b_r702_19d_trample.rs`: doc-comment `# Notes` only; the
  crate is shared by every branch, no behaviour or public API changed.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; both lint banners show only the pre-existing relaxations.

### Heads-up for other branches

- No production code changed: the keyword's `abilities()` body, `blocked_damage_ext.rs` and the
  combat-damage systems are untouched. The next job can refactor trample against these tests.
- `trample_counts_damage_from_another_creature_in_the_same_damage_step` is ignored until a blocker
  that can block an additional creature exists; when un-ignored it should be RED (life 19 vs 18)
  until same-step assignments are counted toward lethal.
- The trample keyword doc now records three known differences from the CR (planeswalker/battle
  targets, same-step damage, trample over planeswalkers); no rule file was renamed.

## 2026-12-04 — each(..).is_assigned(..) condition and proposed-split eval

### Agreed with the user

- Job 7b adds only the vocabulary building block and its engine evaluation. The trample keyword file,
  `blocked_damage_ext.rs`, `assigned_damage.rs` and `actions/__basic__/structs.rs` stay untouched.
- Orchestrator corrections to the read-only plan override it: no `CombatDamageAssignments` resource,
  no `AssignedAtLeastRemainingToughness`, no `AmountIsExcess`/`excess_damage_for`/`EXCESS`, and the
  ignored same-step test stays ignored. The gate is one
  `.once(each(creature_blocking(THIS)).is_assigned(LETHAL_DAMAGE))` condition evaluated against the
  attacker's own proposed `(target -> amount)` assignments, not against a resource written later by
  `deal_assigned_combat_damage`.
- `answers.eval`'s public signature is unchanged: the proposal travels through a new
  `answers.eval_with_proposal(.., proposal)` method, so every existing caller is behaviour-preserving.
  Without a proposal, `EachAssigned` is false (conservative); over an empty match set it is true
  (CR 702.19d).

### Changed

- `feat(vocabulary): each(..).is_assigned(..) condition evaluated against the proposed split`
  (this commit): `logic::Condition::EachAssigned(Box<Filter>, DefinitionRef)` with `unsupported`,
  `bind` and `substitute_this` arms; `each(filter).is_assigned(definition)`, `creature_blocking(who)`
  and `attacked_by(THIS)` sugar exported through the prelude. In the rule engine, `eval.rs`'s match
  moved to `mtds/rules/eval_with_proposal.rs` and now threads an optional proposal map to
  `eval_each_assigned`, which builds one `AssignCombatDamage` per matching object (amount from the
  proposal, default 0) and asks `answers.defines`, so deathtouch still widens lethal damage.
  Gates: `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`, `just fmt`,
  `just clippy`, `just lint`, 41 new/touched unit tests, `just t trample` (4 passed; the ignored
  same-step test is hidden by nextest's default filter).

### Touched outside the home area

- `crates/rule-engine/mtds/rules/{eval.rs (deleted; tests moved to eval_with_proposal.rs),
  eval_with_proposal.rs (new), eval_each_assigned.rs (new), mod.rs}` and
  `crates/rule-engine/src/rules/rules.rs` are owned by `verdigris-rule-engine`: added under this
  job's explicit leash, with this note. No `__rules__/` file changed.
- `crates/vocabulary/**` is shared by every branch; additions are small and additive, no existing
  variant, signature or behaviour changed.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; both lint banners show only pre-existing relaxations.

### Heads-up for other branches

- New public API: `rules::Rules::eval_with_proposal(condition, event, viewpoint,
  Option<&HashMap<Entity, u32>>)` and `pub(crate) Rules::eval_each_assigned(..)`. `answers.eval`
  and `answers.legal` keep their signatures and pass no proposal.
- The keyword/validator wiring is deliberately NOT done here. When the next job makes trample ask
  the keyword, the proposal must reach the two procedural paths that evaluate `Allow.when`:
  `mtds/rules/waived.rs:15` and `mtds/datalog_legality/untranslated_waiver.rs:32` both call
  `answers.eval(..)` with no proposal. Without changing those two call sites (or making the map a
  resource), `EachAssigned` will evaluate false during `answers.legal`.
- `creature_blocking(who)`, `attacked_by(THIS)` and `each(..).is_assigned(..)` are new public names
  decided by the orchestrator; the keyword file will use them in the next job.

## 2026-12-04

### Agreed with the user

- 702.19b is stated by the trample keyword's `Allow.when`; the validator asks `answers.legal` with
  the proposed split instead of reading ad-hoc choice fields. The keyword rewrite and validator
  rewiring are one commit, because the keyword alone would be decoration over the old gate.
- The 510.1c restriction id is stamped on `CantRestriction` by `.citing(..)` in
  `card_text::assign_combat_damage()` and read from `MayPermission` by `.to(..)`: the keyword
  spells only the CR condition, not the id. `RestrictionId::UNSET` avoids an `Option` fall-back.
- `each(..).is_assigned(..)` takes `impl Into<logic::DefinitionRef>`, so the keyword passes the
  glossary constant `LETHAL_DAMAGE` directly; a combined definition maps to `DefinitionRef::NEVER`.
- The first push was rejected by the pre-push full suite because 510.1d blocker-direction choices
  were run through the 510.1c restriction; the orchestrator authorised the fix in this same commit.
- Job 7b's open question is resolved as option (a): thread an optional proposal through the two
  procedural `Allow.when` paths; `answers.legal(event)` keeps working with no proposal.

### Changed

- `refactor(trample): keyword states 702.19b; validator asks the rules` (this commit): trample now
  emits `Allow { holder: SOURCE, when: attacked-by-target & each-blocker-is-assigned-lethal }`;
  `MayPermission::to(..)`/`MayTo::once(..)` replace `.past(..)`/`.if_target_is(..)`; 702.19d is the
  empty-set case of `once`. `Rules::legal_with_proposal`, the `waived`/`illegal_reasons`/
  `untranslated_waiver` proposal parameters, and validator rewiring replace `trample_defender`
  and `lethal_by_target`. Only attackers' assignments go through `legal_with_proposal`;
  `cards::Attacking` gates it so 510.1d choices stay governed by `RequiredCombatDamage.legal`.
  Gates: `just fmt`, `just clippy`, `just lint`, `just t trample`, `just t combat_damage`,
  `just t r510_1c`, `just t untranslated_waiver` and
  `just t a_blocker_blocking_two_creatures_triggers_only_once` — all green; full suite via push.

### Touched outside the home area

- `crates/rule-engine/src/actions/__basic__/structs.rs`, `src/actions/combat_damage_choice.rs`,
  `src/cards/__traits__/blocked_damage_ext.rs`, `src/rules/rules.rs`,
  `src/legality/datalog_legality.rs`, `mtds/combat_damage_choice/assigned_damage.rs`,
  `mtds/rules/{waived,illegal_reasons,validate_attackers,validate_blockers,eval_defines}.rs`,
  `mtds/datalog_legality/{untranslated_waiver,pair_facts_for,pick_candidate_facts}.rs`,
  `mtds/choice/accepts.rs` and `__rules__/r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage.rs`
  are owned by `verdigris-rule-engine`: edited under this job's explicit leash, with this note.
  No file under `crates/ui/` needed changes; no `lele.toml`, `clippy.toml`, justfile or hook changed.
- `crates/vocabulary/**` is shared: `CantRestriction` gained a citation field and `.citing(..)`,
  `MayTo` replaces `MayPastRestriction`, `Each::is_assigned` takes `impl Into<DefinitionRef>` via a
  `From<Definition<E>>` impl, and the keyword body was rewritten. No existing definition,
  condition variant or event changed.

### Heads-up for other branches

- Public/crate API changes: `vocabulary::logic::MayTo` replaces `MayPastRestriction`;
  `This::may(..).to(condition).once(condition)` is the new permission chain; the cited restriction
  id comes from the verb. `each(..).is_assigned(LETHAL_DAMAGE)` now accepts the definition itself.
  `rules::Rules::legal_with_proposal(event, &HashMap<Entity,u32>)` is new; `Rules::waived`,
  `Rules::illegal_reasons`, `CombatDamageChoice::assigned_damage(answers, assignments)` and
  `DatalogLegality::untranslated_waiver(.., proposal)` gained parameters — callers must pass
  `None` (or the proposal) explicitly. `answers.eval` and `answers.legal` are unchanged.
- `actions::RequiredCombatDamage` lost `trample_defender` and `lethal_by_target`. Any branch
  constructing it must drop those fields; lethal amounts are computed locally from
  `answers.defines(LETHAL_DAMAGE, ..)` where a default assignment is needed.
- The 702.19b same-step clause and planeswalker/battle trample remain unmodelled (see the keyword
  file's `# Notes` and the ignored test in the 510.1 rule file).

## 2026-12-04

### Agreed with the user

- `terms::Zone` is a kind of zone, not a particular player's zone, so it is renamed `terms::ZoneName`
  and its file becomes `src/terms/zone_name.rs`; the CR 400.1 quote stays verbatim and the
  clarification sits under `# Notes` (VRDG003).
- The public constants keep their names (`HAND`, `BATTLEFIELD`, `LIBRARY`, `GRAVEYARD`, `EXILE`,
  `STACK`) and all six become `terms::ZoneName`; Datalog symbols keep their string values.
- Mechanical rename only: `ZoneRef`, `SharedZone`, `From<ZoneName> for ZoneRef`, and every other
  zone-related type stay as they are for a later job.

### Changed

- `refactor: terms::Zone is terms::ZoneName` (this commit): renamed the enum, its file and every
  qualified use across all crates; `STACK` now has type `terms::ZoneName` (its value is
  `ZoneName::Stack`, equivalent through the kept `From<SharedZone>`/`PartialEq<SharedZone>` impls).
  The `From<ZoneName> for ZoneRef` delegate body moved to
  `mtds/zone_ref/from_zone_name.rs` because the atomic-delegate macro names it after the source
  type. Gates: `just build`, `just fmt`, `just clippy`, `just lint`, `just check-crate vocabulary`,
  `just sync-methods`, `just t from_zone_name`, `just t symbols::tests::test_usage` — all green.
  Full suite via push.

### Touched outside the home area

- `crates/**` throughout (vocabulary, rule-engine, parser, ui, game, verdigris-lint, frogmyr*):
  type paths and re-exports only; `rule-engine/src/zones/mod.rs` now re-exports `ZoneName` where it
  re-exported `Zone`. No rule, card definition, event, condition or behaviour changed.
- `crates/vocabulary/**` is shared by every branch: the rename touches its enum file, constants,
  prelude, terms index, one delegate body, and type signatures only.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; both lint banners show only pre-existing relaxations.

### Heads-up for other branches

- API change: `terms::Zone` and the `terms::zone` module no longer exist; use `terms::ZoneName`
  (`vocabulary::prelude` re-exports it flat). `rule-engine::zones::Zone` is now
  `rule-engine::zones::ZoneName`. The Datalog symbol function `Symbols::zone(..)` and its string
  values (`"Library"`, `"Hand"`, `"Battlefield"`, `"Graveyard"`, `"Exile"`, `"Stack"`) are unchanged.
- `STACK` is now `terms::ZoneName` instead of `terms::SharedZone`; code that typed a variable as
  `SharedZone` and assigned `STACK` must use `ZoneName`. `SharedZone` and its bridge impls in
  `zone_name.rs` remain for the next job.
- The `From<ZoneName> for ZoneRef` delegate body is `mtds/zone_ref/from_zone_name.rs`; any branch
  with a local copy of that path must follow the rename.

## 2026-12-04 — zone type surface (job Z1)

### Agreed with the user

- Orchestrator decisions in `.local-run/orchestrator/2026-12-04-keyword-syntax/zones-decisions.md`:
  `ANY` is approved; `OwnedZoneName`, `BattlefieldName`, `InZoneOf` are approved names;
  `BattlefieldName::under` takes `impl Into<ArgRef>`; `OwnedZoneName::of` accepts both a player
  group (`YOU`, `OPPONENT`, `ANY`, `PLAYER`) and a single-object player reference (`OWNER`).
- The `of` parameter is the existing `terms::Subject` (`src/terms/subject.rs:5-36`), which already
  converts from `ArgRef` (:14), `Players` (:24) and `You` (:34); no new player-reference type.
- Job 1 is a pure type-surface change: the six constants stay `terms::ZoneName`, no card, rule,
  event or behaviour changes, and no new test for a refactor.

### Changed

- `refactor(vocabulary): complete terms::Zone and typed zone names` (this commit): added the
  `Zone` enum (`Owned { name, of }`, `Battlefield { name, under }`, `Exile`, `Stack`), the
  `OwnedZoneName` and `BattlefieldName` marker newtypes with `new`, `of` and `under`, `ANY`, and
  two-way `ZoneName` bridges. Retired `ZoneRef`, `SharedZone`, `ZoneName::of` and the
  `from_zone_name`/`of` delegates; the two `SharedZone::Stack` readers now use `ZoneName::Stack`.
  Gates: `just sync-methods`, `just check-crate vocabulary`, `just check-crate verdigris-rule-engine`,
  `just fmt`, `just t test_usage`, `just t symbols::tests::test_usage`, `just clippy`, `just lint` —
  all green. Full suite via push.

### Touched outside the home area

- `crates/vocabulary/**` is shared by every branch: `src/constants.rs`, `src/lib.rs`,
  `src/prelude.rs`, `src/terms/{mod.rs,zone.rs,zone_name.rs,owned_zone_name.rs,battlefield_name.rs}`;
  deleted `src/terms/{zone_ref.rs,shared_zone.rs}`; `mtds/mod.rs` plus new delegate files
  `mtds/owned_zone_name/of.rs` and `mtds/battlefield_name/under.rs`; deleted `mtds/zone_ref/**`.
- `crates/rule-engine/src/effects/mod.rs`, `src/zones/mod.rs` re-exports and the two legality-path
  readers `mtds/rules/eval_with_proposal.rs:78`, `mtds/datalog_legality/stack_facts.rs:16`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile or
  hook changed; both lint banners show only pre-existing relaxations.

### Heads-up for other branches

- New public API in `vocabulary::terms`: `Zone`, `OwnedZoneName`, `BattlefieldName`; in
  `vocabulary::prelude` and the crate root: `ANY`. `Zone::Battlefield` carries a `name` field as
  well as `under` (it keeps the marker's identity and gives the type a second user as the linter
  requires); destructure with `..` when only `under` is needed.
- Removed public API: `terms::ZoneRef`, `terms::SharedZone`, `ZoneName::of`,
  `From<ZoneName> for ZoneRef`, `From<SharedZone> for ZoneName` and its `PartialEq`. The delegate
  paths `mtds/zone_ref/{from_zone_name.rs,of.rs}` are gone; new bodies are
  `mtds/owned_zone_name/of.rs` and `mtds/battlefield_name/under.rs`.
- All six zone constants still have type `terms::ZoneName`; the put path, `in_zone` and the engine
  signatures are unchanged and are the subject of later jobs. Datalog symbols and string values
  are unchanged.

## 2026-12-04 — zone constants become typed markers (job Z2)

### Agreed with the user

- Do only plan `job5b-plan.md` §3 Job 2, adjusted to what Z1 actually built (`of` takes
  `terms::Subject`; `Zone::Battlefield` carries `name`): the six constants become the marker
  types and engine/UI signatures are generalised. Purely mechanical, no behaviour change;
  temporary `.into()` at put/in-zone call sites is allowed and listed in the report.
- This job may exceed eight files because it is purely mechanical; a non-mechanical change would
  stop the job. Acceptance uses the real justfile crate names (`just check-crate vocabulary`,
  `just check-crate verdigris-rule-engine`, `just check-crate verdigris-ui`) plus `just clippy`
  and `just lint`. Commit message `refactor: zone constants are typed zone names`, then push.

### Changed

- `refactor: zone constants are typed zone names` (this commit): `LIBRARY`/`HAND`/`GRAVEYARD`
  are `terms::OwnedZoneName`, `BATTLEFIELD` is `terms::BattlefieldName`, `EXILE`/`STACK` are
  `terms::Zone`. Generalised ~16 engine/UI/card-text parameters to `impl Into<ZoneName>`
  (testing helpers `cards_in`, `to`, `is_in`, `location`, `eval_in_zone`, `cards_in_zone`,
  `cards_in_zone` mock-game helper, `Game` `zone_entity`-adjacent APIs, `All::play_lands_from`,
  `CardSnapshot::from_zone`/`click_action`, `EngineHost::action_for_click`/`action_for_choice`
  and their delegate bodies); de-const'd `to` and `is_in`. Annotated the two zone arrays
  `[ZoneName; 5]`; added temporary `.into()` conversions at the put/in-zone/field/bundle sites
  listed in `.local-run/orchestrator/2026-12-04-keyword-syntax/jobZ2-report.md`.
  Gates: `just build`, the three `just check-crate` runs, `just fmt`, `just t in_zone`,
  `just clippy`, `just lint` — all green; full suite via push.

### Touched outside the home area

- `crates/vocabulary/**` is shared: `src/constants.rs`, `src/terms/all.rs`,
  `src/definitions/dies.rs`, `src/logic/{effect.rs,put_effect.rs}`,
  `src/keywords/{r702_93a_undying.rs,r702_79a_persist.rs}`, `src/testing/cards/unsummon.rs`,
  `mtds/all/play_lands_from.rs`.
- `crates/rule-engine/**`: both legality-owned files under `__legality_rules__/`
  (`r103_6_opening_hand_action.rs`, `r305_1_play.rs`, `r601_2a_cast.rs`), two `__rules__/` files
  (`r701_9b_choose_discards.rs`, `r800_4a_priority_of_a_player_who_left.rs`), testing/app helpers,
  `mtds/{cards,characteristics,datalog_legality,mock_game,mock_game_builder,rules}/**`.
- `crates/ui/**`: `src/{engine_host.rs,snapshot/card_snapshot.rs}` and
  `mtds/{card_snapshot,engine_host,hand_fan,player_area}/**`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`, justfile
  or hook changed; both lint banners show only pre-existing relaxations.

### Heads-up for other branches

- The six zone constants are no longer `terms::ZoneName`: `HAND`/`GRAVEYARD`/`LIBRARY` are
  `terms::OwnedZoneName`, `BATTLEFIELD` is `terms::BattlefieldName`, `EXILE`/`STACK` are
  `terms::Zone`. Code needing `ZoneName` uses `Into`/`PartialEq` bridges from `zone_name.rs`
  and `zone.rs`, which Z1 already added.
- Generalised public signatures (widenings only): `vocabulary::terms::All::play_lands_from`,
  `rule-engine::testing` `PlayerView::cards_in`, `CardCheck::is_in` (no longer `const`),
  `MoveCheck::to` (no longer `const`), `ZoneOwner::location`, and the UI `CardSnapshot` /
  `EngineHost` zone-taking methods. `Condition::InZone`, `EffectKind::PutIntoZone` and
  `PutEffect::into` are still `ZoneName` and are the subject of Z3/Z4.
- The temporary conversions listed in the report are replaced by `.under(..)` / `.of(..)` and
  `terms::Zone` in Z3/Z4. Datalog symbols and string values are unchanged.

## 2026-12-04

### Agreed with the user

- Job Z3 (plan Job 3) only: put path and CR 400.3. `PutEffect::into` takes `terms::Zone`
  exactly; `EffectKind::PutIntoZone`/`events::PutIntoZone` lose `under`; `Effect::under` and the
  `OWNER` default are removed; `under` now lives in `BATTLEFIELD.under(OWNER)`. Refactor, no new
  test. Commit `refactor: put into a complete zone; CR 400.3 decides owned zones`, then push.
- VRDG007 forbids inline comments in `__rules__/`, so the 400.3 explanation is in the rule's doc
  comment (`# Notes`), which already quotes 400.3 verbatim; no lint rule was changed.

### Changed

- `refactor: put into a complete zone; CR 400.3 decides owned zones` (this commit): 12 files.
  `vocabulary`: `PutEffect::into(terms::Zone)` with no OWNER default, `EffectKind::PutIntoZone`
  and `events::PutIntoZone` carry `{ zone: terms::Zone, counters }`, `Effect::under` removed,
  `Zone` derives `Hash`, Unsummon uses `HAND.of(OWNER)`, Undying/Persist use
  `BATTLEFIELD.under(OWNER)`. `rule-engine`: `r400_3` matches the zone (battlefield `under`,
  owned zones the object's owner per 400.3, Exile/Stack shared), `r122_6a` matches
  `Zone::Battlefield { .. }`, effect performer and event-args test updated. Gates: both
  `check-crate`, `fmt`, workspace `clippy`, workspace `lint`, and `t put_into_zone` /
  `t unsummon` / `t counters` green; full suite via push.

### Touched outside the home area

- `crates/vocabulary/**` is shared: `src/logic/{put_effect.rs,effect.rs}`,
  `src/terms/{zone.rs,effect_kind.rs}`, `src/events/put_into_zone.rs`,
  `src/keywords/{r702_93a_undying.rs,r702_79a_persist.rs}`,
  `src/testing/cards/unsummon.rs`.
- `crates/rule-engine/**`: `__rules__/{r400_3_put_into_zone.rs,r122_6a_enters_with_counters.rs}`,
  `__legality_rules__/event_args_tests.rs`, `mtds/effect_performer/perform_special_effects.rs`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `lele.toml`, `clippy.toml`,
  justfile or hook changed; both lint banners showed only pre-existing relaxations.

### Heads-up for other branches

- Breaking shared API: `PutEffect::into` now needs a complete `terms::Zone`; `EffectKind::PutIntoZone`
  and `events::PutIntoZone` have no `under` and `zone: terms::Zone`; `Effect::under` is deleted.
  Spell controller as `BATTLEFIELD.under(OWNER|YOU)` on the zone value. `terms::Zone: Hash` added.
- CR 400.3 is decided in `r400_3`: an owned-zone qualifier (`HAND.of(OWNER)`) is recorded but the
  object goes to its owner's corresponding zone; only `Zone::Battlefield` reads `under`.
- `Condition::InZone`, `Filter::from_in_zone` and `All::play_lands_from` are unchanged; Z4 still
  owns those. Datalog atoms and symbols are untouched.

## 2026-12-04

### Agreed with the user

- Job Z4 (plan Job 4) only: zone filters/conditions and parser output. Card-text `in_zone`,
  `play_lands_from`, `Filter::from_in_zone` and `ArgId::is_in` take a complete `terms::Zone`;
  `Condition::InZone` stays engine-internal and `Condition::InZoneOf(ZoneName, Players)` is added for
  player-qualified owned zones. Crucible reads `GRAVEYARD.of(YOU)` in both the fixture and the
  parser; `dies` (700.4) reads `GRAVEYARD.of(ANY)`. Every temporary zone `.into()` listed in the
  Z2 report is removed. Commit `refactor: zone filters take a complete zone`, then push.
- No new public name beyond the orchestrator-approved `InZoneOf`; the battlefield warning was
  honoured: the one battlefield `in_zone` call site is an engine-internal `Condition::InZone`
  characterization (zone + owner), not card text, so no "any battlefield permanent" qualifier was
  invented. See the report for the options that were considered.
- `play_lands_from`'s visible card text is `GRAVEYARD.of(YOU)`; its builder lowers the qualifier to
  `events::Play::PLAYER`, the holder of the `NOT_IN_HAND` waiver, so the produced condition is
  byte-for-byte the old one (behaviour-preserving). `play_lands_from` on a non-owned zone yields an
  unsatisfiable condition rather than a silently wrong waiver.

### Changed

- `refactor: zone filters take a complete zone` (this commit): 35 files. `vocabulary`:
  `in_zone(terms::Zone)` lowers `Owned.of(One)` to `InZone`, `Owned.of(Each|An)` and shared zones to
  `InZoneOf`; `from_in_zone`, `is_in` and `play_lands_from` take `terms::Zone`; `Condition::InZoneOf`
  added; `dies` uses `GRAVEYARD.of(ANY)`, Crucible `GRAVEYARD.of(YOU)`; unsupported `InZoneOf`
  marked explicitly in the condition translators. `rule-engine`: `eval_in_zone_of` (new method +
  delegate with `test_usage`), `InZoneOf` eval arm, both Datalog translators extended (`You` to
  `IN_ZONE(C, sym, P)`, other groups `Untranslatable`), all in-zone call sites and legality rules
  moved to `.of(..)`, temporary conversions in struct literals and zone arrays removed.
  `parser`: both graveyard-play outputs read `GRAVEYARD.of(YOU)`. `ui`: two click-target fields use
  the marker's `Deref`. No `lele.toml`, `clippy.toml`, justfile or hook change.

### Touched outside the home area

- `crates/vocabulary/**` is shared: `src/{card_text/conditions.rs,logic/condition.rs,logic/filter.rs,
  terms/arg_id.rs,terms/all.rs,definitions/dies.rs,testing/cards/crucible_of_worlds.rs}`,
  `mtds/{all/play_lands_from.rs,condition/supported.rs,condition/unsupported.rs}`.
- `crates/parser/**` is owned by `verdigris-parser`: `src/grammar/static_line.rs` and
  `mtds/static_line/static_rest.rs` change only the two graveyard-play outputs.
- `crates/rule-engine/**`: `__legality_rules__` and `mtds/datalog_legality` are in this branch's home
  area; the other rule-engine paths are shared and were changed only where the new API required it.
- `crates/ui/mtds/{hand_fan/fan_strip.rs,player_area/field_slot.rs}` are shared and changed only in
  two `CardClickTarget` literals (`*HAND` / `*BATTLEFIELD`).
- `docs/branch-notes/verdigris-datalog.md` (this entry).

### Heads-up for other branches

- Breaking shared API: `vocabulary::card_text::in_zone` now takes `terms::Zone` only (the `role`
  parameter is gone); `logic::Filter::from_in_zone` and `terms::ArgId::is_in` likewise;
  `terms::All::play_lands_from` takes `terms::Zone`. `logic::Condition::InZoneOf(ZoneName, Players)`
  is new; exhaustive matches over `Condition` in other branches must add an arm.
- `condition/supported.rs` does not translate `InZoneOf`; it returns `Untranslatable` via
  `condition/unsupported.rs`. In `verdigris-rule-engine`, `translate_condition` handles `InZoneOf(
  You)` and `InZone(.., YOU)` as `IN_ZONE(C, sym, P)`, and reports all other groups as unsupported;
  `translate_pick_filter` reports every `InZoneOf` as unsupported.
- `dies` is now `GRAVEYARD.of(ANY)` (700.4, "a graveyard"): characterizable behaviour only, since
  CR 400.3 always sends a dying permanent to its owner's graveyard. `Crucible of Worlds` reads
  `GRAVEYARD.of(YOU)` in the Oracle fixture and the parser output.
- The temporary conversions listed in the Z2 report are all gone: in-zone call sites use `.of(..)`,
  struct literals and zone arrays use the marker's `Deref` (`*HAND`, `*BATTLEFIELD`, ...) and the
  shared-zone array entries name `ZoneName::Exile` directly. No Datalog symbol or string changed.

## 2026-12-04

### Agreed with the user

- Job 5 (plan `job5b-plan.md` §3) only: doctests proving the compile-time zone and duration
  contracts; no production or card-text change. Every `compile_fail` snippet must fail for the
  intended type error, not a stray import error; doctests run with
  `cargo test -p vocabulary --doc` (the package is `vocabulary`, not `verdigris-vocabulary`;
  nextest does not run doctests).
- The `under` examples use `terms::arg_ref::YOU`: the root `vocabulary::YOU` is `logic::You`
  (`constants.rs:18`), which has no `Into<ArgRef>`; `terms/arg_ref.rs:20` defines the ArgRef one.

### Changed

- `test(vocabulary): compile-time zone and duration contracts` (this commit): four positive and
  four `compile_fail` doctests on `OwnedZoneName` (`HAND.of`, `HAND.under` fails),
  `BattlefieldName` (`BATTLEFIELD.under`, `BATTLEFIELD.of` fails), `PutEffect::into`
  (`GRAVEYARD.of(ANY)` works, bare `HAND` fails) and `logic::Lasting`
  (`get(pt!(+1, +1))` without a duration fails where an `Effect` is required). Verified the four
  failing snippets with the fences temporarily removed: E0599 ×2, E0308 ×2, all from the intended
  type mismatch. Gates: `just fmt`, `just clippy`, `just lint`, `cargo test -p vocabulary --doc`.

### Touched outside the home area

- `crates/vocabulary/src/terms/{owned_zone_name.rs,battlefield_name.rs}` and
  `crates/vocabulary/src/logic/{put_effect.rs,lasting.rs}`: doc comments only; no API change.
  `docs/branch-notes/verdigris-datalog.md` (this entry).

### Heads-up for other branches

- No shared API change. The documented contracts are: `OwnedZoneName` has `of`, never `under`;
  `BattlefieldName` has `under`, never `of`; `PutEffect::into` takes an exact `terms::Zone`, so a
  bare zone marker does not compile; `get(pt!(..))` yields `logic::Lasting` until a duration
  (`until_end_of_turn` / `until_end_of_combat`) is stated.
- Doctests are not part of `just test` (nextest); run `cargo test -p vocabulary --doc` to exercise
  them.

## 2026-12-05

### Agreed with the user

- Job 1 of `2026-12-05-next-keywords/PLAN.md`: rampage N (702.23a/b/c), the `Amount` pieces it
  needs (count of a filter, saturating minus, keyword-amount times amount), and one red-first
  rule-engine `MockGame` test. Design decided with the user in the brief: `BECOME_BLOCKED`
  trigger, `pt!` accepting a variable amount, bonus counted at resolution (702.23b).
- Forced adjustments: `Amount` owns a `Box<Filter>` so it is no longer `Copy`; clippy denies
  overloaded `*` and `-` on these types (`arithmetic_side_effects`), so the keyword builds
  `Amount::Times(n, Box::new(Amount::Minus(..)))` explicitly and `beyond_first` is cloned for the
  second `pt!` slot. VRDG003 requires file-name rule ids to be implemented, not restated, so
  `702.23c` is quoted under `# Restates` and the file name is `r702_23a_r702_23b_rampage.rs`.

### Changed

- `feat(vocabulary): rampage 702.23 + counted amounts` (this commit): one keyword file
  `crates/vocabulary/src/keywords/r702_23a_r702_23b_rampage.rs` (quotes 702.23a/b, restates
  702.23c), a real Frost Giant test fixture, `Amount::{Count, Minus, Times}` plus
  `VariablePowerToughness` and an `EffectKind::ModifyVariablePowerToughness` variant, and a rule
  evaluator (`EffectPerformer::resolve_amount`) that counts blockers when the effect resolves.
  Extended the existing `an_attacker_triggers_once_it_becomes_blocked` test with a rampage 2
  attacker blocked by two creatures: RED 4/4 vs 6/6 with the amount evaluator stubbed, GREEN
  after implementing it. Gates: `just fmt`, `just clippy`, `just lint`, `just test` (1596 passed).

### Touched outside the home area

- `crates/vocabulary/**` is shared: additive API only — new `Amount` variants and conversions, new
  `VariablePowerToughness` type, new `EffectKind` variant, new `pt!` expr arm, keyword and fixture
  registrations; `Amount` and the wrapper newtypes over it lose `Copy`.
- `crates/rule-engine/**`: `mtds/effect_performer/` (new delegate body + amount plumbing),
  `src/rules/effect_performer.rs` (new shell), `__rules__/r122_6a_enters_with_counters.rs`
  (compile fix for non-`Copy` `Amount`), and the extended test in
  `__rules__/r509_1i_r509_2a_r509_3a_r509_3c_blocker_triggers.rs`.
- `docs/branch-notes/verdigris-datalog.md` (this entry). `crates/parser/**` needed no change.

### Heads-up for other branches

- Breaking shared API: `terms::Amount` is no longer `Copy` (it owns a `Box<Filter>`), and
  `CounterAmount`, `DealsDamage` and `Damage` lose `Copy` with it. Exhaustive matches on `Amount`
  must add `Count`, `Minus` and `Times`; matches on `EffectKind` must add
  `ModifyVariablePowerToughness`.
- `pt!(+expr, +expr)` now builds `terms::VariablePowerToughness` (an `Amount`-based P/T change)
  instead of `terms::PowerToughness`; literal and negative arms are unchanged, so
  `pt!(+1,+1)`/`pt!(-1,-1)` keep their old types.
- `EffectPerformer::perform_continuous_effects` takes one more `amount` closure argument;
  `EffectPerformer::resolve_amount` is new. Rampage is the first keyword whose bonus is computed
  from a filter at resolution; other branches can reuse `Amount::Count` for counted effects.

## 2026-12-05

### Agreed with the user

- Job 3 of `2026-12-05-next-keywords/PLAN.md`: menace (702.111b) as one keyword file plus the
  blocker-count restriction shape. Decided design:
  `THIS.cant_be(blocked()).unless(count(creature_blocking(THIS)).is(at_least(2))).per(BLOCKERS)`,
  checked on the whole proposed block declaration (509.1b/c), not per blocker.
- Forced adjustments: clippy `needless_pass_by_value` makes `unless` take `&Condition`;
  clippy `too_many_lines` moves the `CountOf` Datalog arm into `Condition::count_to_datalog`;
  VRDG003 rejects the CR example paragraphs inside the keyword doc comment, so only the numbered
  rule texts are quoted (702.111a/c under `# Restates`, 509.1b/c under `# See also`).
- Rules check from `docs/MagicCompRules-20250919.txt`: 702.111a/b/c (lines 4757-4761), 509.1a-c
  (2330-2337, including the menace example), 509.1g/h, 509.3e, the glossary "Evasion Ability"
  and "Menace" entries, 122.1b keyword counters and 701.60c suspected. No CR case was knowingly
  omitted in the modelled scope.

### Changed

- `feat(vocabulary): menace 702.111` (this commit): keyword file
  `crates/vocabulary/src/keywords/r702_111b_menace.rs`, `at_least(..)` comparison builder,
  `CantRestriction::unless`, a real Boggart Brute fixture, `at_least(2)` Datalog translation in both
  the vocabulary and rule-engine paths, and proposal-aware block legality
  (`project_facts_with_blocking`, `legality_with_proposal`, `legality_or_illegal_with_proposal`,
  `legality_with_facts`). Red-first: extended
  `creatures_with_power_two_or_less_cannot_block_under_timid_field` with a Boggart Brute attacker;
  RED = `NotPerformable` (2 runs), GREEN = single block rejected with `702.111b/blockers` and double
  block accepted. Gates: `just fmt`, `just clippy`, `just lint`, `just test` (1602 passed).

### Touched outside the home area

- `crates/rule-engine/__rules__/r509_1a_declare_blockers.rs`: extended an existing MockGame test
  only; no rule system changed.
- `crates/rule-engine/src/keywords/mod.rs` and `crates/rule-engine/src/testing/mod.rs` (via
  vocabulary card list): registration of the shared keyword/fixture, no behaviour change.
- `crates/vocabulary/**` is shared: additive only (`at_least`, `unless`, `count_to_datalog`,
  keyword, fixture); no existing API was removed.
- `docs/branch-notes/verdigris-datalog.md` (this entry). `crates/parser/**` needed no change;
  `lele.toml`/`clippy.toml` untouched.

### Heads-up for other branches

- New shared vocabulary names: `card_text::at_least(i32)` (alias of `Comparison::OrMore`),
  `CantRestriction::unless(&Condition)`, `menace()` and `menace::BLOCKERS`. `terms::Keyword::ALL`
  gains menace.
- `Condition::count(filter).is(at_least(n))` now translates to a frogmyr `Literal::Count` for
  `n >= 2` (was unsupported); `n == 1` behaviour is unchanged.
- `illegal_reasons::<DeclareBlocker>` no longer re-applies card-side `Restrict` changes in the
  event pipeline; they are enforced on the whole declaration by `validate_blockers` with the
  proposal. Base 509.1a restrictions still apply in both places.
- Rule-engine legality gained new methods rather than signature changes: `legality`,
  `project_facts`, `legality_or_illegal` keep their old signatures.

## 2026-12-05 — skulk (job 2a)

### Agreed with the user

- PLAN Step 2: comparisons may take another object's characteristic as their value, and skulk
  (702.118b) is the first card using it. Decided syntax was
  `THIS.cant_be(blocked()).by(creature() & power().is(greater_than(power().of(THIS)))).per(BLOCKERS)`.
  `.by(filter)` already existed; only `Filter & Condition` was added to keep that exact syntax.

### Changed

- (pending commit) `feat(vocabulary): skulk 702.118 + object-relative comparisons`: new keyword
  `r702_118b_skulk.rs`, `ComparisonThreshold` (`From<i32>`/`From<CharacteristicOf>`) and a boxed
  `Comparison::Characteristic` variant, `THIS` substitution into comparisons, Datalog translation
  (`translate_characteristic_condition`) and instant-answer evaluation (`eval_characteristic`),
  plus the Vampire Cutthroat reference card. Red-first: extended the intimidate MockGame test in
  `__rules__/r509_1a_declare_blockers.rs:878`; RED = `NotPerformable`, GREEN = 2/2 bears rejected
  with `702.118b/blockers`, 1/1 and 0/1 blockers accepted. Gates: fmt/clippy/lint/test green
  (1607 passed, 24 skipped).

### Touched outside the home area

- `crates/vocabulary/**` is shared: additive only; no existing API was removed. The new
  `BitAnd<Condition> for Filter` impl and the new `ComparisonThreshold` type are public additions.
- `crates/rule-engine/src/keywords/mod.rs`, `src/rules/rules.rs` and
  `src/legality/datalog_legality.rs`: additive registration/shell changes only; legality signatures
  for existing callers are unchanged except `eval_count_of`/`eval_player_value` now borrow the
  comparison (`&Comparison`).
- `docs/branch-notes/verdigris-datalog.md` (this entry). No `crates/parser/**`,
  `lele.toml`/`clippy.toml` or hook change.

### Heads-up for other branches

- New shared names: `card_text::skulk()`, `skulk::BLOCKERS`, `logic::ComparisonThreshold`,
  `Comparison::Characteristic(CmpOp, Box<CharacteristicOf>)`. `terms::ALL` gains skulk.
- `exactly/at_least/greater_than/less_than` now take `impl Into<ComparisonThreshold>`; all fixed
  `i32` calls compile unchanged. `Comparison` is no longer `Copy`; pass `&Comparison` or clone.
- The object-relative comparison is translated only when the compared role is the event's holder
  (enough for skulk). Training/evolve will need another translation arm for other roles.

## 2026-12-05 — training (job 2b)

### Agreed with the user

- PLAN Step 2: training (702.149) is one keyword file, `r702_149a_training.rs`, with the decided
  reading `whenever(THIS.provided(ATTACK).if_(exists(...)), |_| (1 * PLUS_ONE_PLUS_ONE).on(THIS))`
  adjusted as follows. 702.149a reads “Whenever this creature and at least one other creature with
  power greater than this creature’s power attack, ...”: the greater-power companion is part of the
  trigger condition, not an “if” after it. 603.4 applies only to “When/Whenever/At [trigger event],
  if [condition], [effect]”, so the condition is conjoined into the definition
  (`ATTACK & count(another_creature() & attacking() & power().is(greater_than(power().of(THIS)))).is(at_least(1))`)
  and no `intervening_if` is set; a re-check at resolution would be wrong for this card.
- No `exists` alias was added: `count(filter).is(at_least(1))` is the existing condition block, is
  already translated to Datalog and answered at runtime, and a one-line alias would name a count
  rather than a CR verb (verdigris-vocabulary §4, lele RATIONALE §13).

### Changed

- (this commit) `feat(vocabulary): training 702.149`: new keyword, Gryff Rider reference card and
  `KNIGHT` subtype constant; registration in `keywords/mod.rs`, `card_text/keywords.rs`,
  `card_text/mod.rs`, `terms/keyword_all.rs` and rule-engine's keyword re-export. Red-first:
  extended the exalted attack-trigger test in
  `__rules__/r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs`; RED = no training trigger for
  Gryff Rider + Watchwolf, GREEN = one +1/+1 counter with a 3/3 attacker and none when attacking
  alone or with a 2/2 and a 1/1. Clippy (`too_many_lines`, `items_after_statements`) forced the
  training scenarios into their own test,
  `training_puts_a_counter_on_the_attacker_with_a_greater_power_attacker`.
- Rules check: 702.149a–c quoted (docs/MagicCompRules-20250919.txt:5039-5045); 603.4, 508.2a,
  508.3a, 506.4 and the glossary “Training” entry checked. 702.149b is quoted under `# Restates`.
  702.149c (“When this creature trains”) is quoted under `# Notes` as not implemented: no fixture
  card uses it and no “training resolved” event exists. Oracle text source for Gryff Rider: Scryfall
  `api.scryfall.com/cards/named?exact=Gryff%20Rider` ({2}{W}, 2/1, Human Knight, Flying, Training).
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` all green (1608 passed, 24 skipped).

### Touched outside the home area

- `crates/vocabulary/**` is shared: additive only — new keyword and `training()` re-exports,
  `KNIGHT` subtype, reference card. No existing API was removed or changed.
- `crates/rule-engine/src/keywords/mod.rs` (additive re-export) and
  `__rules__/r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs` (test extension). No evaluation,
  translation, parser, lele.toml, clippy.toml or hook change was needed.
- `docs/branch-notes/verdigris-datalog.md` (this entry).

### Heads-up for other branches

- New shared names: `card_text::training()`, `keywords::training`, `testing::GRYFF_RIDER`,
  `KNIGHT`. `terms::ALL` gains training.
- Training uses `count(filter).is(at_least(1))` inside a trigger definition; the runtime evaluator
  `eval_count_of` answers fixed comparisons only (`crates/rule-engine/mtds/rules/eval_count_of.rs:16`),
  which is enough here. Evolve's OR-of-two-relative-comparisons still needs a new condition shape.
- `702.149c` remains unimplemented; a card with “when this creature trains” needs a training-resolves
  event before it can be modelled.

## 2026-12-05 — evolve (job 2c)

### Agreed with the user

- PLAN Step 2: evolve (702.100) is one keyword file, `r702_100a_evolve.rs` (VRDG003 requires the
  quoted rule id in the file name: `r702_100_evolve` failed VRDG003 with “no doc paragraph implements
  702_100”/“implements 702_100a but file name does not list it”). The decided reading was kept with
  two spelling changes forced by the code: `.if_with(|entered| ..)` instead of `.if_(|entered| ..)`
  (Rust has no overload; `.if_` is already a one-argument method on `TypedTrigger`) and
  `entered.permanent()` instead of `entered.object()` (the derive generates one method per event
  field; `EnterTheBattlefield`'s field is `permanent`).
- The role-taking `if` was put on `TypedTrigger<E>`, next to the existing `.if_`, so it writes the
  same `intervening_if` field (`crates/vocabulary/src/terms/typed_trigger.rs:25-43`); `whenever`
  consumes the trigger into `terms::TriggeredAbility`, so an `if` after `whenever` has nowhere to
  attach. The existing resolution check (`__rules__/r608_2a_intervening_if.rs:27-38`) is reused;
  it is NOT a CR gap. The trigger-time check needed the trigger event: `push_checked_with_event`
  evaluates it through `logic::EventWithSource`, and `Rules::resolve` now reads `event.arg(id)`
  before the on-stack snapshot for `TriggerArg`.
- `logic::Condition::Any` and `|` already exist (`crates/vocabulary/src/logic/condition.rs:33,82-95`);
  no OR variant was added. No parser edit was needed. No `lele.toml`/`clippy.toml` change.
- The brief said 702.100c was about last known information; the CR says otherwise
  (“A creature can’t have a greater power or toughness than a noncreature permanent.”,
  `docs/MagicCompRules-20250919.txt:4671`). The `another_creature()` subject enforces it; LKI for
  the intervening-if comes from the general `zones::LastKnown` read in `eval_characteristic`.

### Changed

- (this commit) `feat(vocabulary): evolve 702.100`: new keyword, Cloudfin Raptor reference card,
  `BIRD`/`MUTANT` subtypes, `TypedTrigger::if_with`, and registration in the keyword/card-text/ALL
  re-export lists. Extended evaluation in `crates/rule-engine/src/stack/trigger_queue.rs` and
  `mtds/rules/resolve.rs` (plus a `resolve` unit assertion). Red-first: first added the evolve
  assertions to `soul_warden_gains_life_when_another_creature_enters`; three runs failed (no
  ordering choice, then no counter) because two simultaneous ETB triggers need an ordering choice.
  Per the 3-run cap that test was restored, and the behaviour now lives in two dedicated tests,
  `evolve_puts_a_counter_when_a_larger_creature_enters` and
  `evolve_ignores_an_entering_creature_that_is_not_larger`, both in
  `__rules__/r603_2_r603_6a_triggered_abilities.rs`.
- Rules check: 702.100a-d quoted verbatim (`docs/MagicCompRules-20250919.txt:4665-4673`); 603.4
  (:2577), 608.2a (:2772), 603.10/603.10a (:2621-2623), glossary “Evolve” (:7668). 702.100b is
  quoted under `# Restates` (no card says “when this creature evolves” yet); 702.100c under
  `# Restates` and satisfied by the filter; 702.100d needs no engine work (each instance is its own
  triggered ability). Oracle text source for Cloudfin Raptor:
  `api.scryfall.com/cards/named?exact=Cloudfin%20Raptor` ({U}, 0/1, Bird Mutant, Flying, Evolve).
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` all green (1610 passed, 24 skipped).

### Touched outside the home area

- `crates/vocabulary/**` is shared: additive only — new keyword and `evolve()` re-exports,
  `BIRD`, `MUTANT`, `TypedTrigger::if_with`, reference card. No existing API was removed.
- `crates/rule-engine/`: evaluation change in `src/stack/trigger_queue.rs`,
  `mtds/trigger_queue/push_provided.rs`, `mtds/rules/resolve.rs`; keyword re-export; two new tests
  in `__rules__/r603_2_r603_6a_triggered_abilities.rs`. No legality path, parser, lele.toml,
  clippy.toml or hook change.
- `docs/branch-notes/verdigris-datalog.md` (this entry).

### Heads-up for other branches

- New shared names: `card_text::evolve()`, `keywords::evolve`, `testing::CLOUDFIN_RAPTOR`,
  `BIRD`, `MUTANT`, `TypedTrigger::if_with`. `terms::ALL` gains evolve.
- `Rules::resolve` now prefers `event.arg(id)` for `ArgRef::TriggerArg(id)` before the on-stack
  ability snapshot. Any condition that used a `TriggerArg` name also present on a concrete event
  now sees the event's value at trigger time; that is required by 603.4 and was covered by the
  full suite.
- Untested CR case: the evolve intervening-if re-check with a changed characteristic at resolution
  (Giant Growth in response to the trigger). Four MockGame priority sequences hit `NoPriority`
  before one was found; the 3-run cap stopped that test, and it was removed. The generic 608.2a
  re-check is covered by `felidar_condition_is_rechecked_on_resolution`.

## 2026-12-05

### Agreed with the user

- Job 2d: prove the evolve intervening-if is re-checked as it resolves (603.4 at
  `docs/MagicCompRules-20250919.txt:2577`, 608.2a at :2772, 702.100a at :4667) by extending an
  existing evolve test, not adding a new one.
- No production change: the shared re-check lives in
  `crates/rule-engine/__rules__/r608_2a_intervening_if.rs:27-38` and already works.

### Changed

- `test(rule-engine): evolve intervening-if re-checked on resolution` (this commit): extended
  `evolve_puts_a_counter_when_a_larger_creature_enters`
  (`__rules__/r603_2_r603_6a_triggered_abilities.rs:74`) with a second Grizzly Bears entering under
  its controller and the existing `GIANT_GROWTH` fixture cast on the Raptor in response. Phase 1
  still asserts the normal case gets one counter; phase 2 asserts the pumped Raptor is 4/5, the
  stack empties, and the counter count stays at 1 — so the trigger does nothing.
- Legal priority sequence (the earlier `NoPriority` attempts were missing the extra active-player
  pass that recomputes layers after the instant resolves): cast Bears, p1/p2 pass; cast Giant
  Growth targeting the Raptor, p1/p2 pass; p1 pass; p2 pass resolves the trigger.
- Negative control: temporarily disabling the condition check in `r608_2a_intervening_if.rs` made
  the test fail with `left: Some(2), right: Some(1)` (a second, wrong counter). Production code was
  restored before the gate; this is a characterization test of the existing seam.
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` all green (1610 passed, 24 skipped).

### Touched outside the home area

- `crates/rule-engine/__rules__/r603_2_r603_6a_triggered_abilities.rs` (test only), outside the
  datalog home area, per the job leash. No production code, fixture, or config changed.
- `docs/branch-notes/verdigris-datalog.md` (this entry).

### Heads-up for other branches

- No new API or fixture: the test reuses `GIANT_GROWTH` and `Card::from_reference(CLOUDFIN_RAPTOR)`.
- The 2026-12-04 "untested CR case" note is now resolved; no follow-up needed.



## 2026-12-05

### Agreed with the user

- Job 5a: renown per 702.112a-c (`docs/MagicCompRules-20250919.txt:4763-4769`), with `renowned`
  as a designation (702.112b) rather than a keyword/characteristic. Monstrous is deliberately
  left to the next job; its constant is declared but has no effect yet.
- The agreed DSL is `whenever(THIS.provided(DEAL_COMBAT_DAMAGE & player().of(recipient())).if_(!THIS.is(RENOWNED)), ..)`;
  `.then(..)` was replaced with the existing effect chain `&` (`logic::Effect::follow_ups`), which
  keeps the first effect's `object` for its follow-up. Compiler/clippy forced two spelling changes:
  `card_text::becomes` is `const fn` (clippy::missing_const_for_fn), and the condition evaluator
  moved the designation check into `Rules::eval_has_designation` (clippy::too_many_lines).

### Changed

- `feat(vocabulary): renown 702.112 + designations` (this commit): one keyword file
  `crates/vocabulary/src/keywords/r702_112a_renown.rs` (`pub fn renown(i32)`, ID private), a new
  `terms::Designation` value with `RENOWNED`/`MONSTROUS` constants, a `logic::Designations`
  component on the permanent, a `BecomeDesignation` event, `card_text::becomes(designation)` effect
  and `THIS.is(designation)` condition, and the performer rule
  `__rules__/r702_112b_becomes_designation.rs` registered in the resolution pipeline.
- RED: extended `an_unblocked_thief_draws_a_card_once_its_trigger_resolves`
  (`__rules__/r510_3a_combat_damage_triggers.rs`) with a Topan Freeblade scenario; with the keyword
  stubbed to no abilities it failed at `assert!(game.trigger_sources().contains(&freeblade.into()))`.
  The scenario was then split into its own behaviour-named test
  `renown_puts_one_counter_on_a_creature_dealing_combat_damage_to_a_player_once`, which now asserts
  one +1/+1 counter and the renowned designation after the first combat, and no second counter on
  the next combat (life 15 confirms both damage events).
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` all green (1614 passed, 24 skipped).

### Touched outside the home area

- Almost all edits are outside the datalog home area, per the job leash: `crates/vocabulary/**`
  (shared, additive), `crates/rule-engine/**` including `src/testing/**` fixtures for
  Topan Freeblade, and `docs/branch-notes/verdigris-datalog.md`. No `crates/parser/**` change was
  needed: the parser has no exhaustive match on the new condition/effect/event kinds.
- New types other crates read: `vocabulary::terms::Designation`, `vocabulary::logic::Designations`,
  `vocabulary::events::BecomeDesignation`, `vocabulary::Condition::HasDesignation`,
  `vocabulary::terms::EffectKind::BecomeDesignation`, constants `RENOWNED` and `MONSTROUS`, and
  the `renown(i32)` keyword. No `lele.toml` or `clippy.toml` change; no new lint relaxations.

### Heads-up for other branches

- The designation is not removed when its permanent leaves the battlefield; 702.112b is quoted
  under `# Notes` in the keyword file as a recorded CR gap. An attempted `Did<LeaveTheBattlefield>`
  cleanup did not take effect within the test's ticks and was removed rather than guessed at.
- `r702_112b_becomes_designation` writes `Did<BecomeDesignation>` and adds two systems to the
  resolution schedule; the system-count characterization test is now 60 (was 58).
- Next job (monstrous): add `monstrosity(N)` as a keyword action using the same
  `becomes(MONSTROUS)` effect; `MONSTROUS` is already declared.

## 2026-12-05

### Agreed with the user

- The orchestrator's leash fixed the shape: clear `cards::Designations` in the existing zone-change
  primitive, not in a second cleanup system reading `Did<LeaveTheBattlefield>` (that attempt failed
  in job 5a and was removed). CR 400.7 and 702.112b were quoted from
  `docs/MagicCompRules-20250919.txt:1945` and `:4767` before editing.
- The red assertion is on the entity that left, not on a replay: `zones::move_object` already spawns
  a fresh entity for the moved card, so a replay would pass even with the gap; the leftover
  designation on the old entity was the bug.

### Changed

- `fix(rule-engine): designations end on zone change (400.7)` (this commit): one
  `.remove::<cards::Designations>()` in the existing removal chain of
  `crates/rule-engine/src/zones/move_object.rs`, beside `SummoningSick`, `Attacking` and the other
  per-permanent state the primitive clears on every move.
- RED: extended `renown_puts_one_counter_on_a_creature_dealing_combat_damage_to_a_player_once`
  (`__rules__/r510_3a_combat_damage_triggers.rs`) with Tundra, Unsummon, and the assertion that the
  entity that left holds no designation. First run failed for a script reason (setup mana empties
  between steps: `CannotPay`); fixed with Tundra's blue mana ability; second run failed at the new
  assert (`...rs:118`) — the real RED; third run passed after the fix (test-run cap 3 reached).
- Deleted the `# Notes` gap entry (`702.112b ... Designations are not yet removed...`) from
  `crates/vocabulary/src/keywords/r702_112a_renown.rs`, leaving `# See also` intact.
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` all green (1614 passed, 24 skipped).
  No new lint relaxations in either banner.

### Touched outside the home area

- `crates/rule-engine/src/zones/move_object.rs` and one test in
  `crates/rule-engine/__rules__/r510_3a_combat_damage_triggers.rs`: owned by
  `verdigris-rule-engine`; changed under this job's explicit leash.
- `crates/vocabulary/src/keywords/r702_112a_renown.rs`: doc-only removal of a recorded gap; no API
  change. `docs/branch-notes/verdigris-datalog.md` (this entry).

### Heads-up for other branches

- `zones::move_object` now removes `cards::Designations` from the old entity on every zone change.
  Designations are not carried to the new object; the new object can become renowned again through
  its own keyword trigger.
- The `LastKnown` snapshot (`src/zones/__bevy_systems__/freeze_last_known.rs`) still stores only
  characteristics and counters; no designation is restored from it.
- The 5a `# Notes` about the gap is gone; the same sentence remains quoted verbatim under the
  keyword file's `# See also` (CR says it, so no rule text was dropped).

## 2026-12-05

### Agreed with the user

- The brief fixed the shape: `monstrosity N` is a 701 keyword action, implemented as a card-text
  effect beside `destroy`/`regenerate`/`sacrifice`, not as a `keywords/r702_*` keyword ability;
  `src/keywords/` is documented as r702 abilities only. CR 701.37a-c and the glossary entries were
  quoted from `docs/MagicCompRules-20250919.txt:3591,3593,3595,8233-8237` before editing.
- The “if this permanent isn't monstrous” is checked at resolution inside the effect
  (`EffectKind::Conditional`), not as a trigger intervening-if. The effect chain gates the counters
  and the designation separately because an effect's `follow_ups` are not conditional.

### Changed

- `feat(vocabulary): monstrosity 701.37` (this commit): `card_text::effects::monstrosity(i32)`
  built from two `EffectKind::Conditional`s over `!THIS.is(MONSTROUS)` with counters and
  `THIS.becomes(MONSTROUS)`; new `EffectKind::Nothing` as the empty false branch; constant `SNAKE`;
  fixture `NESSIAN_ASP` (real Oracle text) in both fixture registries/preludes; `MONSTROUS`
  re-exported from `verdigris-rule-engine`.
- RED: extended `a_tapped_hateflayer_untaps_and_deals_five_wither_counters` with the Asp, then split
  the scenario into `monstrosity_adds_counters_and_marks_the_permanent_only_once` in
  `crates/rule-engine/__rules__/r602_2_activate_ability.rs`. The three runs of the RED name were:
  script failure at the old mana-empty assert, real RED at the counters assert, GREEN after the
  implementation; the split name passed first time.
- `use crate::logic::Gets;` was rejected by LELE016 (domain import rule); the call became
  `logic::Gets::kind(..)`, with no config change or `#[allow]`.
- Gates: `just fmt`, `just clippy`, `just lint`, `just test` all green (1615 passed, 24 skipped).

### Touched outside the home area

- `crates/rule-engine/**` (the test, fixture, registries and `MONSTROUS` re-export) is owned by
  `verdigris-rule-engine` except the legality paths; changed under this job's explicit leash.
  `crates/vocabulary/**` is shared and additive: `card_text::effects`, `card_text/mod.rs`,
  `terms::effect_kind`, `constants`, `lib.rs` and testing fixtures/registries.
- New API other branches read: `vocabulary::card_text::monstrosity`,
  `vocabulary::terms::EffectKind::Nothing`, `vocabulary::SNAKE`, `vocabulary::testing::NESSIAN_ASP`
  and `verdigris_rule_engine::MONSTROUS`. No `lele.toml` or `clippy.toml` change; no new lint
  relaxations.

### Heads-up for other branches

- `monstrosity(n)` reads like the printed action (`activated(cost![6, G], monstrosity(4))`) and
  uses the existing `BecomeDesignation` event, so it inherits the 5b zone-change cleanup.
- 701.37c (“the value of X as that permanent became monstrous”) is not modelled; no current card
  fixture refers to that value. A future “when this becomes monstrous” trigger needs a definition
  over `Did<BecomeDesignation>` filtered by `MONSTROUS`.

## 2026-12-05

### Agreed with the user

- Step 4a of `.local-run/orchestrator/2026-12-05-next-keywords/PLAN.md`: cycling 702.29 with
  activation from hand and a discard-self cost. Spelling changed from `discard(THIS)` to
  `discard_this()` because `discard(Amount)` is already an effect. `logic::Cost` gained `Hash` so
  it can be a keyword parameter under the existing blanket `KeywordParams` impl.

### Changed

- No commit. The partial implementation is left uncommitted at `51b8fcc0` because the final draw
  assert in `cycling_from_hand_discards_itself_as_a_cost_and_draws_a_card` is red after 3 debug
  runs (test-run cap). Details, error lines and ranked hypotheses are in
  `.local-run/orchestrator/2026-12-05-next-keywords/report-4a-cycling.md`.
- `just fmt`, `just clippy`, `just lint` green; a filtered full test run excluding the red test name
  passed 1617 tests / 25 skipped.

### Touched outside the home area

- `crates/rule-engine/**` beyond the legality paths and `crates/vocabulary/**` (shared, additive),
  under this job's explicit leash. New public items other branches will read:
  `vocabulary::card_text::discard_this`, `vocabulary::card_text::cycling`,
  `vocabulary::terms::{SelfCost, Modification::Activated}`, `ActivatedAbility::from`,
  `ActivationCost::self_cost`, `logic::Cost: Hash`, `vocabulary::testing::SECLUDED_STEPPE`,
  `verdigris_rule_engine::stack::UnpaidCost::self_cost`. No `lele.toml`/`clippy.toml` change.

### Heads-up for other branches

- Every `Modification` exhaustive match gained an `Activated(_) => None` arm
  (`with_keyword_triggers`, `keyword_restriction_ids`, `rule_registry`); script literals of
  `ActivationCost`/`UnpaidCost` gained `self_cost: None` and `ActivatedAbility` patterns gained
  `..`. Rebase conflicts should keep those arms/fields.
- The keyword now grants an activated ability from the card's own definition; 702.29b–f,
  granted cycling from another effect, and Datalog translation of `Modification::Activated`
  remain follow-ups.

## 2026-12-05 (retry, completion)

### Agreed with the user

- Orchestrator restarted the test cap and accepted the ~14-file footprint; no split. A separating
  experiment (temporary asserts/tracing, removed before the commit) ran before any production edit.

### Changed

- `feat(vocabulary): cycling 702.29 + activation from hand and discard-self cost` (this commit):
  the partial work from the handback entry was completed. The red final-draw assert was a stale
  test entity handle (`zones/move_object.rs:17` respawns a moved card), disproving the engine
  hypotheses; the test now asserts `game.moved(bears).to(HAND).of(p1)`. No engine fix was needed.
- Gates all green: `just fmt`, `just clippy`, `just lint`, `just test` (1619 passed, 24 skipped).
  Full detail in `.local-run/orchestrator/2026-12-05-next-keywords/report-4a-cycling.md`.

### Touched outside the home area

- Same paths and new public API as the preceding 2026-12-05 entry; no config changes and no new
  lint relaxations. The temporary `eprintln!` in `r608_2_r608_2c_resolve.rs` was removed.

### Heads-up for other branches

- After a zone move, look cards up again or use `game.moved(..)`; an `Entity` from before the move
  is stale. `AbilityOnStack.source` also keeps the pre-move entity; effects reading source
  characteristics after cycling need LKI (CR 113.7a) in a later job.

## 2026-12-05 (equip 702.6)

### Agreed with the user

- Orchestrator approved the handback's H1 (the attach test asserted before priority passed) and
  granted two further runs of that test. Plain `activated(cost, attach(THIS).to(target(..)))`
  was used instead of the closure form: `activated` takes a finished effect, so the closure needs a
  new overload; the plain form reads like the printed Oracle text.

### Changed

- `feat(vocabulary): equip 702.6 + sorcery-speed activation and attach` (this commit): keyword
  `equip`, `terms::Timing` + `.only_as_a_sorcery()`, `attach(THIS).to(..)` via a new `Attach` event
  and `r701_3_attach` reusing `cards::Enchanting`, `equipped()` reusing the same attachment,
  sorcery-timing legality in `r602_2`, Bonesplitter fixture and four MockGame tests. Updated the
  resolution-pipeline system-count characterization from 60 to 62.
- Gates all green: `just fmt`, `just clippy`, `just lint`, `just test` (1625 passed, 24 skipped).
  Full detail in `.local-run/orchestrator/2026-12-05-next-keywords/report-4b-equip.md`.

### Touched outside the home area

- `crates/vocabulary/**` is shared and was changed additively: new `Timing`, `EffectKind::Attach`,
  `events::Attach`, `card_text::effects::attach`, `equipped()` condition/filter/static, `EQUIPMENT`
  subtype, keyword `r702_6a_equip`, and a `timing` field on both `ActivatedAbility` variants
  (default `Instant`). No `lele.toml` or `clippy.toml` change.

### Heads-up for other branches

- The new `timing` field breaks exhaustive `ActivatedAbility` literals; use `..` or set it.
  `equipped()` and `enchanted()` share the `Enchanting` component — do not add a second one.
  301.5c unattach SBA, 701.3c timestamps and 702.6c/d/e remain unimplemented (noted in files).

## 2026-12-05

### Agreed with the user

- propose-next-keywords works on the verdigris-datalog branch and dir, keeps a CR 702 checklist
  (`KEYWORDS.md`, regenerated by `gen_keywords.py`), and always shows full code previews.
- Reuse existing definitions/consts/structs (compose with `&`) unless the CR timing makes the
  composition wrong. Example: `ATTACK_AND_ISNT_BLOCKED` stays named because of 509.3g.
- Rules questions such as LKI are answered from the CR and online sources, not left as `// ?`.

### Changed

- Skills only: `propose-next-keywords` (SKILL.md, KEYWORDS.md, gen_keywords.py) and
  `verdigris-style/references/SMELLS.md` (reuse and `&` smells).

### Touched outside the home area

- None (skills under `.opencode/skills/`).

### Heads-up for other branches

- New SMELLS entries apply to all card and keyword work: reuse existing pieces before adding new ones.

## 2026-12-05

### Agreed with the user

- Implemented frenzy (CR 702.68) as a keyword-amount triggered ability using `ATTACK_AND_ISNT_BLOCKED` (509.3g timing, not `ATTACK & ...`), per worker task.

### Changed

- `feat(vocabulary): frenzy 702.68` (pending hash): added `frenzy(n)` keyword (`r702_68a_frenzy.rs`), registered keyword exports, added `SLIVER` subtype, added `Frenzy Sliver` test fixture (vocabulary + rule-engine), and added a MockGame test in `r509_3g_attacks_and_isnt_blocked.rs`.

### Touched outside the home area

- None (vocabulary + rule-engine + branch note/report).

### Heads-up for other branches

- New keyword `frenzy(n)` and `FRENZY_SLIVER` fixture are available; `SLIVER` subtype constant added to vocabulary constants.

## 2026-12-05

### Agreed with the user

- Implemented poisonous (CR 702.70) as a keyword-amount triggered ability, per worker task.
- Task suggested Marsh Viper as test card; Scryfall Oracle shows Marsh Viper is not keyworded poisonous ("Whenever this creature deals damage..." any damage, old wording). Used real keyworded card Virulent Sliver ({G}, 1/1 Sliver, "All Sliver creatures have poisonous 1.") instead, matching Frenzy Sliver pattern.

### Changed

- `feat(vocabulary): poisonous 702.70` (pending hash): added `poisonous(n)` keyword (`r702_70a_poisonous.rs`, CR 702.70a/b + 122.1f quoted), registered keyword exports, added `VIRULENT_SLIVER` test fixture (vocabulary + rule-engine), and added a MockGame test in `r510_3a_combat_damage_triggers.rs`.

### Touched outside the home area

- None (vocabulary + rule-engine + branch note/report).

### Heads-up for other branches

- New keyword `poisonous(n)` and `VIRULENT_SLIVER` fixture are available. Trigger uses `THIS.provided(DEAL_COMBAT_DAMAGE & player().of(recipient()))` and effect `|dealt| (n * POISON).on(dealt.recipient())` (TriggerArg recipient).

## 2026-12-05 (afterlife)

### Agreed with the user

- Implemented afterlife N (CR 702.135) as a dies-trigger keyword that creates N 1/1 white and black Spirit creature tokens with flying.
- Test card: Ministrant of Obligation ({2}{W}, Human Cleric 2/1, Afterlife 2), Oracle-verified on Scryfall.

### Changed

- `feat(vocabulary): afterlife 702.135`: added `afterlife(n)` keyword (`r702_135a_afterlife.rs`), keyword-owned Spirit token definition reused by testing fixture, added `SPIRIT_TOKEN` + `MINISTRANT_OF_OBLIGATION` fixtures (vocabulary + rule-engine), registered exports, and added MockGame dies-trigger test in `r603_6c_r700_4_leaves_the_battlefield.rs`.

### Touched outside the home area

- None (vocabulary + rule-engine + branch note/report).

### Heads-up for other branches

- New keyword `afterlife(n)` and `SPIRIT_TOKEN` / `MINISTRANT_OF_OBLIGATION` fixtures are available. Spirit token color is modeled via `cost![W,B]` (existing token color convention).

## 2026-12-05 (mentor)

### Agreed with the user

- Implemented mentor (CR 702.134) as an attack trigger that puts a +1/+1 counter on target attacking creature with less power; equal/greater power is not a legal target (608.2b).
- Test card: Sunhome Stalwart ({1}{W} 2/2 Human Soldier, First strike, Mentor), Oracle text verified on Scryfall.

### Changed

- `feat(vocabulary): mentor 702.134` (pending hash): added `mentor()` keyword (`r702_134a_mentor.rs`, CR 702.134a/b/c + 608.2b quoted), registered keyword exports, added `SUNHOME_STALWART` fixture (vocabulary + rule-engine), added MockGame test in `r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.rs`, and added Datalog pick-filter support for object-relative characteristic comparisons (`translate_pick_characteristic`) so the target filter is translatable.

### Touched outside the home area

- None (vocabulary + rule-engine + branch note/report).

### Heads-up for other branches

- New keyword `mentor()` and `SUNHOME_STALWART` fixture are available. New `DatalogLegality::translate_pick_characteristic` grounds a relative characteristic comparison (e.g. `power().is(less_than(power().of(THIS)))`) against the ability source in a target pick filter; previously such filters were untranslatable and produced no legal targets.

## 2026-12-05 (token colors)

### Agreed with the user

- Tokens get no mana cost (111.3) and no mana value (202.3a); token colors come from the creating effect as `stated_colors` (105.2/202.2e/111.3). Default token name is `<Subtype> Token` (111.4), derived at creation when the name is empty.
- Builder shape (user update): `cards::token([WHITE]).creature(pt!(1, 1)).subtype(SOLDIER)`; added `CardDefinition::{creature, artifact}` and `WHITE/BLUE/BLACK/RED/GREEN` constants.

### Changed

- `fix(vocabulary): tokens have no mana cost; colors and name per 111.3-111.4` (pending hash): added `stated_colors` to `CardDefinition` and unioned cost + stated colors in `colors()` (WUBRG, dedup); added `cards::token(colors)` and `CardDefinition` type builders; added color constants and root exports; updated Soldier/Knight/Spirit token fixtures to token builder (no mana cost); derived empty token names from subtype ids at creation in rule-engine `effect_output::write`; updated parser Soldier token parse to new shape; extended existing `r701_7a_create_tokens` test (red-first) to assert Soldier tokens are white and have default mana cost.

### Touched outside the home area

- None (vocabulary + rule-engine + parser + branch note/report).

### Heads-up for other branches

- `CardDefinition` now has `stated_colors: Vec<Color>` (all literals must include it). Tokens should be built with `cards::token([COLORS]).creature(pt).subtype(...)`; mana cost on tokens is wrong per 111.3/202.3a.

## 2026-12-05 (outlast)

### Agreed with the user

- Implemented outlast (CR 702.107a) as a keyword (activated ability: cost + {T}, put a +1/+1 counter on this creature, sorcery only). No lele.toml/clippy.toml changes.

### Changed

- `feat(vocabulary): outlast 702.107` (pending hash): added `outlast(cost)` keyword (`r702_107a_outlast.rs`), registered exports, added `tap_this()` activation-cost helper (`PermanentActivation::Tap`) alongside `untap()`, added Disowned Ancestor fixture (vocabulary + rule-engine, Scryfall-verified), added 3 MockGame tests in `r602_2_activate_ability.rs` (activation pays cost/taps/adds +1/+1 counter; cannot activate during combat; cannot activate when tapped).
- Engine fix: `r602_2_activate_ability.rs` now applies tap-cost on activation (was only handling untap); `r601_2g_mana_abilities.rs` and `r601_2h_pay.rs` roll back tap cost symmetrically on failed activation.

### Touched outside the home area

- None (vocabulary + rule-engine + branch note/report).

### Heads-up for other branches

- New keyword `outlast(cost)` and `DISOWNED_ANCESTOR` fixture are available. `tap_this()` exists for {T} activation costs (`tap()` name remains the EventVerb in replacements). Non-mana activated abilities with tap costs now actually tap the source.

## 2026-12-05

### Agreed with the user
- Add reinforce N (CR 702.77) as a keyword with params (amount, cost), using the same seams as cycling (hand-only activated ability, discard as cost) and renown/counter puts; red-first MockGame test in `r602_2_activate_ability.rs`.

### Changed
- `feat(vocabulary): reinforce 702.77` — added `keywords::reinforce(n, cost)` (`r702_77a_reinforce.rs`) quoting CR 702.77a/702.77b; registered in vocabulary keywords/card_text exports and vocabulary + rule-engine test fixtures; added Burrenton Bombardier (Scryfall oracle 13ec2390-e08a-4645-99e9-bac7e41917bb) as the real card fixture; added `KITHKIN` subtype constant (needed by the card). MockGame tests: reinforce from hand discards self, pays cost, targets a creature, puts N +1/+1 counters on resolution; reinforce cannot be activated from the battlefield.

### Touched outside the home area
- `crates/vocabulary/src/constants.rs` and `crates/vocabulary/src/lib.rs` (added `KITHKIN` subtype constant/export) — shared vocabulary constant read by any crate using subtypes.

### Heads-up for other branches
- New keyword `reinforce(n, cost)` and new fixture `BURRENTON_BOMBARDIER`/`KITHKIN`; no rule-engine behavior changes beyond the new tests.

## 2026-12-05 (living weapon, typed `.then`)

### Agreed with the user

- Followed the read-only plan `.local-run/orchestrator/2026-12-05-keywords-round2/plan-7-then.md` with the decided change: no `reference` field on `logic::Target`; reuse `is(role)` (`logic::Condition::Is`) inside a `Filter` built from `From<Condition> for Filter`. `&`/`follow_ups` stays plain sequencing; `then` is a full `Effect` with a typed result handle, exposed only by `creates()` via `CreatesEffect::then(|created| ..)`. Engine keeps `perform` pure: `write` spawns and returns the created entities, the caller applies the follow-up. No lele.toml/clippy.toml change and no `#[allow(clippy::..)]`.

### Changed

- `feat(vocabulary): living weapon 702.92 + typed then on effects` (pending hash): added `living_weapon()` keyword (CR 702.92a), `Created` handle + `ArgRef::Created`, `Effect.then`, `From<ArgRef> for Target` using `is(role)`, `CreatesEffect` with `.then(...)`, `GERM` subtype and `PHYREXIAN_GERM_TOKEN`/`FLAYER_HUSK` fixtures (Scryfall-verified Oracle text); engine carries `then` through `EffectOutput::CreateTokens`, `write` returns the spawned entities, `EffectPerformer::perform_and_write` applies typed follow-ups with `EffectContext::with_created` binding the created token as the chosen attach target; red-first test `living_weapon_creates_a_germ_and_attaches_the_equipment` in `r701_3_attach.rs` (Germ 1/1 survives and is equipped).

### Touched outside the home area

- `crates/rule-engine/**` (engine plumbing, fixtures and rule test) and `crates/parser/mtds/spell_line/create_rest.rs` (one mechanical `.into()` for `creates()`'s new `CreatesEffect` return type) — outside this branch's legality home area.
- `crates/vocabulary/**`: `Effect` gains `then`, `creates()` now returns `CreatesEffect`, `ArgRef` gains `Created`, `GERM` constant added; shared types read by every crate.

### Heads-up for other branches

- `logic::Effect` literals must include `then` (26 fixed mechanically); `card_text::creates()` now returns `CreatesEffect` (convert with `.into()` where a plain `Effect` is needed); `EffectOutput::write` now returns `(Vec<Entity>, Option<Effect>)`; `EffectContext` gains `created` and `with_created`; `EffectPerformer::perform_and_write` is the call site-safe way to perform and write chained effects.
- `ArgRef` is non-exhaustive in engine `resolve` matches (new `Created` arm means "nothing"); `rules::Rules::resolve` still cannot resolve `Created` — only the `then` context can.

## 2026-12-05 (For Mirrodin!)

### Changed
- `feat(vocabulary): for mirrodin 702.163` — added `for_mirrodin()` keyword (`r702_163a_for_mirrodin.rs`, CR 702.163a) copying living weapon shape: on ENTER creates a 2/2 red Rebel creature token then attaches this Equipment to it. Added `REBEL` subtype constant/export, Rebel token fixture (`keywords::r702_163a_for_mirrodin::rebel_token`) and real card fixture Barbed Batterfist ({1}{R}, Scryfall oracle 93c2b91d-7d4e-483c-a11f-4a525f881503; "For Mirrodin!", equipped gets +1/-1, equip {1}) in vocabulary + rule-engine fixtures/all_cards. MockGame test `for_mirrodin_creates_a_rebel_and_attaches_the_equipment` in `r701_3_attach.rs` asserts the Rebel token is on the battlefield and the Equipment is attached to it (P/T 3/1 via +1/-1).

### Touched outside the home area
- `crates/vocabulary/src/constants.rs` and `crates/vocabulary/src/lib.rs` (added `REBEL` subtype constant/export).

### Heads-up for other branches
- New keyword `for_mirrodin()` and fixtures `BARBED_BATTERFIST`/`REBEL_TOKEN`; no engine behavior changes.

## 2026-12-06 (decayed + delayed triggers)

### Agreed with the user
- Followed the read-only plan `.local-run/orchestrator/2026-12-05-keywords-round2/plan-9-delayed.md` and the orchestrator's follow-up decisions: `sacrifice_object` as the new public name, `BeginningOfNext(logic::Step)` generalizing `BeginningOfNextCleanup` (constructor kept for Waylay), "at end of combat" = start of the end of combat step (CR 511.2), consume the delayed trigger on fire (603.7b), and reuse the existing `TriggerQueue`/`Attempt<Sacrifice>` path. No lele.toml/clippy.toml change and no `#[allow(clippy::..)]`.

### Changed
- `feat(vocabulary): decayed 702.147 + delayed triggers 603.7` — added `decayed()` keyword (`r702_147a_decayed.rs`, CR 702.147a: can't block + attack trigger creating a delayed "at end of combat" sacrifice), `sacrifice_object(target)`, `delayed(ability)`, `the_next(step)` and `EffectKind::{SacrificeObject, CreateDelayedTrigger}`; engine adds standalone `stack::DelayedTrigger`, `EffectOutput::CreateDelayedTrigger`, a `SacrificeObject` performer arm reusing the 701.21a pipeline, and `__rules__/r603_7_delayed_triggered_abilities.rs` (fire once at `StepStarted`). Generalized the two old `BeginningOfNextCleanup` matches. Fixture `DECAYED_ZOMBIE_TOKEN` is the real 2/2 black Zombie token from Jadar, Ghoulcaller of Nephalia (Scryfall-verified). Red-first tests: `a_decayed_attacker_is_sacrificed_when_the_end_of_combat_step_begins` (r603_7) and `a_decayed_creature_cant_block` (r511_2).

### Touched outside the home area
- `crates/vocabulary/**` (shared bottom layer: new `TriggerEvent` variant, effect kinds, builders, keyword, testing card) and `crates/rule-engine/**` (outside this branch's legality home area): engine plumbing, registration and MockGame tests.

### Heads-up for other branches
- `TriggerEvent::BeginningOfNextCleanup` is gone; use `BeginningOfNext(logic::Step)` or keep using the unchanged `beginning_of_next_cleanup()` constructors. `EffectKind` has two new variants (exhaustive matches need arms); `EffectOutput` too. `get::<stack::DelayedTrigger>` is a standalone component, not a battlefield marker (survives zone changes per 603.7c). `GameHistory::record` writes one row per event *argument*, so counting `did_rows::<E>()` rows does not count events.

## 2026-12-06 (scavenge)

### Agreed with the user
- Followed `.local-run/orchestrator/2026-12-05-keywords-round2/plan-11-graveyard.md` with the decided answers: effect spelling `target(1, creature()).get(power().of(THIS) * PLUS_ONE_PLUS_ONE)`; generic zone activation (the zone is matched by `.from(zone)`, battlefield stays controller-only); LKI power from 608.2h/113.7a via the existing freeze-on-leave mechanism; quote 702.97a only (no 702.97b in this CR). Unearth is a later job. No lele.toml/clippy.toml change and no `#[allow(clippy::..)]`.

### Changed
- `feat(vocabulary): scavenge 702.97 + graveyard activation and exile-self cost` (pending hash): new `scavenge(cost)` keyword (`r702_97a_scavenge.rs`) = mana cost + `exile_this()` self cost + `.from(GRAVEYARD).only_as_a_sorcery()`, effect `target(1, creature()).get(power().of(THIS) * PLUS_ONE_PLUS_ONE)`. Added `SelfCost::Exile`, `exile_this()`, a `Mul<CounterId>` impl for `CharacteristicOf` and `PLANT` subtype. `r602_2` now lets any matched non-battlefield ability be activated by the card's owner; `r601_2h_pay` announces `Attempt<Exile>` for the self cost, reusing the `r701_13a_exile` pipeline and its `LeftZone`/`LastKnown` snapshot. Real card fixture Dreg Mangler (Scryfall: `{1}{B}{G}`, 3/3, Plant Zombie, haste + scavenge `{3}{B}{G}`) in both fixture registries; `PlayerSetup::graveyard(...)` added to MockGame. Red-first test `scavenge_exiles_from_the_graveyard_and_puts_counters_equal_to_last_known_power` failed with `CannotActivateAbility` before the engine fix and now passes; negative tests cover battlefield and instant-speed rejection.

### Touched outside the home area
- `crates/rule-engine/**` (rule systems, MockGame builder, fixtures/tests) is outside this branch's legality home area; `crates/vocabulary/**` is the shared bottom layer (`SelfCost` gains a variant, new builders, `CharacteristicOf` trait impl, new `PLANT` constant, new keyword/fixture). No `crates/parser/**` edit was needed.

### Heads-up for other branches
- `abilities::SelfCost` is non-exhaustive for downstream matches (new `Exile` variant); `exile_this()` is the new builder. `r602_2` now accepts owner activation from every non-battlefield zone an ability names, not just hand. `MockGame` gained `PlayerSetup::graveyard(...)`; `MockGameBuilder::spawn_graveyard` is the new helper (keeps `spawn_game` under clippy's line limit). `scavenge()` / `DREG_MANGLER` are available to all crates.

## 2026-12-06 (mobilize)

### Agreed with the user
- Followed `.local-run/orchestrator/2026-12-05-keywords-round2/plan-10-mobilize.md` with the orchestrator's decisions: one generic `RESULT_OBJECTS` ArgId (no keyword-local `TOKENS`), `DelayedTrigger.objects`, single-defending-player attack event used for 508.4, Dalkovan Packbeasts (Scryfall tdm/7) as the real test card, and a `# Notes` entry for the unmodelled planeswalker/battle choice.
- Red first: the `BecomeAttacking` writer was stubbed until `assert!(game.is_attacking(token))` failed, then implemented. No lele.toml/clippy.toml change and no `#[allow(clippy::..)]`.

### Changed
- `feat(vocabulary): mobilize 702.181 + tokens entering attacking` (this commit): `mobilize(n)` creates N 1/1 red Warrior tokens entering tapped and attacking, then sacrifices them at the beginning of the next end step (702.181a). New generic effects `attack_with(..)` (508.4, inserts `cards::Attacking` without a declaration, so no attack triggers) and `sacrifice_objects(..)` (701.21a/603.7c, one `Attempt<Sacrifice>` per named entity). Delayed triggers carry the creating effect's objects in `TriggerEventArgs` under `RESULT_OBJECTS`. New `OX` subtype, real Dalkovan Packbeasts test card, and a new MockGame test in r603_7 covering tokens tapped+attacking, no token attack triggers, 3 points of combat damage, and three sacrifices at the next end step. Full report: `.local-run/orchestrator/2026-12-05-keywords-round2/report-10-mobilize.md`.

### Touched outside the home area
- `crates/rule-engine/**` (rule systems, effect performer/output, stack, fixtures/tests) is outside this branch's legality home area; `crates/vocabulary/**` is the shared bottom layer (new keyword, effect kinds, builders, ArgId, `OX` constant). No `crates/parser/**` edit was needed.

### Heads-up for other branches
- `EffectKind`, `EffectOutput`, `TriggerQueue::push_checked` and `EffectPerformer` are non-exhaustive/incompatible for downstream matches and calls: new `SacrificeObjects`/`BecomeAttacking` kinds, new `CreateDelayedTrigger.created`/`BecomeAttacking` outputs, `push_checked` gains a `TriggerEventArgs` parameter, and `EffectPerformer::perform_reference_effects` is the new delegate for reference-based effects. `DelayedTrigger` gains `objects: Vec<Entity>`; unearth (603.7c) can reuse `RESULT_OBJECTS`.

## 2026-12-06 (unearth, resumed)

### Agreed with the user
- Job 12/12a: `unearth(cost)` per 702.84a (no 702.84b/c exists in this CR file), Dregscape Zombie Scryfall-verified, typed 400.7j follow-up, stated gain durations (611.2a), generic 603.7e delayed-trigger controller, and the decided object-reference syntax (`put(THIS).from(ZONE)`, `returned.new_object()`, `it.gain(kw).until_end_of_game()`, `exile(it)`, `END_STEP`). Root cause of the delayed-exile failure was `exile(x)` making `x` a 115.1d target, so object references now fill `effect.object`, not `effect.target`. No lele.toml/clippy.toml change, no `#[allow(clippy::..)]`, no new `Change` variant.

### Changed
- pending: `feat(vocabulary): unearth 702.84 + object references are not targets` — unearth keyword, `logic::EffectSubject` and reference-vs-target builders, `put(...).from(...)`, `Lasting::until_end_of_game`, `END_STEP`, delayed-trigger `RESULT_OBJECTS` → `context.created`, `PendingTrigger.controller`, r400_7j follow-up rule, five MockGame tests; full report in `.local-run/orchestrator/2026-12-05-keywords-round2/report-12-unearth.md`.

### Touched outside the home area
- `crates/rule-engine/**` (rule systems, effect performer, stack, fixture/test helpers) is outside this branch's legality home area; `crates/vocabulary/**` is the shared bottom layer (new keyword, effect subject, builders, duration variant, constant rename). No `crates/parser/**` edit was needed.

### Heads-up for other branches
- `card_text::{destroy, exile, counter, regenerate, double_power, sacrifice_object}` now take `impl Into<logic::EffectSubject>`; `logic::Effect` has a public `then` builder and `terms::EffectKind::PutIntoZone`/`events::PutIntoZone` gained a `from` field. `END` was renamed `END_STEP`. `terms::Duration` gained `UntilEndOfGame`. `PendingTrigger` gained `controller: Option<PlayerId>`; `TriggerQueue::push_checked_with_controller` is the delayed-trigger entry point. `EffectOutput`/`Change` are unchanged.

## 2026-12-06 (base-form definition names)

### Agreed with the user
- Mechanical rename only, behaviour-preserving: trigger/replacement definition consts and their files move to base form so card text reads `provided(ATTACK)` / `would(DIE)` (verdigris-style RATIONALE 12). DefinitionId strings (CR ids) stay unchanged.

### Changed
- `refactor(vocabulary): definitions in the base form (ATTACK, ENTER, DIE, ...)` (pending hash): renamed `ENTERS/DIES/BECOMES_BLOCKED/BLOCKS_A_CREATURE/DEALS_COMBAT_DAMAGE/ATTACKS_ALONE/ATTACKS/BLOCKS/ATTACKS_AND_ISNT_BLOCKED/GAINS_LIFE` to `ENTER/DIE/BECOME_BLOCKED/BLOCK_A_CREATURE/DEAL_COMBAT_DAMAGE/ATTACK_ALONE/ATTACK/BLOCK/ATTACK_AND_ISNT_BLOCKED/GAIN_LIFE`, renamed matching definition files, and updated mod/use/const references across vocabulary, rule-engine, parser, skills, and docs. `TEST_ATTACKS_ALONE` fixture renamed to `TEST_ATTACK_ALONE` for consistency.

### Heads-up for other branches
- Every renamed definition const/module is a breaking identifier rename; update references to the new base-form names (`ATTACK_ALONE`, `BECOME_BLOCKED`, `BLOCK_A_CREATURE`, `DEAL_COMBAT_DAMAGE`, `ATTACK_AND_ISNT_BLOCKED`, `GAIN_LIFE`, `ENTER`, `DIE`, `ATTACK`, `BLOCK`).

## 2026-12-06

### Agreed with the user

- `creates(count, definition)` in `vocabulary::card_text::effects` takes `impl Into<logic::TokenDefinition>` (dropping `const`); token fns passed without type-annotated `let`/`.into()` in card text call sites. Fn-item/type inference required `const fn` pointers in keyword files to satisfy clippy (`as_conversions` deny).
- Shared “card-defined” test tokens (Soldier from Raise the Alarm, Knight from Waylay, decayed Zombie token) moved to `crates/vocabulary/src/testing/tokens/` (one file each), re-exported from `vocabulary::testing::tokens` and `vocabulary::testing`. CR-rule-defined tokens stay in their keyword files (702.92a Germ in `r702_92a_living_weapon.rs`, 702.135a Spirit in `r702_135a_afterlife.rs`, 702.181a Warrior in `r702_181a_mobilize.rs`, 702.163a Rebel in `r702_163a_for_mirrodin.rs`); their `testing/cards/*_token.rs` wrappers remain.
- Remove `.into()`, `ArgRef::from(..)`, `logic::Target::from(..)`, and type-annotated `let` from card text in `vocabulary/src/keywords/**`, `vocabulary/src/testing/cards/**`, `rule-engine/src/testing/__fixtures__/cards/**` where practical (one remaining `.into()` in `test_never_buried.rs` left with note).

### Changed

- `refactor(vocabulary): shared test tokens and no conversions in card text` (this commit):
  - `creates` signature change in `vocabulary/src/card_text/effects.rs`; adjusted keyword token creation call sites; moved Soldier/Knight/decayed zombie token definitions to `vocabulary/src/testing/tokens/*`; updated `raise_the_alarm.rs`/`waylay.rs` to use shared tokens without arg `.into()`; fixed a redundant `.into()` in `rule-engine/mtds/effect_performer/perform_and_write.rs` for clippy.
  - Gate: `cargo fmt --all`, `just fmt`, `just clippy`, `just lint`, `just test` (1658 passed, 24 skipped). Report: `.local-run/orchestrator/2026-12-05-keywords-round2/report-T1-tokens.md`.

### Touched outside the home area

- `crates/rule-engine/mtds/effect_performer/perform_and_write.rs` (test helper): removed redundant `.into()` after `creates` API change (required for `just clippy`).
- `crates/vocabulary/src/testing/mod.rs`, `crates/vocabulary/src/testing/cards/mod.rs`: re-exports/module wiring for moved tokens and retained `SPIRIT_TOKEN` export.

### Heads-up for other branches

- `card_text::effects::creates` no longer accepts a bare non-`Into<TokenDefinition>` shape in practice; pass `impl Into<logic::TokenDefinition>` (e.g. a `fn() -> CardDefinition` item via a `const fn` pointer where clippy’s `as_conversions` deny applies, as done in keyword files).
- Shared test tokens for Raise the Alarm / Waylay / decayed zombie are under `vocabulary::testing::tokens::{SOLDIER_TOKEN, KNIGHT_TOKEN, DECAYED_ZOMBIE_TOKEN}` (also re-exported from `vocabulary::testing::*`). Downstream code importing from old `vocabulary::testing::cards::*` paths for those three moved; prefer the re-exports in `vocabulary::testing`.
- One known leftover: `rule-engine/src/testing/__fixtures__/cards/test_never_buried.rs` still has `PutIntoGraveyard::OBJECT.into()` (needs `Change::Instead.holder` API change) — tracked in the report.

## Follow-up 2 (2026-12-06)

### Agreed with the orchestrator

- Ability builders take a closure whose return converts into `logic::Effect` (`impl Into<logic::Effect>` semantics), so card text can pass `creates(count, token_fn)` directly with no trailing `.into()` and no `*_TOKEN_FN` consts.
- `card_text::creates` takes a concrete `fn() -> logic::CardDefinition` pointer; runtime `logic::TokenDefinition` values go through `CreatesEffect::of` instead.

### Changed

- `refactor(vocabulary): tokens passed by name in card text` (this commit):
  - `vocabulary/src/card_text/effects.rs`: added `pub const fn CreatesEffect::of(count, definition: logic::TokenDefinition)`; `creates(count, token: fn() -> logic::CardDefinition)` delegates to it.
  - `vocabulary/src/card_text/abilities.rs` (`whenever`/`when`/`at`) and `vocabulary/src/logic/card_definition.rs` (`at`/`when`/`whenever`): closure returns are generic `R: Into<logic::Effect>` (Rust rejects nested `impl Trait` in an `Fn` return with E0562); `whenever` applies `.into()` when storing the effect.
  - Removed the four `*_TOKEN_FN` consts; keyword card text passes `germ_token`, `spirit_token`, `warrior_token`, `rebel_token` by name (afterlife has no `.into()`).
  - Parser (`create_rest.rs`, `token_kind.rs`) and `rule-engine/mtds/effect_performer/perform_and_write.rs` runtime call sites use `CreatesEffect::of`.
  - Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1658 passed, 24 skipped). Report: `.local-run/orchestrator/2026-12-05-keywords-round2/report-T1-tokens.md`.

### Heads-up for other branches

- `card_text::creates` now takes a concrete fn pointer (`fn() -> logic::CardDefinition`). If you hold a runtime `logic::TokenDefinition`, use `card_text::CreatesEffect::of(count, definition)` instead of `creates`.
- The ability-builder closure bound is `FnOnce(H) -> R where R: Into<logic::Effect>`; closures returning `logic::Effect` (the common case) still work unchanged. `CardDefinition::at/when/whenever` were updated too.

## Z1 zone-change prep (2026-12-06)

- `feat(vocabulary): if_(subject) and zone_is(zone)`:
  - `vocabulary/src/card_text/statics.rs`: added `if_(filter)`; `if_a(filter)` delegates to it.
  - `vocabulary/src/logic/filter.rs`: `From<terms::This> for Filter` resolves to `Filter::source()` so `if_(THIS)` means "if this object would...".
  - `vocabulary/src/logic/condition.rs` + `vocabulary/src/card_text/conditions.rs` + `card_text/mod.rs`: added `Condition::ZoneIs(ZoneName)` and `card_text::zone_is(zone)` ("the subject is the zone entity of the named zone", 400.1).
  - `vocabulary/mtds/condition/unsupported.rs`: `ZoneIs` is explicitly Datalog-untranslatable (`EngineError::Untranslatable { what: "Condition::ZoneIs" }`), never silent false.
  - `rule-engine/src/rules/rules.rs` + `mtds/rules/eval_with_proposal.rs`: runtime eval inlined as `Rules::eval_zone_is` (`zones.contains(zone, subject)`); `Condition::ZoneIs` wired in `eval_with_proposal`.
  - `rule-engine/src/statics/mod.rs` + `src/prelude/mod.rs`: re-exported `if_`.
  - `vocabulary/src/keywords/r702_84a_unearth.rs`: replaced `if_a(logic::Filter::source())` with `if_(THIS)` (the `.would::<..>()` stays until Z3).
- Lint-forced deviation from plan Z1: `eval_zone_is` was inlined in `rules.rs` (`#[rustfmt::skip]` one-liner) instead of `mtds/rules/eval_zone_is.rs` because LELECORE014 rejects a one-liner delegate body file.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1659 passed, 24 skipped).

## Z2 zone-change (2026-12-06)

- `refactor(vocabulary): PutIntoZone names its from and to zones`:
  - `vocabulary/src/events/put_into_zone.rs`: `PutIntoZone` now carries `from: Entity` and `to: Entity` as `#[arg]`s (zone entities, 400.1/400.7) plus the existing `cause` arg; arg order is `[OBJECT, FROM, TO, CAUSE]` (Datalog `event_refs` binds the first two). The destination spec remains as non-arg `zone: terms::Zone` so `r400_3` keeps 400.3/110.2a authority (named deviation from D2, see report). Doc main quote kept as 400.3 (short) with 400.6/400.1/404.1/701.8a/701.13a/110.2a/610.3c/122.6a verbatim in See also to satisfy `clippy::too_long_first_doc_paragraph`.
  - `rule-engine/mtds/effect_performer/perform_special_effects.rs`: resolves `from` (object's current zone entity, enforcing the effect's optional from-zone-name constraint) and `to` (`answers.zone_entity(...)`) when building a `PutIntoZone` event.
  - `rule-engine/src/rules/rules.rs`: added `Rules::zone_entity(zone, event, owner)` (resolves a `terms::Zone` spec to a zone entity). Inlined as a plain impl method (LELECORE014 rejected a one-liner delegate body file; LELECORE009/LELE027 shaped placement) instead of the plan's `mtds/rules/zone_entity.rs` + delegate shell.
  - `rule-engine/__rules__/r400_3_put_into_zone.rs`: 400.7 from-check is now identity (`in_zone == event.from`).
  - `rule-engine/__legality_rules__/event_args_tests.rs`: extended existing `put_into_zone_args_are_bound` (red-first) to assert `FROM`/`TO` args and the new `[OBJECT, FROM, TO, CAUSE]` order.
- Files listed in plan Z2 but unchanged because no code change was required: `r122_6a_enters_with_counters.rs`, `r400_7j_perform_follow_up_on_moved_object.rs` (still match on non-arg `zone` spec), `vocabulary/src/keywords/r702_84a_unearth.rs` (uses `PutIntoZone::OBJECT` only), `mtds/rules/replacements.rs` (test event is `PutIntoGraveyard`).
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1659 passed, 24 skipped).

## Z3 zone-change (2026-12-06)

- `feat(vocabulary): replacements name their definition`:
  - `vocabulary/src/logic/would.rs`: `Would::of` now takes `(filter, definition: Definition<E>)` and seeds `when` as `Condition::from(definition).of(E::HOLDER)` (not `True`). `Would`/`If::would`/`instead` bound `E: Event + RoleSet`.
  - `vocabulary/src/terms/if.rs`: `if_(...).would::<E>()` removed; `would(definition)` takes the definition.
  - `vocabulary/mtds/would/instead.rs`: tests updated (red-first: `test_usage` changed to `Would::of(creature(), DRAW_FROM_EMPTY_LIBRARY)` and asserted `when == Condition::from(def).of(HOLDER)`; compile-red confirmed before impl).
  - `vocabulary/src/definitions/{draw,draw_from_empty_library,deal_damage}.rs` (new): `DRAW` (121.1), `DRAW_FROM_EMPTY_LIBRARY` (121.4), `DEAL_DAMAGE` (120.2a/120.2b) definitions.
  - `vocabulary/src/{definitions/mod.rs,constants.rs,lib.rs}` + `rule-engine/src/lib.rs`: registered definitions; step constant `DRAW` renamed to `DRAW_STEP` (freeing `DRAW` for the definition).
  - Fixtures migrated to `would(DRAW[_FROM_EMPTY_LIBRARY])`: `vocabulary/src/testing/cards/{laboratory_maniac,thought_reflection}.rs`, `rule-engine/src/testing/__fixtures__/cards/test_painful_lessons.rs`.
- Compiler-forced extras (not in Z3 list): `leyline_of_the_void.rs`, `test_kalitas.rs`, `keywords/r702_84a_unearth.rs` migrated from removed `would::<E>()` to inline `Definition::<E>::event::<E>()` so Z3 compiles alone (Z4/Z5b will replace with named definitions). `mtds/rules/static_changes.rs` expectation updated for the definition-carried `when` (plan listed under Z4; forced by Z3 semantics).
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1659 passed, 24 skipped).

## C1 test tiers (2026-12-06)

- `chore: tp/slow/test-all recipes, tagged previews, render group` (aligned to rust-env-rs §2b):
  - `justfile`: added `tp PACKAGE PATTERN *FLAGS` (one-package nextest, same env prefix as `t`), `slow *FLAGS` (`--ignore-default-filter -E 'test(/_slow(::|$)/)'`), and `test-all: test previews slow` (pre-push aggregate). `previews` now filters `test(/{{ PATTERN }}.*_(png|scene|mp4)_preview(::|$)/)` and runs with `LP_NUM_THREADS=4` (kept `--resend`; Windows/powershell shell lines unchanged).
  - `prek.toml`: pre-push runs one hook `just test-all` (replaced the separate `test` and `previews` hooks).
  - `.config/nextest.toml`: default filter excludes tagged previews and `_slow` (`(::|$)` for rstest cases); added `render` test-group (max-threads 2) overriding tagged previews.
  - `crates/ui/src/views/hand_fan.rs`: renamed plain `hand_fan_card_counts_preview` (+ its 9 rstest cases) to `hand_fan_card_counts_png_preview`; it renders PNG previews, so it keeps the preview tag. It was the only `*_preview` test not already tagged `_png/_scene/_mp4_preview`, and would have leaked into the fast suite under the new default filter.
  - `AGENTS.md` (CLAUDE.md symlink): build block lists `just tp` and `just test-all`.
- Verify: `just tp verdigris-rule-engine unearth` -> 5 passed / 1036 skipped (1 binary). `just slow` -> 0 run / 1683 skipped. `just test` -> 1659 passed / 24 skipped (no previews). `just previews` -> 19 passed (2 slow) / 1664 skipped. Preview count before/after: 19/19 (same set; the one plain preview was renamed to a tagged name).
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` green.

## Z4 zone-change (2026-12-06)

- `feat(vocabulary): definitions for the move events` (plan Z4, red-first):
  - `vocabulary/src/definitions/put_into_zone.rs` (new): `PUT_INTO_ZONE` = `Definition<events::PutIntoZone>` (`400.6/put-into-zone`, default `event::<PutIntoZone>()`).
  - `vocabulary/src/definitions/put_into_graveyard.rs` (new, on today's `PutIntoGraveyard`): `PUT_INTO_GRAVEYARD` = `Definition<events::PutIntoGraveyard>` (`404.1/put-into-graveyard`, default `event::<PutIntoGraveyard>()`); Z5b will re-point it to `PutIntoZone`.
  - `vocabulary/src/definitions/leave_the_battlefield.rs` (new, on `PutIntoZone`): `LEAVE_THE_BATTLEFIELD` = `Definition<events::PutIntoZone>` (`603.6c/leaves-the-battlefield`, default `PUT_INTO_ZONE & zone_is(Battlefield).of(PutIntoZone::FROM)`).
  - `vocabulary/src/{definitions/mod.rs,constants.rs,lib.rs}`: registered the three definitions (exports + `DEFINITIONS`).
  - Replaced the Z3 bridge `Definition::<E>::event::<E>()` with named definitions in card text: `vocabulary/src/testing/cards/leyline_of_the_void.rs` (`PUT_INTO_GRAVEYARD`), `rule-engine/src/testing/__fixtures__/cards/test_kalitas.rs` (`PUT_INTO_GRAVEYARD`), `vocabulary/src/keywords/r702_84a_unearth.rs` (PIG bridge -> `PUT_INTO_GRAVEYARD`; the PutIntoZone+InZone "leave the battlefield" form kept as-is for Z5b per instruction).
  - `rule-engine/src/testing/__fixtures__/cards/test_never_buried.rs`: migrated off the bridge to `PUT_INTO_GRAVEYARD` but kept the raw `Replacement::Rule` shape (holder `OBJECT`, `when = Condition::from(PUT_INTO_GRAVEYARD).of(HOLDER)`) instead of the plan's `if_(THIS).would(...).instead(vec![])` DSL form, because the DSL form changed semantics and broke `r701_17a_mill::a_milled_card_that_is_never_buried_stays_in_its_owners_library` (the milled card is protected by its own replacement while not on the battlefield). Semantics preserved.
  - `rule-engine/src/testing/__fixtures__/cards/test_no_burials.rs`: migrated from `cant::<PutIntoGraveyard>` restriction to a `would(PUT_INTO_GRAVEYARD)` replacement (empty effects) as §6 requires (a `Restrict` with `zone_is(TO)` would be Datalog-untranslatable).
  - `rule-engine/mtds/rules/static_changes.rs` (red-first, existing test `test_usage`): expected `when` changed from bridge to `Condition::from(PUT_INTO_GRAVEYARD).of(HOLDER)`; confirmed green after leyline migration.
  - `rule-engine/__rules__/r701_19a_regenerate.rs`: added `# Notes` (614.8 regeneration is a hand-written `Instead` on `Destroy`, not card text / not a named definition; stays for now).
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1659 passed, 24 skipped).

## Z5a zone-change (2026-12-06)

- `refactor(rule-engine): exile is a zone move` (plan Z5a, red-first):
  - Red-first: moved existing `r701_13a_exile::tests::exiled_knight_tokens_move_to_their_owners_exile_zone` to `r400_3_put_into_zone` and changed the Did assertion from `events::Exile` to `events::PutIntoZone` (object arg). Confirmed red before fold (`0 passed, 1 failed`: no `PutIntoZone` did row while exile still used `Exile` event), green after fold.
  - `vocabulary/src/events/exile.rs` deleted; `events/mod.rs` export removed. `AnyEvent::Exile` removed; `AnyEvent::PutIntoZone` now carries `applied` via `announce_event` (614.5; modified move events keep the applied set).
  - `mtds/effect_performer/perform_destruction_effects.rs`: `EffectKind::Exile` now emits `AnyEvent::PutIntoZone { object, from, to: exile zone, cause, zone: terms::Zone::Exile, counters: [], then: None }` (keeps cause readable as "exiled by X"; owner/in-zone resolved from answers).
  - `__rules__/r701_13a_exile.rs` deleted; `__rules__/mod.rs` / `rules_plugin/register_messages_and_resources.rs` / `rule_registry/engine_ids_and_lists.rs` / `__legality_rules__/event_args_tests.rs` Exile wiring removed.
  - `mtds/rules_plugin/add_state_based_systems.rs`: replaced SBA `Exile` performer with `PutIntoZone` resolved by `r400_3_put_into_zone` (exiles announced during SBA must resolve in SBA).
  - `__rules__/r800_4a_priority_of_a_player_who_left.rs` and `__rules__/r601_2h_pay.rs`: exile announcements emit `Attempt<PutIntoZone>` to the owner's exile zone (from current `InZone`).
  - `__rules__/r400_3_put_into_zone.rs`: sets `StateBasedActionsPerformed` on performed moves (parity with former exile/graveyard performers).
- Compiler/behavior-forced extras (reported): `crates/rule-engine/src/rules/rules.rs` `zone_entity` maps `Zone::Exile` to owner's exile (was `None`; caused exiles to land in wrong player's exile zone and broke scavenge/unearth). `mtds/effect_performer/perform_destruction_effects.rs` test_usage updated to exile a real battlefield object (old test assumed sourceless exile still produced output).
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1658 passed, 24 skipped).

## Z5b-0 (2026-12-06)

- `chore(rule-engine): trace events, settle passes and trigger checks` (plan Z5b-0, pure addition): added `bevy_log` feature + `MockGame` `LogPlugin` gated on `RUST_LOG`; generic `trace_attempt`/`trace_resolve` in `resolved_by`, Did trace in `record_did`, 603.2 detector/match/intervening-if traces, 117.5 pass trace, 613.1 layer/effect traces, 603.10 LastKnown snapshot/freeze traces. No behavior change.
- Proof: `RUST_LOG=verdigris=trace` log excerpt for `creature_that_dies_on_entering_still_triggers_soul_warden` saved in `.local-run/orchestrator/2026-12-05-keywords-round2/z5b-0-trace.log` (report has excerpt).
- Compiler/lint-forced extras: split trace system into `trace_attempt.rs`/`trace_resolve.rs` + mod wiring (LELECORE001); updated `rules_plugin` system-count tests for +2 trace systems per `resolved_by` event.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` (1658 passed, 24 skipped).

## Z5b-1 (2026-12-06)

- Agreed with the user: one zone-change event `PutIntoZone` with CR phrases as definitions; `would(DEF)` only; `NewObjectIn`/`MoveAnnouncer` are later steps; entering stays `EnterTheBattlefield` until Z6 (recorded in `ENTER`'s `# Notes`); this step keeps HEAD's events (no fold) and moves no layers.
- `refactor(rule-engine): settle event pipelines in one 117.5 loop` (Z5b-1, red-first): added `SettleEvents` + `EventsAnnounced` with a per-event counter in `SettleCounting`; moved event pipelines and the three detectors into one chained `SettlePipeline`; `r117_5` settles at entry and after each SBA check; `Update StateBased` settles before `r603_3b`/`r603_3`/`r603_3d` so 603.3b/603.3d still see the triggers. Extended `spore_crawler_draws_a_card_when_it_dies` with a `did_rows::<LeaveTheBattlefield>` assert: red at HEAD (leave detected next frame), green with the loop. Kept the pre-SBA LastKnown snapshot and added a fill-only settle snapshot: moving the snapshot wholly into settle broke `last_known_counters_are_from_before_state_based_actions` (704.3/603.10a), and removing it from settle broke persist. Full report: `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-1.md`.
- Compiler/lint-forced extras: `rules/__basic__/constants.rs` + `mod.rs` (LELE019: `MAX_SETTLE_PASSES` cannot live in crate root), `rules/__bevy_systems__/{count_announced_events,settle_events}.rs`, `zones/__bevy_systems__/snapshot_last_known_in_settle_events.rs`, `mtds/rules_plugin/settle_pipeline.rs`, and the atomic-delegate/module/build wiring for `RulesPlugin::settle_pipeline`. No `lele.toml`, `clippy.toml`, justfile or hook change; no `#[allow]`.
- Touched outside the home area: `crates/vocabulary/src/definitions/enter.rs` gained a `# Notes` CR-difference paragraph (user-instructed); `crates/rule-engine/` rule systems and plugin wiring are outside `verdigris-datalog`'s home area per `docs/WORKFLOW.md`.
- Heads-up for other branches: `RuleSet` gained `SettlePipeline`/`SettleCounting`, `lib.rs` exports `SettleEvents`/`EventsAnnounced`, and `RuleSet::StateBased` now starts with the exclusive `settle_events` system; `StateBasedActions` and `Update` system counts changed (19/11). Plugin system-count tests were updated. Full suite green (1659 passed); not pushed.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` all PASS.

## Z5b-2 (2026-12-06)

- Agreed with the user: one zone-change event `PutIntoZone` with CR phrases as definitions; `would(DEF)` only; `NewObjectIn`/`MoveAnnouncer` are later steps; entering stays `EnterTheBattlefield` until Z6 (already recorded in `ENTER`'s `# Notes`, not touched here).
- `refactor(rule-engine): current characteristics in the settle pass` (Z5b-2): moved the layer/static-effect pair and its `ApplyDeferred` from `StateBasedActions` into the chained `SettleEvents` pass between the event pipelines and the detectors, and added a second `ApplyDeferred` after layers so newcomer markers are visible in the same pass (613.5/603.6a). Removed the redundant head `settle_events` in `Update StateBased` (117.5/704.3); `r117_5` still settles at loop entry and after each SBA check. `add_layers_systems` unchanged (16 `Update` registrations). Extended the existing `creature_that_dies_on_entering_still_triggers_soul_warden` with a stack-count assert (green on Z5b-1; kept as a regression guard, no new test). Full report: `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-2.md`.
- Compiler/CR-forced extra: `add_last_known_systems.rs` re-pointed the LKI snapshot's `.before(r611_3a_static_effects)` to `.before(r704_5f_zero_toughness)`; moving `r611_3a` out of `StateBasedActions` left a dangling ordering edge that would break 704.3/603.10a LKI timing. No `lele.toml`, `clippy.toml`, justfile, hook or `#[allow]` change.
- Touched outside the home area: `crates/rule-engine/` plugin wiring and `__rules__/` are outside `verdigris-datalog`'s home area per `docs/WORKFLOW.md`; no vocabulary changes this step.
- Heads-up for other branches: `StateBasedActions` now holds only the 704.5 checks (16 systems) and `Update StateBased` no longer starts with `settle_events` (10 systems); all current characteristics are computed in `SettleEvents` as well as the 8 unchanged `Update` layer gaps. System-count tests updated. Suite time before/after removing the head settle: 33.764 s → 33.694 s nextest (57.27 s → 54.65 s wall). 1659 passed, 24 skipped; not pushed.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` all PASS.

## Z5b-3 (2026-12-06)

### Agreed with the user

- One zone-change event `PutIntoZone` with CR phrases as definitions; `would(DEF)` only;
  `NewObjectIn`/`MoveAnnouncer` are later steps; entering stays `EnterTheBattlefield` until Z6
  (already recorded in `ENTER`'s `# Notes`, not touched here).
- Orchestrator decisions: target choices happen as a trigger goes on the stack (603.3d/115.1d), so
  `r603_3d` runs inside `r117_5` before priority; the dual `LastKnown` snapshot is documented as the
  final shape in `r603_6c`'s `# Notes` (704.3/603.10a).

### Changed

- `fix(rule-engine): look back with LastKnown for left objects` (Z5b-3, red-first): `eval_has` reads
  `LastKnown` for `Creature`/`OnBattlefield`, but only via `Rules::eval_for_trigger` (used by
  `push_provided`); plain `eval` keeps resolution legality live (608.2b). Extended two existing
  `r603_6c` tests (`last_known_counters_are_from_before_state_based_actions`,
  `perilous_myr_deals_damage_to_the_chosen_target`), both red before the fix. `r603_3d` is registered
  once in a new `TriggerStack` schedule and run by `r117_5` after `r603_3`, before priority; the
  one-frame targeting delay is gone. Full report:
  `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-3.md`.
- Lint/CR-forced: VRDG004 rejects calling a rule system directly from `__rules__`, so `r603_3d` is
  plugin-registered in `TriggerStack` rather than called as an exclusive system; `LELE027` placed
  `eval_for_trigger` after the public fns; `clippy::doc_markdown` required backticks in the new
  `# Notes`. No `lele.toml`, `clippy.toml`, justfile, hook or `#[allow]` change.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` all PASS (1659 passed, 24 skipped;
  slowest 11.351 s).

### Touched outside the home area

- `crates/rule-engine/` rule systems, plugin wiring and `Rules` evaluator are outside
  `verdigris-datalog`'s home area per `docs/WORKFLOW.md`; no vocabulary files changed this step.

### Heads-up for other branches

- `Rules::eval_with_proposal` and its `pub(crate)` delegate `eval_has` now take a trailing
  `look_back: bool`; callers that want the old behaviour pass `false`. Branch-local
  `Rules::eval_for_trigger` is the only look-back entry point (used by `push_provided`).
- New public `TriggerStack` schedule label exported from `crates/rule-engine/src/lib.rs`;
  `r603_3d`'s two systems are registered there, not in `Update StateBased` (Update systems 10→8,
  `TriggerStack` 2). `r117_5` runs `TriggerStack` once per priority moment.
- Not pushed (orchestrator pushes at milestones).

- `fix(rule-engine): intervening if on look-back triggers reads last known information` (Z5b-3b):
  trigger-time intervening-if checks in `TriggerQueue` (`push_checked_with_controller` /
  `push_checked_with_event`) now use `Rules::eval_for_trigger` (look-back=true) instead of plain
  `eval`, so 603.4/603.10a look-back triggers (persist 702.79a, undying 702.93a) read last-known
  state at trigger time. Extended existing `r603_6c` persist/undying second-death case with explicit
  "no trigger queued" assertions (not red before fix: `eval_player_value` already preferred
  `LastKnown` counters). Report:
  `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-3b.md`.

### Touched outside the home area (Z5b-3b)

- `crates/rule-engine/src/stack/trigger_queue.rs` and
  `crates/rule-engine/__rules__/r603_6c_r700_4_leaves_the_battlefield.rs` (rule-engine, outside
  verdigris-datalog home area per `docs/WORKFLOW.md`).

## Z5b-3c (2026-12-06)

### Agreed with the user

- Map Magic as faithfully as possible: look-back is one mode used only for the 603.10a zone-change
  triggers, at both the trigger check and the 603.4 resolution recheck. No user decision needed.
- The resolving ability knows it is a look-back trigger from a `looks_back` mark stamped when the
  trigger enters `TriggerQueue` (from the trigger event, not from the intervening-if condition's
  shape), carried on `PendingTrigger` to `AbilityOnStack`.

### Changed

- `fix(rule-engine): look back only for look-back triggers, at trigger and at resolution` (Z5b-3c,
  red-first): `eval_player_value` takes the same `look_back` flag as `eval_has` and reads `LastKnown`
  counters only in look-back mode; `r608_2a_intervening_if` rechecks look-back triggers with
  `eval_for_trigger` and every other trigger with live `eval`. Extended existing
  `last_known_counters_are_from_before_state_based_actions` (RED line: "603.10: live evaluation must
  not read last-known counters; 704.5q removed one +1/+1 counter after the snapshot") and added a
  live-permanent assert in `spore_crawler_draws_a_card_when_it_dies`; moved the last-known asserts to
  `eval_for_trigger`. Report:
  `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-3c.md`.
- Lint-forced: `LELECORE009` moved the enlarged `push_checked_with_event` body to
  `mtds/trigger_queue/push_checked_with_event.rs` behind an atomic shell; `just sync-methods`
  regenerated `mtds/trigger_queue/mod.rs`. No `lele.toml`, `clippy.toml`, justfile, hook or
  `#[allow]` change.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` PASS (1660 passed, 24 skipped).

### Touched outside the home area

- `crates/rule-engine/` (`__rules__/`, `mtds/rules/`, `mtds/trigger_queue/`, `src/stack/`,
  `src/rules/`, `mtds/targeting/`) is outside `verdigris-datalog`'s home area per `docs/WORKFLOW.md`;
  no vocabulary files changed.

### Heads-up for other branches

- `Rules::eval_player_value` now takes a trailing `look_back: bool`; callers that want live values
  pass `false`, look-back callers use `Rules::eval_for_trigger`.
- `stack::PendingTrigger` and `stack::AbilityOnStack` gain a `looks_back: bool` field; every
  constructor must set it (leave-trigger constructors copy `trigger.looks_back`, others use
  `false`). New delegate `mtds/trigger_queue/push_checked_with_event.rs` is registered via
  `just sync-methods`.
- Not pushed (orchestrator pushes at milestones).

## Z5b-3d (2026-12-06)

### Agreed with the user

- Map Magic as faithfully as possible: 603.10 / 603.10a make look-back the exception. Every
  evaluator now reads `LastKnown` only when the one `look_back` flag is true; live questions use
  current state (613.1). 608.2h / 113.7a keep LKI for a resolving effect whose source left.
- No new user decision: LKI-by-design callers keep their behaviour by passing `true` explicitly.

### Changed

- `fix(rule-engine): every evaluator looks back only in look-back mode` (Z5b-3d, red-first):
  `eval_characteristic`, `eval_color`, `eval_has_keyword` and `remaining_toughness` take the
  `look_back` flag threaded through `eval_with_proposal`; the shared `characteristics` reader takes
  the same flag. RED on existing `hateflayer_ability_does_nothing_when_its_target_dies_in_response`
  (dead Sphinx with last-known flying answered from the snapshot in live mode), green after the
  fix. Scavenge/Hateflayer last-known tests stay green. Report:
  `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-3d.md`.
- LKI-by-design readers kept: `characteristic_amount`, `mods`, `push_provided`, `record_did` and
  Datalog `entity_facts` pass `true`; the three snapshot systems pass `false` so they capture live
  state. `r120_3e` now asks its deathtouch question about the damage source in look-back mode
  (608.2h / 113.7a), with the CR quoted in that rule file's `# See also`.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` PASS (1660 passed, 24 skipped).

### Touched outside the home area

- All edits are under `crates/rule-engine/` (outside `verdigris-datalog`'s home area per
  `docs/WORKFLOW.md`): `mtds/rules/**`, `mtds/trigger_queue/`, `mtds/datalog_legality/`,
  `src/rules/`, `src/zones/`, `src/history/`, and the five `__rules__` files holding the extended
  tests or the LKI call sites. No vocabulary files changed; no `lele.toml`, `clippy.toml`, justfile,
  hook or `#[allow]` change.

### Heads-up for other branches

- API change: `Rules::characteristics` gains a trailing `look_back: bool`; so do
  `Rules::eval_characteristic`, `eval_color`, `eval_has_keyword` and `remaining_toughness`. Pass
  `false` for live questions, `true` for LKI of a source that left its zone (`eval_for_trigger`
  already passes `true` through the condition evaluator).
- Snapshot systems must keep calling `characteristics(.., false)`: taking a snapshot through
  `LastKnown` would copy stale data.
- Not pushed (orchestrator pushes at milestones).

## Z5b-4a (2026-12-06)

### Agreed with the user

- 400.7e / 603.6c decide the new-object reference: the new object is read from `LeftZone(old)` and
  accepted only in the destination zone the event names (the first zone it went to). Name
  `ArgRef::NewObjectIn` is the approved one from plan-Z-zone-change.md D8.
- No card or event is wired to the new reference yet; the proof is a unit `test_usage`.

### Changed

- `feat(vocabulary): NewObjectIn, the object an event's object became` (Z5b-4a): adds the
  `terms::ArgRef::NewObjectIn { object, zone }` variant, `Rules::resolve_new_object_in` +
  `mtds/rules/resolve_new_object_in.rs` (with a `test_usage` that moves a card and asserts both the
  resolved new object and `None` for the wrong destination zone), and the dispatch / exhaustive
  arms in `mtds/rules/resolve.rs` and `mtds/rules/affected_player.rs`.
- Clippy-forced boxing of `Ability::Spell` / `Ability::Triggered` (patch 2426-2653): clean on HEAD
  alone, but adding the two-`ArgId` variant grew `ArgRef` → `TriggeredAbility` and tripped
  `large_enum_variant` (864 vs 1104 bytes). No `#[allow]` was added.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` PASS (1661 passed, 24 skipped).

### Touched outside the home area

- `crates/vocabulary/` is shared: one additive `ArgRef` variant plus the `Ability` boxing and the
  four `mtds/card_definition` call sites that adapt to it. `crates/rule-engine/` is outside this
  branch's home area per `docs/WORKFLOW.md`: `src/rules/rules.rs`, `mtds/rules/{mod,resolve,
  affected_player,resolve_new_object_in}.rs`. No `lele.toml`, `clippy.toml`, justfile, hook or
  `#[allow]` change.

### Heads-up for other branches

- Public API additions: `terms::ArgRef::NewObjectIn` and `Rules::resolve_new_object_in`. Any
  exhaustive `match` over `ArgRef` must handle the new variant (the two in `mtds/rules/` are done;
  `resolve_effect_inputs.rs` has a catch-all).
- `logic::Ability::Spell` and `Triggered` now hold `Box<..>`; construct through `From` or box
  explicitly, and use `.as_ref()` when reading. `derive_more::From` still supplies
  `From<Box<Effect>>` / `From<Box<TriggeredAbility>>`; manual `From` impls cover the unboxed types.
- Not pushed (orchestrator pushes at milestones).

## Z5b-4b (2026-12-06)

### Agreed with the user

- One `PutIntoZone { object, from, to, cause, counters, then }` is the 400.6 move event;
  `PutIntoGraveyard` and `LeaveTheBattlefield` are removed, and 400.3 is applied at announcement,
  so the event carries no `zone` field. `r400_3` is the only mover.
- Look-back is decided by the trigger's definition (`DIE` / `LEAVE_THE_BATTLEFIELD`), never by an
  `EventId`; `NewObjectIn` enforces 400.7e's public-zone clause.
- 608.2c settles after each instruction; unearth is one `LEAVE_THE_BATTLEFIELD` replacement.
  `test_never_buried` keeps the raw replacement form because `if_(THIS)` cannot reach a library card.
- r122_6a stays a post-entry `PutCounters` with its 122.6/614.1c note until Z6; exile zones stay
  per-owner (400.1 difference, X1).

### Changed

- `refactor(rule-engine): one move event (PutIntoZone)` (this commit): folds every burial into
  `PutIntoZone` via `zones::MoveAnnouncer`, deletes `r404_1_put_into_graveyard.rs` and the two old
  events, re-points `DIE` / `PUT_INTO_GRAVEYARD`, makes `r603_6c` read `Did<PutIntoZone>`, stamps
  look-back from definitions, checks 400.7e publicness, and settles between 608.2c instructions.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` PASS (1661 passed, 24 skipped, 33.431 s).
- Report and trace logs: `.local-run/orchestrator/2026-12-05-keywords-round2/report-Z5b-4b.md`.

### Touched outside the home area

- `crates/vocabulary/` (shared): removed two event files, re-pointed `die.rs` and
  `put_into_graveyard.rs`, dropped the `zone` field from `put_into_zone.rs`, added
  `PutIntoZoneRoles::new_object()`, simplified `r702_84a_unearth.rs`, updated `events/mod.rs`,
  `testing/cards/leyline_of_the_void.rs` and the rule-engine prelude.
- `crates/rule-engine/mtds/datalog_legality/`, `__legality_rules__/` and `src/legality/` (this
  branch's areas) follow the old events to `PutIntoZone`; `lele-lint --sync-methods` regenerated the
  `mtds` index for the new `move_announcer` delegate.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no `#[allow]` added.

### Heads-up for other branches

- Public API changes: `vocabulary::events::PutIntoGraveyard` and `LeaveTheBattlefield` are gone;
  `PutIntoZone` has no `zone` field, and `PutIntoZoneRoles::new_object()` exposes `NewObjectIn`.
  Any exhaustive event match must use `PutIntoZone`.
- `zones::MoveAnnouncer::to_graveyard` is the shared way to announce a burial; a direct
  `zones::move_object` call outside `r400_3` becomes a second mover (CR 400.6 difference).
- `stack::ResolutionMayState` has a new `resolutions_read` cursor; constructed literals must include
  it. `Resolution` systems that create their own reader must keep the cursor across runs.
- Not pushed (orchestrator pushes at milestones).
## R2 PutIntoZone → MoveToZone (2026-12-06)

### Agreed with the user

- CR 400.6/400.7 name the concept **move**; "put" is only the card-text word. Rename the event
  `PutIntoZone` → `MoveToZone` (EventId `400.6/move-to-zone`), the definition `PUT_INTO_ZONE` →
  `MOVE_TO_ZONE` (DefinitionId `400.6/move-to-zone`) and the rule file
  `r400_3_put_into_zone.rs` → `r400_6_move_to_zone.rs`.
- Unchanged on purpose: the Oracle-text builder `put(..).from(..).into(..)`, `PUT_INTO_GRAVEYARD`,
  `DIE`, `LEAVE_THE_BATTLEFIELD`, and `terms::EffectKind::PutIntoZone` (the builder's effect kind).

### Changed

- `refactor(vocabulary): PutIntoZone is MoveToZone (400.6)` (this commit): renames the event, its
  generated `MoveToZoneRoles`, the definition, `AnyEvent::MoveToZone`, the prelude export and the
  `__rules__/r400_6_move_to_zone.rs` system; the rule doc now quotes 400.6 as the owning rule with
  400.3 under `# See also`; log target `verdigris::400.6`.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` PASS (1661 passed, 24 skipped, 33.590 s).

### Touched outside the home area

- `crates/vocabulary/` (shared): event and definition files renamed, `mod.rs` exports, `lib.rs`,
  `constants.rs`, `arg_ref.rs`, `die.rs`, `put_into_graveyard.rs`, `leave_the_battlefield.rs`,
  `testing/cards/leyline_of_the_void.rs`.
- `crates/rule-engine/__rules__/r400_6_move_to_zone.rs` (owned by `verdigris-rule-engine`) and the
  rule-engine prelude/wiring that names it (`settle_pipeline`, `resolution_actions_pipeline`,
  `__rules__/mod.rs`, `register_messages_and_resources`).
- No `lele.toml`, `clippy.toml`, justfile or hook change; no `#[allow]` added.

### Heads-up for other branches

- Public API: `vocabulary::events::MoveToZone` (was `PutIntoZone`), `vocabulary::MOVE_TO_ZONE` (was
  `PUT_INTO_ZONE`), EventId/DefinitionId `400.6/move-to-zone`, rule module
  `comprehensive_rules::r400_6_move_to_zone`. `AnyEvent::PutIntoZone` is now `AnyEvent::MoveToZone`.
- `terms::EffectKind::PutIntoZone` did NOT change: it is the effect of the Oracle "put" builder.
- Not pushed (orchestrator pushes at milestones).

## Z6-0 only a graveyard move is a burial (2026-12-06)

### Agreed with the user

- Z6-0 of `plan-Z6.md`: 700.4 "dies" is "put into a graveyard from the battlefield"; a move TO the
  battlefield (a persist/undying return) is not a burial. Z6-0 is the legality fix only; the
  `EnterTheBattlefield` → `MoveToZone` fold stays in Z6-2.

### Changed

- `fix(legality): only a graveyard move is a burial` (this commit):
  - `mtds/datalog_legality/burial_facts.rs`: `DID_PUT_INTO_GRAVEYARD` and `CARD_TYPE` are emitted
    only for a `MoveToZone` occurrence whose `to` is a graveyard zone (the relation moved here from
    `history_facts`); the burial's `cause` comes from the same occurrence.
  - `mtds/datalog_legality/history_facts.rs`: the generic view table no longer maps `MoveToZone` to
    `DID_PUT_INTO_GRAVEYARD`.
  - `src/history/__bevy_systems__/record_did.rs`: for `MoveToZone`, the object's WAS `Zone` is the
    event's `from` zone (400.6), not the zone it is in after the move; the
    `RemovedComponents<OnBattlefield>` special case is gone.
- Red first: new test `a_persist_return_is_not_a_second_burial` (Safehold Elite dies, persist
  returns it) failed at HEAD with one `did_put_into_graveyard` row for the return and WAS
  `Zone = Battlefield`; `burial_facts::test_usage` gained an Unsummon case that failed at HEAD with
  a false `CARD_TYPE`. Checked `spore_crawler_draws_a_card_when_it_dies` first: it reaches the same
  situation but is exactly at clippy's 100-line limit, so extending it needs an `#[allow]`; the new
  test in the same file covers the same return instead.
- Gate: `just fmt`, `just clippy`, `just lint`, `just test` PASS (1662 passed, 24 skipped, 42.741 s).

### Touched outside the home area

- `crates/rule-engine/src/history/__bevy_systems__/record_did.rs` (history, outside
  `mtds/datalog_legality/`): WAS `Zone` for a move.
- `crates/rule-engine/__rules__/r603_6c_r700_4_leaves_the_battlefield.rs` (owned by
  `verdigris-rule-engine`): one new MockGame test; the file's rule doc is unchanged.
- No `lele.toml`, `clippy.toml`, justfile or hook change; no `#[allow]` added.

### Heads-up for other branches

- `record_did` no longer takes `RemovedComponents<OnBattlefield>`.
- WAS `Zone` rows for a `MoveToZone` now record the FROM zone: a reanimation's row is `Graveyard`
  (or `Stack` for a resolving spell), never `Battlefield`. Any "died" join reads this row.
- `DID_PUT_INTO_GRAVEYARD` / `CARD_TYPE` are now emitted by `burial_facts` (called by
  `history_facts`), only for graveyard destinations.
- Not pushed (orchestrator pushes at milestones).
