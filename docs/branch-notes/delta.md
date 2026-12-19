# delta

## 2026-12-18

### Agreed with the user
- Delta + Pi stress test (K1-K3): one Delta child per keyword, Pi workers on muse-ember; K3 shuffle = full seeded shuffle (GameRng, 701.24); spectacle/surge use the existing yes/no MAY pick, `Action::Cast` unchanged; encore uses a generic `EffectKind::ApplyModification`; transmute and spectacle each got one bounded trace job.

### Changed
- this commit (feat(vocabulary): twelve keywords from the K1-K3 Delta run): embalm, eternalize, encore; escape, jump-start, retrace, spectacle, surge; typecycling, seeded shuffle, transmute, transfigure; cost-part choice moved from 601.2c to 601.2e + 601.2h; CR doc quotes made verbatim; ad-hoc debug probes stripped.

### Touched outside the home area
- verdigris-datalog area (`mtds/solver/`, `src/rule_interpreters/datalog/`): `registry_rules.rs` + new `compile_base_restrictions.rs`, `holds_ceiling.rs` (holds_N index collision between base restrictions and waiver holds); `pick_candidates.rs` (Search branch), `pick_candidate_facts.rs` (search source facts), `build_pick_program.rs`, `candidate_for.rs` (ApplyModification arm, arms merged), `datalog/solver.rs` (delegate shells), `datalog/__basic__/type_aliases.rs` (`CompiledRestrictions`), `datalog/__traits__/datalog_event.rs` (ApplyModification).
- Shared choice code: `mtds/choice/first_queued.rs` keeps a unanimous pick source when grouping min-0 picks.
- Types other crates read: `terms::AlternativeCost` (no longer `Copy`; `{mana, parts, condition, from}`), new `terms::CastCostPart`, `SelfCost::Sacrifice`, `EffectKind::ApplyModification`, `events::ApplyModification`, `stack::UnpaidCastCostParts`, `CastingStage::AwaitingCostChoice` / `AwaitingAlternativeCostChoice`.

### Heads-up for other branches
- Follow-ups agreed: explicit additional/alternative cost field on `Action::Cast` (touches UI); shared target helpers into an mtds/ module (VRDG002 stays); revert-check of the unproven solver hunks; escape 601.2g mana-ability gap (high priority).
- verdigris-datalog: the solver hunks above were written by keyword workers; the holds_N fix and the Search-pick additions were not re-proved by a failing test (see the orchestrator's summary). Please review.
- verdigris-ui: conditional alternative costs show as a generic "choose 1 (may)" (`crates/ui/mtds/board_view/choice_label.rs:18`); a label naming spectacle/surge is proposed.
- Everyone: system-count asserts in `rules_plugin` (now 43 priority-action systems, 89 resolution) change with every new rule system.

## 2026-12-18 (escape 601.2g)

### Agreed with the user
- Fix escape's 601.2g gap with one Delta child + one Pi worker (muse-ember); red first by extending the existing Ox of Agonas escape test with a Mountain mana-ability step.

### Changed
- this commit (fix(rule-engine): pay the whole total cost after a 601.2g mana ability): 601.2g no longer pays the mana alone; it and 601.2h both pay through one `stack::CostPayment::pay_total_cost` (mana, then an ability's self cost or a spell's chosen cast-cost parts, then `Did<Activate>`). Escape's chosen cards are now exiled when the mana comes from tapping a land during the cast; the same holds for an activated ability's self cost. The "Known difference" note in `r601_2h_pay.rs` is gone.

### Touched outside the home area
- None. New type `stack::CostPayment` (SystemParam, rule-engine only).

### Heads-up for other branches
- Follow-up: MockGame setup that puts 2+ cards in a graveyard raises a 404.3 graveyard-order prompt on the first tick (the Ox test answers it with `arrange_graveyard`); 404.3 is about "an effect or rule" putting cards there, so setup should not ask.

## 2026-12-18 (storm / gravestorm / demonstrate)

### Agreed with the user
- Supervisor decision for the copy-spell engine: a real new stack object cloning the spell and its choices, with its own casting stage for "you may choose new targets"; copies are not cast (707.10).

### Changed
- this commit (feat: copy-a-spell engine + storm, gravestorm, demonstrate): new `events::CopySpell` performed by `r707_10_copy_spell` (spawns `stack::SpellCopy` stack objects with `CastingStage::AwaitingNewTargets`; new-target decision is a MAY pick then an exactly-1 target pick, 707.10c); storm counts casts before the spell this turn from history, gravestorm counts battlefield→graveyard moves this turn (both counted in `perform_special_effects` at resolution, 608.2h); demonstrate = `YOU.may(copy & copy-for-chosen-opponent)` with the opponent pick in r707_10. Test cards: Empty the Warrens (storm), Ominous Harvest (gravestorm), Replication Technique (demonstrate), Goblin Token. Four MockGame tests in `r707_10_copy_spell.rs` (written RED first).

### Touched outside the home area
- Shared rules: `r601_2i_cast_triggers` (a spell on the stack is a source for its own cast triggers; `SpellCopy` filtered out of `Did<Cast>`), `r601_2c_targets` (copy new-target answers are not casting), `r608_2n_graveyard` (a resolving copy ceases to exist, 707.10a).
- Shared types other crates/readers see: `terms::EffectKind::CopySpell` + `SpellCopyCount`/`SpellCopyPlayer`, `events::CopySpell`/`OpponentCopyRequest`, `stack::SpellCopy`, `CastingStage::AwaitingNewTargets`, `AnyEvent::CopySpell`/`OpponentCopyRequest`.
- `copied_definition`: a copy-token effect whose source is the resolving spell copies its battlefield target instead (Replication Technique); no chosen-target `ArgRef` exists yet.

### Heads-up for other branches
- System counts in `rules_plugin` tests change (new r707_10 systems).
- Deviations recorded in `r707_10_copy_spell.rs` `# Notes`: copying abilities and permanent-spell copies becoming tokens (707.10f) not done; a countered copy goes to a graveyard instead of ceasing (707.10a); only the single stored chosen target is copied (modes/X/costs are not stored on spells anywhere yet).

## 2026-12-18 (living metal / awaken)

### Agreed with the user
- Living metal (702.161a) and awaken (702.113a/b) as one job, built on a reusable layer-4 type-changing block; Optimus Prime fixture is its back face only, since every living-metal card is a transform back and convert is not in the engine yet.

### Changed
- feat: living metal, awaken, and layer-correct type/P-T effects (no commit hash recorded here): `Layered::BecomeTypes` (613.1d, with named `BecomeTypesRetention::RetainAll`/`ReplaceCreatureSubtypes` for 205.1b) and `Layered::SetPowerToughness` (613.4b), builders `All::becomes_types`/`All::set_power_toughness`/`Target::apply`; `Layered::layer()` ranks (layer, sublayer) with one stable sort by `(layer(), timestamp)` inside `with_effects`, so 7b sets apply before 7c modifies whatever their timestamps (613.4b/613.4c). Living metal is a source-filtered static gated on controller-is-active-player, gaining artifact creature in addition to its other types with printed P/T while a creature.
- Awaken: alternative cost from hand plus a spell ability gated per instruction on `was_awakened()` (counters, then becomes a 0/0 Elemental creature with haste, still a land); its land target is `Target::only_if(was_awakened())` (702.113b, 601.2c), answered generally by `Rules::target_required`/`requirement_holds` reading settled paid-cost overrides, wired at the cast-target sites (r601_2c, r601_2e, free casts) and the r608_2b fizzle guard. Test cards: Coastal Discovery, Optimus Prime Autobot Leader (back face), Dryad Arbor (new `DRYAD` subtype in `CREATURE_TYPES`).

### Touched outside the home area
- Shared engine/vocabulary types other crates read: `terms::Layered` gains `BecomeTypes`/`SetPowerToughness`, new `terms::BecomeTypesRetention`; `logic::Target` gains `when: Option<Condition>` + `only_if`; new `stack::Paid`/`PaidAlternative`/`PaidAdditional` in rule-engine; `EffectivePT` gated on Creature (208.3).
- Shared paths: `with_layered`/`with_effects`/`write_markers`, r601_2c/r601_2e/r608_2b targets, free-cast path, both card registries and `keyword_samples`.

### Heads-up for other branches
- Gaps recorded in `# Notes`: card-type filters (`creature()`) still read the printed type line, so a layer-4 change does not change what they match (613.1d) — an awakened land/living-metal Vehicle does not match `creature()` until `eval_card_type`/solver `CARD_TYPE` facts land; at characteristics level a non-creature Vehicle still reports printed P/T (208.3, only the `EffectivePT` marker is gated); Dryad Arbor's green is not modelled (no land-colour builder); trigger-target (r603_3d) and copy new-target (r707_10) paths do not yet honour `Target.when`; Optimus attack ability/convert not modelled.
- Follow-up already proposed: effective card types (plan Step 0) and a `color(..)` builder on `CardDefinition` for land colours.
