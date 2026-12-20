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

## 2026-12-19 (speed: ascend, start your engines!, max speed)

### Agreed with the user
- Ascend (702.131), Start your engines! (702.179) and Max speed (702.178) on player-held state: the game's blessing (`Designations`) and speed (`terms::Speed`) live on the player entity, so any number of players (2+) work. Speed rises through the inherent 702.179d triggered ability (on the stack, once each turn), not an immediate effect.

### Changed
- feat: Ascend, Start your engines! and Max speed (no commit hash recorded here): 702.131a spell ascend in the resolution pipeline after 608.2b (a spell with all targets illegal is already buried and grants nothing), 702.131b permanent ascend in the settle chain before the designation performer, 702.131c the city's blessing as a designation; 704.5z sets speed to 1 when a permanent with start your engines! is controlled, 702.179d the inherent once-each-turn trigger on an opponent losing life on your turn (recorded at trigger time), 702.178a max speed granting a keyword while speed is 4. New `events::IncreaseSpeed`, `EffectKind::IncreaseSpeed`, `PlayerQuantity::Speed`. Test cards: Skymarcher Aspirant, Secrets of the Golden City, Burnout Bashtronaut.
- refresh: merged living metal/awaken (702.161/702.113) — registry lists united; no system-count change from that side (it added no rule systems).

### Touched outside the home area
- Shared types other crates read: `players::Speed` (player entity), `controls_a_permanent_with` reading current keywords via `Rules::characteristics`, `BecomeDesignation.permanent` renamed to `.object`, `AnyEvent`/`DatalogEvent`/`candidate_for` arms for `IncreaseSpeed`.
- Shared paths: `resolution_setup_pipeline` (608.2b → settle → 702.131a → settle → resolve), `settle_pipeline` (702.131b + designation performer), `add_state_based_systems` (702.131b out of SBA, 704.5z in).

### Heads-up for other branches
- Gaps recorded in `# Notes`: Expel from Orazca cannot be fixtured ("on top of its owner's library" has no destination position; "target nonland permanent" is rejected) — its fizzle scenario is an ignored test; 702.131a does not check the instant/sorcery type; the 702.179d performer does not cap speed at 4; countering the speed trigger and two opponents losing life at once are uncovered (ignored/no fixture); max-speed activated/triggered forms (702.178b) wait for a card.
- System counts: 19 state-based systems, 107 resolution systems.

## 2026-12-19 (effective card types)

### Agreed with the user
- Card-type (and, for look-back, subtype) filters read an object's current/locally-last-known type: layered value on the battlefield, last known information after it left, printed type line elsewhere (613.1d, 603.10, 608.2h). Supertypes and printed-subtype reads (704.5m/5n, 305.6) stay deferred.

### Changed
- feat: effective card types in `eval_card_type`/`eval_subtype` (threaded `look_back`), solver `CARD_TYPE`/`subtype` facts (`entity_facts` recomputes on-battlefield types, `burial_facts` reads last known types and subtypes for the departed entity), `eval_happened` Died checks via `eval_for_trigger`; r613 `# Notes` now records the deferred supertype/704.5m/704.5n/305.6 sentences instead of the old printed-only gap. Tests: awakened Forest targeted by Giant Growth, Living Metal on/off its controller's turn, Always Watching on an awakened land, dead awakened Elemental in both interpreters (no commit hash recorded here).

### Touched outside the home area
- None beyond the shared eval/facts paths above (`mtds/rules/*`, `mtds/solver/*`, `Rules` shells); no new shared types.

### Heads-up for other branches
- Gaps in r613 `# Notes`: supertypes in 613.1d, 704.5m/704.5n printed-subtype SBA reads and 305.6 printed land types are not modelled (no card reaches them); 608.2b illegal-after-chosen for a type change while a spell is on the stack has no reachable line. The `eval_subtype` LastKnown branch is defensive: marker and last known derive from the same settle, so no test separates them.

## 2026-12-19 (harmonize / mayhem / rebound / warp)

### Agreed with the user
- Four alternative-cost keywords as one job: harmonize (702.180), mayhem (702.187), rebound (702.88) and warp (702.185), each with a keyword file, engine behaviour and real test cards; refresh merged the speed/living-metal/effective-type work, keeping both behaviours in every conflicted file.

### Changed
- feat: harmonize (graveyard waiver and alternative cost with a new `CastCostPart::TapCreature`; taking the tap at 601.2h lowers generic mana by the creature's current power, read from `EffectivePT`; flashback-style exile instead of anywhere else leaving the stack), mayhem (graveyard waiver and cost gated on "this card discarded this turn", with the 400.7 identity bound shared by both interpreters in `RecordedEvent::objects_at_event`), rebound (r608_2n exiles a hand-cast rebound spell instead of the graveyard with a follow-up creating the delayed triggered ability; the new general `CastWithoutPaying` event/effect is performed by r702_88a during resolution), warp (hand alternative cost, delayed exile at the next end step marking the exiled object `WARPED`, recast from exile only after the current turn has ended). Test cards: Channeled Dragonfire, Electro's Bolt, Faithless Salvaging, Bygone Colossus.
- refresh: registry lists united; `r601_2c_targets` keeps both the declined-alternative-cost offer-next/abort logic and `required_target` (a conditional target applies only when its cost was paid, checked by the awaken declined/accepted tests); `BecomeDesignation.object` used in the warp designation code; resolution system count 112 (109 base + 5 rebound `resolved_by` systems − 2 removed by the speed job).

### Touched outside the home area
- Shared types other crates read: `terms::CastCostPart::TapCreature`, `definitions::DISCARD`, `events::CastWithoutPaying` + `EffectKind::CastWithoutPaying`, `CardDefinition::alternative_cast_costs_from` (plural), `zones::MoveAnnouncer::to_exile`.
- Shared paths: solver zone/designation facts and identity translation, history matching, the effect performer (`perform_permanent_effects`, `then` through the Exile arm), `MockGame` exile setup and a `tap` test-player action.

### Heads-up for other branches
- Gaps recorded in `# Notes`: mayhem's no-cost "play from graveyard" (702.187c) is not modelled; warp's "warped this turn" (702.185c) is not tracked and countering the entering trigger prevents the delayed exile (the dash deviation); several alternative costs from one zone are offered sequentially in printed order but no test card has two usable from the same zone at the same time.
- Restored in the refresh: `crates/rule-engine/mtds/recorded_event/` (dropped by Delta after round 5) from the recovered bodies, no redesign.

## 2026-12-19 (convoke + improvise)

### Agreed with the user
- Convoke (702.51, Ledev Guardian) and improvise (702.126, Foundry Assembler) as one job sharing delve's payment-choice queue: coloured picks first, then generic picks in delve/convoke/improvise order, each capped at the generic mana left when asked; permanents are tapped when their pick is answered and untapped if the cast is undone (732.1). The 601.2f-ask vs 601.2g/601.2h order difference is recorded in `r601_2f_total_cost.rs` `# Notes`.

### Changed
- this commit (feat(engine): convoke and improvise through the shared payment-choice queue): keywords `convoke`/`improvise`, test cards Ledev Guardian ({3}{W} convoke) and Foundry Assembler ({5} improvise); `CastingStage::AwaitingDelveChoice` renamed `AwaitingPaymentChoice` with a new `UnpaidPaymentChoices` component (remaining picks + tapped permanents) and `PaymentChoice` enum; `Solver::payment_choice` builds each pick (delve exile, convoke colour/generic taps, improvise artifact taps) at lock-in and after each answer; the 601.2h taker decrements the locked-in total and taps on answer; undone casts untap at 601.2h, 601.2g and the 119.4 pay-life rejection; successful payment removes the component. Delve tests pass unchanged.
- refresh: merged crew, saddle, prowl and freerunning — registry lists united (both card registries and testing exports), `Solver` keeps both `payment_choice` and `tap_others_choice`/`enough_tap_others_candidates` shells, and the 601.2g/601.2h guards keep both stages (`AwaitingPaymentChoice` and `AwaitingTapOthersChoice`); no system-count change (convoke adds no system). Gaps are those already recorded in the convoke `# Notes` above.

### Touched outside the home area
- `mtds/solver/payment_choice.rs` (new) and `src/rule_interpreters/datalog/solver.rs` (delegate shell, `payment_pick`/`untapped` helpers, choice-id consts): the builder is a `Solver` method because a `CostPayment` parameter conflicts with `Answers` in the same system (B0001).
- `r119_4_r119_8_pay_life.rs`: untaps convoke/improvise permanents on its rejection path (trivial third site).

### Heads-up for other branches
- Gaps recorded in `# Notes`: {C} gets no pick (107.4c); hybrid symbols are unrepresentable in a cost; a Phyrexian symbol's life path still reads the printed cost; {X} is never folded into generic mana; "convoked" (702.51c) is not modelled; no `Did<Tap>` is written for convoke/improvise taps (harmonize precedent). Card-type filters read the current type, so an awakened land or animated Vehicle can convoke (tested with an awakened Forest).
- Crew job: stage rename touches the same `r601_2g`/`r601_2h` guards your `AwaitingTapOthersChoice` work adds; keep both untap/reject sites in mind when merging.

## 2026-12-19 (crew)

### Agreed with the user
- Crew (702.122) as a tap-others activation cost: Sky Skiff taps any number of other untapped creatures its controller controls with total power at least 1, and becomes an artifact creature until end of turn. The cost machinery is shared and saddle-neutral (`TotalPower`/`tap_others`), named without "crew".

### Changed
- feat: `terms::TotalPower` and `ActivationCost.tap_others`, the `Cost & TotalPower` builder, and `This::apply`; activation asks the tap-others pick before the ability goes on the stack (`Solver::tap_others_choice`/`enough_tap_others_candidates`, the one power sum shared with legal-action listing, illegal as `TAP_OTHERS_UNPAYABLE`), the pick's total is enforced at submit (`CandidateCheck::TotalPower`), and the chosen creatures are tapped only when the cost is paid at 601.2h after revalidation (`tap_others_still_payable`). The crew keyword (702.122a) is `BecomeTypes` RetainAll until end of turn. Test card: Sky Skiff. Tests cover crew to a 2/3 artifact creature until end of turn, a too-small pick staying open, no legal set, a summoning-sick creature crewing, crewing twice, no self-crew, an animated Vehicle crewing another, Giant Growth on the crewed Vehicle, and one devoured artifact through the Matching devour pick.
- refresh: merged harmonize/mayhem/rebound/warp — registry lists united (vocabulary testing exports, solver modules); priority-action system count 48 (47 merged + `take_the_chosen_tap_others`); harmonize's `CastCostPart::tap_creature` left as its own tap-for-cost path beside the crew one; new min=0 picks from that side are Fixed, so the widened `first_queued` Matching guard does not change them. Quote fixes in `events/activate.rs` and `logic/cost.rs` to the CR's exact words.

### Touched outside the home area
- Shared types other crates read: `terms::TotalPower`, `ActivationCost.tap_others`, `stack::UnpaidCost.tap_others`/`TapOthersChosen`/`CastingStage::AwaitingTapOthersChoice`, `actions::CandidateCheck::TotalPower`/`ChoiceWhy::TotalPowerTooLow`, `events::activate::TAP_OTHERS_UNPAYABLE`, `This::apply`.
- Shared paths: `mtds/choice/first_queued` (every min=0 Matching pick passes through instead of collapsing to `Fixed(empty)`), `mtds/pick_choice/check`, `mtds/cost_payment/pay_total_cost`, r601_2g/r601_2h awaiting guards, both card registries and `keyword_samples`.

### Heads-up for other branches
- Gaps recorded in `# Notes`: 702.122b "crews a Vehicle" is recorded but unread, 702.122c "can't crew Vehicles" is not modelled, and 702.122d becomes-crewed triggers have no trigger word yet; a min=0 Matching pick's candidates preview individually legal even when their set total is short (enforced at submit); whether enough power is available counts only positive powers while the submitted pick is summed as it is — same answer, since leaving a negative-power creature out is always allowed; cost taps insert `Tapped` directly, so "whenever becomes tapped" triggers do not fire (inherited r602 gap).

## 2026-12-19 (saddle)

### Agreed with the user
- Saddle (702.171) reuses crew's tap-others cost unchanged, no second cost built: Alacrian Jaguar ({4}{G} Cat Mount 4/4, vigilance, Saddle 1, verified on Scryfall) taps any number of other untapped creatures its controller controls with total power at least 1 and becomes saddled until end of turn, activate only as a sorcery. The saddled designation ends in its own rule file `r702_171b_saddled` at cleanup (plan correction 6); the attack trigger is `THIS.provided(ATTACK & THIS.is(SADDLED))` (correction 10).

### Changed
- feat: `702.171a` saddle keyword (`Cost & TotalPower`, `THIS.becomes(SADDLED)`, `only_as_a_sorcery`); `SADDLED` designation and `MOUNT` creature subtype constants; `r702_171b_saddled` cleanup system removing `SADDLED` at cleanup step (cleanup system count 5 → 6), leaving-battlefield half via existing `move_object` designation removal; Jaguar test card with `whenever(THIS.provided(ATTACK & THIS.is(SADDLED)), +2/+2 until end of turn)`. Tests: saddled Jaguar attacks for +2/+2 and unsaddled does not trigger (attack-trigger file); saddle refused in DeclareAttackers step and legal in postcombat main, refused with no other creature (listed `TAP_OTHERS_UNPAYABLE`), and the Jaguar cannot pay its own cost; saddled expires at cleanup and is gone on leaving the battlefield; a Jaguar destroyed in response to its saddle ability is not saddled in the graveyard.

- fix (saddle r2): the shared `BecomeDesignation` performer (`r702_112b_becomes_designation`) now skips an object with `zones::LeftZone` — it left the battlefield and is not a permanent, so it gets no designation and no `Did` (702.171b/702.112b/701.37b "only permanents"); players and warped exile cards have no `LeftZone` and are unchanged.

### Touched outside the home area
- Shared types other crates read: `constants::SADDLED`, `constants::MOUNT` (in `CREATURE_TYPES`), `card_text` keyword alias `saddle`, vocabulary/rule-engine lib re-exports of `SADDLED`, both card registries and `keyword_samples`.

### Heads-up for other branches
- Gap recorded in `# Notes`: 702.171c "saddles" is recorded as `TapOthersChosen` but unread (same as crew's 702.122b); no card needs it yet. Cleanup runs one more system.

## 2026-12-19 (caprichrome)

### Agreed with the user
- Replace the invented `TEST_DEVOUR_ARTIFACT` test card with a real card; Caprichrome ({3}{W} Artifact Creature — Goat 2/2, flash, vigilance, devour artifact 1; Scryfall oracle) is the devour-artifact card.

### Changed
- Caprichrome test card in both card registries (`devour_quality(1, artifact())`, CR 702.82c; flash 702.8, vigilance 702.20), `GOAT` creature subtype (205.3m) added to `CREATURE_TYPES`, and the devour replacement-effect test (614.12) keeps every assert — only its name and mana pool follow the new card. No engine change. Refresh: registry lists united with prowl/freerunning/convoke/improvise, and seven non-verbatim CR quotes in `card_text/filters.rs` (609.7a, 109.2, 105.1, 202.2, 115.5, 115.2, 112.1) corrected comments-only.

### Touched outside the home area
- Shared types other crates read: `constants::GOAT` (in `CREATURE_TYPES`), both card registries.

### Heads-up for other branches
- Gaps recorded in the devour keyword `# Notes` (702.82b): the number of creatures devoured is not counted (only `DEVOURED` at-least-one), and multiple devour instances are not distinguished. 609.7a does not list a player as a choosable damage source (cf. 120.7, source is the object that dealt it); the old filters.rs comment claiming one was dropped to our own words.

## 2026-12-19 (prowl / freerunning)

### Agreed with the user
- Prowl (702.76) and freerunning (702.173) as one job, sharing a DealDamage snapshot: record the source's controller, card types, listed subtypes and every-creature-type marker at damage time (was-rows), and answer "at the time it dealt that damage" (608.2i) from those rows, for any player (no opponent restriction) and any number of players.

### Changed
- feat: `prowl`/`freerunning` keywords carrying an alternative cost gated on `happened(DEAL_COMBAT_DAMAGE & recipient().is_a(player())).this_turn()`; `sharing_a_creature_type_with(THIS)` filter and `FAERIE` constant; snapshot rows in `record_did` via `deal_damage_source_rows`; `eval_happened` rewrites subject atoms from the was-rows (expanding `Defines` to the default combat-damage meaning and `CausedBy` from the recorded cause row for DealDamage only); `eval_subtype` printed fallback when no `EffectiveSubtypes` marker exists yet. Test cards: Latchkey Faerie, Brotherhood Ambushers, and the missing basic Island fixture. Tests in `r601_2h_pay.rs`: rogue died, no shared type, noncombat only, last turn, changeling, assassin died, positive steal-then-freerunning (controller at damage time, not owner), and a three-player game; the died-prowl and steal tests also assert both interpreters agree.
- refresh: merged crew/saddle — registry lists united (keywords, both card registries, `keyword_samples`); `#![recursion_limit = "256"]` in rule-engine `lib.rs` because the united 129 keyword samples exceed the default macro recursion limit of 128.

### Touched outside the home area
- Shared types other crates read: `constants::FAERIE` (in `CREATURE_TYPES`), `Filter::sharing_a_creature_type_with`, `history::WasRow` snapshot rows for DealDamage sources, card-text `prowl`/`freerunning` aliases, both card registries and `keyword_samples`.

### Heads-up for other branches
- Gaps recorded in both keyword `# Notes`: the datalog solver answers the source's conditions from current facts, not the snapshot, so a control/type change between damage and cast within the same turn would make solver and engine differ against "at the time it dealt that damage"; the engine reads the default meaning of "combat damage" in history, so a card widening that definition is not seen; the snapshot is taken in Cleanup after state-based actions (a resolving combat-damage trigger changing type/control while the source lives could be misread); freerunning's "or a commander under your control" branch is not covered (no command zone).

## 2026-12-19 (replicate)

### Agreed with the user
- Replicate (702.56) from the approved B1 plan in `2026-12-19-propose-next-keywords/proposal.md`: one new `SpellCopyCount::TimesPaid` variant, and spell copies are still made when the original left the stack (113.7a/608.2h last known information), which also fixes Storm, Gravestorm and Demonstrate. 702.56b (multiple instances paid separately) is the one known gap, recorded in the keyword `# Notes` in squad's wording.

### Changed
- feat: `r702_56a_replicate` keyword — repeatable mana additional cost plus a `when(THIS.provided(CAST).if_(PaidAdditionalCost), copy_spell(TimesPaid))` trigger; `SpellCopyCount::TimesPaid(KeywordId)` read back through `paid_additional_count` at trigger resolution. Test cards Train of Thought and Pyromatics in both registries. Tests in `r707_10_copy_spell.rs`: paid twice draws three, declined draws one with no trigger, a countered Train of Thought still draws one, a countered Pyromatics still deals one, and the existing Storm test now counters Empty the Warrens and still makes four Goblin tokens from the two copies.
- fix (707.10): `perform_copies` no longer requires the original to be in the stack zone (it skips only when an `InZone` is present and is not the stack), and `move_object` keeps `stack::ChosenTarget` on the old entity, so a copy inherits the last known target of a countered original. The new zone entity is spawned fresh without it; every other reader either requires `InZone`/the stack or runs only for a resolving object on the stack.

### Touched outside the home area
- Shared types other crates read: `terms::SpellCopyCount::TimesPaid`, the `replicate` keyword and its `card_text` alias, `keyword_samples`, both card registries (Train of Thought, Pyromatics), and `zones::move_object` keeping `stack::ChosenTarget` on the left-zone entity.

### Heads-up for other branches
- Gap recorded in `# Notes`: multiple replicate instances share the one keyword id, so each trigger reads the total payments (702.56b). Copies made from an original that left the stack now use its definition and chosen target as last known information; readers of `stack::ChosenTarget` are unaffected because the old entity has no `InZone` (see report-replicate.md in the orchestrator folder for the per-reader list).

## 2026-12-19 (phasing: 502.1/702.26 status, events, existence, attachments, untap step)

### Agreed with the user
- Phasing jobs J18.1-J18.4 plus the review fix round (plan-J18, brief-phasing-r3), kept as one
  entry on the orchestrator's instruction when this copy was refreshed: the 110.5 `PhasedOut`
  status and 702.26a `phasing()` keyword, the `PhaseOut`/`PhaseIn` events (702.26b/c),
  existence gating (702.26b), attachments (702.26g-j), and the 502.1 untap-step action.

### Changed
- feat: `terms::PhasedOut`, `keywords::phasing()` + sample, `events::PhaseOut`/`PhaseIn`,
  `EffectKind` phase variants and card-text builders, performed by a new
  `perform_phasing_effects` delegate; `r702_26b_phase_out`/`r702_26c_phase_in` write `Did`
  only on an actual change, with no zone/control change. Fixtures: Reality Ripple, Time and
  Tide, Breezekeeper (702.26 full text), Teferi's Protection (phase-out sentence only).
- feat (existence): `write_markers`/`write_triggered_markers` write no markers while phased
  out (702.26b), the layer pass and `r611_3a` generate nothing from a phased-out source,
  `Rules::static_sources` excludes `PhasedOut` (so `static_changes` and `replacements` share
  one gate), `r506_4` ordered before r510, and the 702.26b resolver clears combat markers
  immediately (506.4). Colours/subtypes and solver facts are gated; a `phased_out()` filter
  still finds phased-out permanents for effects that mention them (702.26b exception).
- feat (attachments, 702.26g-j): `PhasedOutIndirectly` cascade in 702.26b (simultaneous
  direct+indirect only, per 702.26h as corrected in the untap-step job), phase-in with host
  and drop of `Enchanting` for a directly phased-out attachment whose host is gone in
  702.26c, 704.5m/704.5n guards; no attach event (702.26j).
- feat (502.1): `r502_1_phasing` runs before 502.3 in the chained StepStarted group —
  phasing-out and phasing-in are simultaneous turn-based actions; `r502_3` excludes
  `PhasedOut`, so a permanent phasing out stays tapped and one phasing in untaps that step.

- fix (phasing 6): `PhasedOut` now records the controller at the moment of phasing out
  (`terms::PhasedOut(PlayerId)`, written by the 702.26b resolver for direct and indirect
  phase-outs), and 502.1 phases a permanent in at that recorded player's untap step — a
  creature stolen with Act of Treason and phased out under the thief phases in at the thief's
  next untap step, by then controlled by its owner again, with no change-of-control announced
  because of phasing (702.26d). The false "controller cannot have changed" note in r502_1 and
  the revert note in r613 are corrected: the layer pass still transiently reverts the
  `Controller` component while phased out, silently, and 502.1 no longer reads it. Review
  findings 2 (702.26h "batch" = one 702.26b drain), 3 (payment-time rechecks ignoring
  `PhasedOut`, unreachable today) and 4 (attachment frozen when its host's owner leaves,
  702.26k/n) are recorded in the r702_26b `# Notes` as J18.6 gaps.

- refresh (onto Dredge/Conspire): the parent merge conflicted only in the card registries
  (`testing/mod.rs`, `testing/__fixtures__/mod.rs`, `keyword_samples.rs`), resolved as unions
  (Dredge/Conspire cards and samples alongside the phasing fixtures and sample); no logic
  conflicts. Cross-check added: a phased-out creature cannot be picked for Conspire's tap cost
  (702.26b; `r601_2h_pay` test), since the picker sees no markers for it.

### Touched outside the home area
- Shared types other crates read: `terms::PhasedOut`/`PhasedOutIndirectly`, `events::PhaseOut`/
  `PhaseIn`, `EffectKind` phase variants, `card_text` phase builders and `phased_out()` filter,
  `datalog::constants::PHASED_OUT` and its component symbol, `CurrentMarkers::phased_out`,
  `keywords::phasing` + `keyword_samples`, `Rules::static_sources`, solver fact producers,
  `all_cards.rs`/registries (Reality Ripple, Time and Tide, Breezekeeper, Teferi's Protection),
  and the StepStarted system count/order in `add_step_started_systems`.

### Heads-up for other branches
- Gaps recorded in the rule files' `# Notes` (J18.6): 702.26f tracking durations, 610.4
  until-effects (Teferi's Protection's delayed phase-in is not modelled; its fixture is the
  phase-out sentence only), 702.26k/m/n (leaving the game, multiplayer/skip), `mods()` own
  rule changes for a phased-out participant, and controller revert while phased out (702.26e).

## 2026-12-19 (bargain)

### Agreed with the user
- Bargain (702.166) from the approved B2 plan, without Casualty (its own later job): sacrificing a permanent as an additional casting cost, carried as a new `CastCostPart::Sacrifice`, with bargained-only targets (702.166d) through the shared awaken `only_if(was_bargained())` shape. A spell becomes cast once, after 601.2a-h are completed (601.2i), so cast triggers wait until every cost part is paid.

### Changed
- feat: `r702_166a_bargain` keyword (`702.166a/bargain`, `was_bargained()` read back from the paid marker, 702.166b/c/d); `CastCostPart::Sacrifice` and `AdditionalCost::sacrifice`, asked at 601.2e (`CandidateCheck::Sacrifice`, controlled permanents only) and paid at 601.2h as a `Sacrifice` attempt (701.21a), so it cannot be responded to and dies triggers wait for the spell to become cast. Tests: Candy Grapple bargained by an artifact, by a token, and unbargained; Perilous Myr dies-ordering; Brave the Wilds bargained-only land target (702.166d).
- fix (601.2i): `FullyPaidSpells` excludes spells still carrying `UnpaidCastCostParts`, so retrace/jump-start cast triggers no longer fire mid-casting; the retrace test gained Monastery Swiftspear.
- fix (bargain r2): MockGame battlefield spawn marks token definitions (empty name from `cards::token()`, or a name ending " Token") with `cards::Token`, as real token creation does, so `token()` matches setup tokens in every cost part; one permanent can no longer be chosen for two parts of one spell (601.2h) — already-chosen cards are excluded at 601.2e and dropped by the taker at 601.2h, for sacrifice, exile, discard and tap parts alike (no current card has two such parts, so no MockGame case reaches it).
- fix: `requirement_holds` InWorld paid arms evaluate the bare paid condition at the spell viewpoint instead of the full `Of(THIS, Paid…)` against a bare `Cast` event, where THIS cannot resolve.

### Touched outside the home area
- Shared types other crates read: `terms::CastCostPart::Sacrifice`, `terms::AdditionalCost::sacrifice`, the `bargain`/`was_bargained` card-text words, both card registries (Candy Grapple, Brave the Wilds), `keyword_samples`, and MockGame spawn marking setup tokens.

### Heads-up for other branches
- Gap recorded in `requirement_holds.rs` `# Notes`: the paid arms assume the `Of(..)` subject is the spell itself (`Paid…of(THIS)`); a non-spell paid subject would be silently reinterpreted. No card has one today.

## 2026-12-19 (reconfigure)

### Agreed with the user
- Reconfigure (702.151) per the orchestrator's correction to plan J03a: the "stop being a creature"
  effect is created at the moment of attaching and lasts until unattached — not a static ability —
  so it survives losing reconfigure while attached (Scryfall ruling 2022-02-18, Rabbit Battery).
  It lives in its own rule file with a new `Duration::UntilUnattached(host)` duration.

### Changed
- feat: `r702_151a_reconfigure` keyword (attach to another target creature you control / unattach,
  both only as a sorcery, the unattach half gated on `count(creature() & equipped())`); `events::Detach`
  (701.3d, carrying object + target), `EffectKind::Detach` + `card_text::detach`, its performer and
  the `r701_3d_detach` system in `r701_3_attach.rs`; `Layered::LoseTypes` (613.1d layer 4) with
  `All::lose_types`, removing correlated creature subtypes with the creature type (205.1a);
  `RABBIT` creature subtype. `r702_151b_reconfigure_stops_being_a_creature` spawns the lose-types
  effect on `Did<Attach>` when an Equipment with reconfigure attaches to a creature (timestamp =
  moment of attaching; moving straight to another creature ends one effect and starts another) and
  despawns it once the Equipment is no longer attached to that host — by `Detach`, by 704.5n, or by
  either object leaving the battlefield (701.3d). 301.5c added to `r704_5n`: a creature Equipment
  without reconfigure attached to a creature becomes unattached. Test card Rabbit Battery. Tests in
  `r702_151b_...`: attach stops being a creature (no printed P/T, Rabbit subtype gone, host 3/3 with
  haste), unattach restores printed 1/1 + Rabbit and records one `Detach`, unattach refused while
  unattached, host dying restores it, reconfigure straight to another creature, and self-target refused.
- refresh: resolution system count 116 (112 + the 701.3d detach `resolved_by` systems); the two
  702.151b settle systems are added systems before the layer pass.

### Touched outside the home area
- Shared types other crates read: `terms::Duration::UntilUnattached(Entity)`, `terms::Layered::LoseTypes`,
  `All::lose_types` + `card_text::detach`, `events::Detach` + `EffectKind::Detach` + `AnyEvent::Detach`,
  `constants::RABBIT` (in `CREATURE_TYPES`), the `reconfigure` keyword + alias + sample, and the
  `RABBIT_BATTERY` test card (rule-engine registry).

### Heads-up for other branches
- Gaps recorded in `# Notes`: no card in the pool removes abilities, so the "loses reconfigure while
  attached" ruling has no test (the design holds by construction: the effect's ending reads the
  attachment, not the keyword); Kindred is not modelled, so 205.1a keeps no subtype shared with it;
  `LoseTypes` removes correlated subtypes only for the creature type. Attach-new-timestamp (701.3c)
  is still not tracked for attachments.

## 2026-12-19 (reconfigure round 2)

### Agreed with the user
- Review fixes for reconfigure (702.151): an Equipment attached to a permanent that stops being a
  creature becomes unattached (301.5c/704.5n, general in `r704_5n`); the Aura half (704.5m) was
  checked and fixed the same way via the enchant filter; the 702.151b effect ends when the
  Equipment itself leaves the battlefield (701.3d); the unused `All::lose_types` builder is removed
  (`Layered::LoseTypes` stays).

### Changed
- fix: `r704_5n` makes any Equipment whose host is not currently a creature illegal; `r704_5m`
  also buries an Aura whose enchant filter (evaluated now, like `r608_3a`) no longer matches its
  host; `r702_151b`'s ending system also despawns the effect when the Equipment has `LeftZone`.
  Tests: chained Rabbit Batteries (A unattached and a creature again when B reconfigures away),
  host returned to hand (Unsummon), two reconfigure Equipments on one host, Equipment destroyed by
  Krosan Grip ends its effect, and Holy Strength on a Rabbit that stops being a creature goes to
  the graveyard.

## 2026-12-19 (dredge 702.52, J02-A)

### Changed
- Optional `Instead` can now be declined: `ReplacementOutcome::Declined` (616.1e) with
  `Then::optional` (vocabulary delegate, `mtds/then/optional.rs`); the 616.1 pipeline
  materializes a `then: may(..)` replacement as accept/decline `ChooseReplacement`
  options, a decline marks the instance applied (614.5) and lets the event happen (614.6).
  A split instruction asks for one individual draw at a time (121.2): later draws wait in
  `DelayedRemaining` until the answered replacement has resolved (121.6b), so a card milled
  by the first dredge can dredge the next.
- `Continuous::functions_in(zone)` (113.6b), read by `Rules::functions_in_zone` in
  `replacements` (default battlefield/stack, unchanged) and `static_changes` (default
  battlefield, unchanged). A replacement without `functions_in` still works only from the
  battlefield/stack - proven by Leyline of the Void in hand not replacing a graveyard move.
- Dredge keyword (`r702_52a_dredge.rs`): as long as its owner has at least N cards in
  their library, if they would draw, they may mill N and return this card from the
  graveyard to hand; fewer than N cards means no offer (702.52b). Test card Stinkweed Imp
  (Imp subtype omitted: no IMP constant exists yet). Tests in `r121_1_r121_2_draw` (accept,
  decline, fewer-than-N, two Imps one-or-none, Divination chain) and `r614...` (Leyline gate).

### Touched outside the home area
- Shared types other crates read: `ReplacementOutcome::Declined`, `Then::optional`,
  `Continuous::functions_in`, `Rules::functions_in_zone`, `PendingReplacement::remaining`,
  `DelayedRemaining`, the `dredge` keyword + alias + sample, and the `STINKWEED_IMP` test
  card (vocabulary and rule-engine registries).

## 2026-12-19 (dredge round 2)

### Changed
- The two-tick `DelayedRemaining` wait is gone. Remaining draws of a split instruction
  wait in a delayed queue until the ask queue is empty and no pending replacement still
  carries remaining draws, so the previous replacement (mill, return, graveyard-order
  pick) has settled before the next draw is offered. While the queue is non-empty the
  resolution is waiting (`ResolutionMayState::sequence_pending`, read by `answer_asks`):
  priority is not resumed, and r117_5 performs no state-based actions and puts no
  triggers on the stack (117.5/704.3); a blocking pending choice (graveyard-order pick
  included) defers them too. Attempts are taken in 121.2c order (active player first),
  and a later player's draws wait behind an earlier player's remaining draws.
- `Then::split_may`: a mixed mandatory+may `Then` now offers the full branch and the
  mandatory-only branch instead of silently dropping the may part.
- IMP subtype constant (205.3m) on Stinkweed Imp; Vision Skeins test card ("Each player
  draws two cards."). check-quotes over touched files prints mismatches: 0 (the two old
  quotes fixed, plus 118.12a verbatim in effect.rs).

### Touched outside the home area
- Shared types other crates read: `ResolutionMayState::sequence_pending`, the
  `Then::split_may` builder, `IMP`, and the `VISION_SKEINS` test card (vocabulary and
  rule-engine registries). `DelayedRemaining` is removed.

## 2026-12-19 (casualty)

### Agreed with the user
- Copies remember paid costs (707.10, plan J04.0), then Casualty (702.153): a copy of a spell
  carries the additional and alternative cost markers paid for the original, with nothing
  pending (a copy is not cast, so no cast trigger fires for it); casualty's "power N or
  greater" reads the creature's current power. Test cards: Join the Maestros (no target) and
  Light 'Em Up (target creature or planeswalker, found on Scryfall), besides the Ogre Warrior
  token Join creates.

### Changed
- feat (707.10): `perform_copies` in `r707_10_copy_spell` also copies
  `stack::CastWithAlternativeCost` and `stack::CastWithAdditionalCosts` (with `pending`
  cleared) onto each copy; the replicate test asserts each of the 2 copies reads
  `times_paid(702.56a/replicate) == Some(2)` and exactly 2 copies exist. The file's `# Notes`
  now records the unmodelled half of 707.10 (objects used to pay costs) instead of saying
  decisions are not stored.
- feat: `r702_153a_casualty` keyword (`702.153a/casualty`): `AdditionalCost::sacrifice` for
  `creature() & power().is(at_least(n))` (702.153a static half), plus the replicate-shaped
  cast trigger (intervening-if on the paid marker, `SpellCopyCount::Once`, 702.153b under
  `# Restates` with the shared-id deviation in `# Notes`). Tests in `r601_2h_pay`: paid copies
  Join the Maestros (2 Ogre Warrior tokens, the copy not cast again), unpaid does not copy,
  power 0 rejected / power 2 accepted, a Giant-Growth-pumped 0/2 pays casualty 2 (current,
  not printed, power), a countered-in-response Join still copies (1 token), and Light 'Em Up's
  copy takes a new target (707.10c).
- fixtures: `JOIN_THE_MAESTROS` and `LIGHT_EM_UP` cards and `OGRE_WARRIOR_TOKEN` in vocabulary
  testing, with rule-engine fixture wrappers and both `ALL_CARDS` registries; `keyword_samples`
  gains `casualty(2)`.

### Touched outside the home area
- Shared types other crates read: the `casualty` keyword and its `keyword_samples` entry, the
  Join the Maestros / Light 'Em Up / Ogre Warrior Token test cards in both registries, and
  `perform_copies` now writing the paid-cost markers on copy entities (readers of
  `stack::CastWithAdditionalCosts` / `CastWithAlternativeCost` now also see them on copies).

### Heads-up for other branches
- A spell copy now carries the paid markers with `pending` empty: `TimesPaid`,
  `PaidAdditionalCost` and `PaidAdditionalCount` readers answer for copies too, but no Cast
  event is written for a copy, so cast triggers (replicate, casualty, prowess) do not fire
  for it. Multiple casualty instances share the one keyword id (the 702.153b deviation in the
  keyword's `# Notes`), as with replicate and squad.

## 2026-12-19 (casualty round 2: 704.5e)

### Agreed with the user
- A copy of a spell outside the stack ceases to exist (704.5e, 707.10a), as a
  state-based action like tokens (704.5d): the copy moves like any spell, the moved
  object stays marked `SpellCopy`, and the next SBA check removes it. The `r707_10`
  `# Notes` deviation (a countered copy ends up in a graveyard) is closed, and the
  alternative-cost marker copy is recorded there as untested (no pool card reaches it).

### Changed
- feat: `r704_5e_copy_outside_stack` SBA (count 19 -> 20 in
  `add_state_based_systems`): despawns `SpellCopy` entities in any zone other than
  the stack or the battlefield, and zoneless copies with no `LeftZone` record,
  mirroring `r704_5d`. Resolving copies keep despawning directly in `r608_2n`;
  permanent-spell copies still lose `SpellCopy` entering the battlefield (707.10f
  is not modelled as becoming a token, recorded in the new file's `# Notes`).
- feat: `r400_6_move_to_zone` keeps `SpellCopy` on the new object for non-battlefield
  moves, so a countered or fizzled copy (701.6a, 608.2b) — incl. one rerouted to
  hand/exile by a paid-cost replacement — is removed by 704.5e instead of becoming
  a phantom card. Tests in `r704_5e_copy_outside_stack`: Cancel on a Train of Thought
  replicate copy leaves it in no zone (graveyard count 1, its `LeftZone` record
  points at a despawned entity) while the original resolves, draws and is buried.

### Touched outside the home area
- `r400_6_move_to_zone` now also reads `Has<SpellCopy>` and inserts it on moved
  objects; the SBA system count in `add_state_based_systems` rises by one.

### Heads-up for other branches
- Any reader that counts `SpellCopy` entities in a graveyard/hand/exile now only
  sees a copy transiently between its move and the next SBA check.



## 2026-12-19 (counted tap cost, then Conspire 702.78)

### Agreed with the user
- "Tap N untapped creatures you control" as a casting cost part (`CastCostPart::Tap` with
  `count`/`minimum`, `tap_up_to`/`tap_exactly`), replacing `TapCreature`; harmonize is
  `tap_up_to(1, creature())` and its power reduction (702.180a) is scoped to the alternative
  cost's parts, so an additional cost's tap part (conspire) reduces nothing. Behaviour
  unchanged for harmonize.
- Conspire (702.78a/b) on top, played through Gleeful Sabotage: exactly two different
  creatures, each sharing a current colour with the spell (105.1/105.2), may have summoning
  sickness (302.6 is about the tap symbol in an activated cost).

### Changed
- feat: `r702_78a_conspire` keyword (`702.78a/conspire`): `AdditionalCost` with one
  `tap_exactly(2, creature() & sharing_a_color_with(THIS))` part, plus the replicate-shaped
  cast trigger (intervening-if on the paid marker, `SpellCopyCount::Once`); 702.78b under
  `# Restates` with the shared-id deviation in `# Notes`. Fixture `GLEEFUL_SABOTAGE` in both
  testing registries; `keyword_samples` gains `conspire`.
- feat: 601.2e asks a tap part for the rest only: cards already chosen (earlier part, or an
  earlier answer to the same part) are excluded, the legality check needs only the
  remaining minimum, and one answer may tap fewer than still needed but never none while
  some are needed (harmonize may still answer empty). Tests in `r601_2h_pay`: Gleeful
  Sabotage taps two green creatures (one cast this turn, still summoning sick) and copies
  with a new target, no generic reduction; the same creature twice is refused; one
  colour-sharing creature makes the cast `CannotPay` with the card back in hand.
- feat: the owed casualty copy test: a copy whose only target Bolt removes in response
  fizzles (608.2b) and is in no zone afterwards (704.5e), while the original resolves.
- fix (engine): `translate_pick_filter` grounds `Condition::Of(holder, inner)` to the
  holder entity's terms, so a pick filter can say `Color(c).of(THIS)` (conspire's "share a
  colour with it"); previously untranslatable, the candidates list came back empty.

### Touched outside the home area
- `cast_cost_part.rs` (vocabulary), `pay_cast_cost_parts.rs`, `r601_2h_pay.rs`,
  `translate_pick_filter.rs`, both testing fixture registries, `keyword_samples.rs`.

### Heads-up for other branches
- `TapCreature`/`tap_creature()` are gone; use `tap_up_to`/`tap_exactly`. The engine adds
  "you control" and "untapped" (701.26a) to every tap part's filter at 601.2e. Multiple
  conspire instances share the one keyword id (the 702.78b deviation), as with replicate,
  casualty and squad.

## 2026-12-19 (Conspire round 2: grounded Y, harmonize origin, payment recheck)

### Agreed with the user

- Review findings 1–3 are fixed as far as they could be verified in this
  round; finding 3's MockGame tests are still red (see report-conspire-r2.md).

### Changed

- `grounded_holder` grounds `Y_VAR` as well as `X_VAR` and errors if a
  `Y_VAR` survives; unit test with a relative power condition under
  `.of(THIS)`.
- `UnpaidCastCostParts.from_alternative` records each part's origin at
  flatten time (alternative before additional); removal of an
  answered-empty part removes its record, and the harmonize reduction
  (`harmonize_tapped_creature`) selects by origin, not list position.
- `cast_cost_parts_still_payable` rechecks every chosen card at payment in
  `pay_total_cost` (mirroring convoke): tap cards untapped/controlled/on
  the battlefield (plus pending `ActivateManaAbility` sources), sacrifice
  cards controlled on the battlefield, exile cards in the part's zone,
  discard cards in hand; failing returns the cast before mana is spent.
- Tests: multicoloured conspire creature (Watchwolf) and colourless
  creature (Ornithopter) cases in `r601_2h_pay.rs`.

## 2026-12-19 (Conspire round 3: tap parts taken when picked, like convoke)

### Agreed with the user
- No payment-time recheck for tap parts: creatures picked for tap parts (conspire 702.78a,
  harmonize 702.180a) are tapped when picked, before 601.2g, like convoke's (702.51a), and
  untapped again when the cast is returned (732.1). Sacrifice/exile/discard picks are not
  taken early.
- `from_alternative: Vec<bool>` replaced by one list `UnpaidCastCostPart { part, origin }`
  with `CastCostOrigin::{Alternative, Additional, Base}`.

### Changed
- Removed `cast_cost_parts_still_payable` and its pending-activation reader.
- `take_the_chosen_cost_cards` taps fresh tap-part picks; `pay_cast_cost_parts` no longer
  taps (already tapped when picked). Return paths at 601.2e, 601.2g and 601.2h untap
  tap-part creatures when the cast is returned.
- Tests: `a_creature_tapped_for_conspire_gives_no_mana_for_the_same_spell`,
  `a_creature_tapped_for_harmonize_gives_no_mana_for_the_same_spell`,
  `conspire_creature_is_untapped_when_the_cast_is_returned_for_want_of_mana`,
  `a_creature_chosen_for_a_sacrifice_cost_can_still_tap_for_mana_at_601_2g` (casualty 2 with
  a Giant-Growth-grown Elves; no casualty-1 card is in the pool).
- `# Notes`: sacrifice-part creature sacrificed to its own mana ability at 601.2g is not
  modelled (no pool card has a sacrifice mana ability; 605.3a handles tap costs only).

## 2026-12-19 (dredge refresh onto Reconfigure/Bargain/Casualty)

### Agreed with the user
- Refresh only: the parent (with Reconfigure round 2, Bargain and Casualty
  including the 704.5e state-based action) merged into the dredge copy; no
  redesign and no behaviour change on either side.

### Changed
- Conflicts resolved as unions in the two testing registries and the
  branch-notes file (both sides kept, in file order). No count changed on
  this side: `add_state_based_systems` stays at the parent's 20 SBA systems
  (704.5e included) and this job adds no SBA system.
- Interaction checked: while held draws keep `sequence_pending` set,
  `r117_5` returns before the whole `StateBasedActions` schedule, so 704.5e
  (like every SBA) waits until the sequence completes and a player would
  receive priority (117.5/704.3) - a copy moved during the held draws is
  despawned by the first SBA pass after the last draw, not mid-sequence.
  The gaps recorded in the dredge files' `# Notes` are unchanged (608.2n
  still buries a resolving spell when its instruction begins; the Thought
  Reflection test keeps its idle-tick driver).

### Touched outside the home area
- Registry re-exports in `vocabulary/src/testing/mod.rs`,
  `rule-engine/src/testing/mod.rs` and `rule-engine/src/testing/__fixtures__/mod.rs`
  (union of the dredge names with the parent's Casualty/Bargain names).

### Heads-up for other branches
- None beyond the entries above: readers counting `SpellCopy` objects in a
  graveyard now also see them held, undeleted, for the duration of a split
  draw sequence that is still resolving (121.6b/614.11a), exactly as long as
  every other state-based action is held.

## 2026-12-19 (dredge round 3)

### Changed
- A player who leaves no longer strands a held draw sequence: the 616.1 pipeline
  discards a leaver's pending replacement (with its remaining draws) and their queued
  draws, the same cleanup `AskQueue::ingest`/`PendingChoice::refresh` already do for
  asks and choices. Tests: conceding instead of answering a Divination dredge in 3P
  (priority resumes, the others play on) and conceding the active player's first
  Vision Skeins choice (the next players still draw, in 121.2c order).
- One shared held-sequence condition: `PendingChoice::blocks_priority_or_held_sequence`
  is read by both `r117_5` (state-based actions) and `r603_3` (triggers on the stack),
  so neither runs between the draws of one instruction. No mill/draw trigger detector
  is wired today, so the gate is covered at unit level; `r603_3` keeps its stricter
  any-pending-choice guard.
- 614.11a queue order: an attempt arriving while a sequence is held (a draw the
  replacement itself makes) is queued before the remaining draws instead of behind
  them; unit test on the queue helper.

### Touched outside the home area
- `PendingChoice::blocks_priority_or_held_sequence` (shared by r117.5 and r603.3) and
  the 616.1 pipeline's new `players_who_left` discard and held-attempt queue order.

### Heads-up for other branches
- Triggers are now held while `ResolutionMayState::sequence_pending` is set, including
  via the direct `r603_3` registration in Update, not only inside r117.5's loop.

## 2026-12-19 (madness 1: exile instead, "exiled this way" trigger)

### Changed
- Madness 702.35a first half: a discarded madness card is exiled instead of put into
  its owner's graveyard, and the "exiled this way" trigger goes on the stack under its
  owner's control. The replacement targets the discard's hand-to-graveyard move
  (701.9a, cause = Discard), so the discard itself still happens (Did<Discard>) for
  every discard kind: effect, cost, and cleanup (514.1). The trigger currently
  resolves by the no-cast half only ("they put this card into their graveyard"); the
  madness cast is J02-C/D and is recorded in the keyword file's `# Notes`.
- The detector (`r702_35a_madness`) keys on the exile move's follow-up
  (BecomeDesignation MADNESS_EXILED, 400.7j), so a Leyline of the Void exile of the
  same card on the same move does not trigger; with both replacements applicable the
  affected player chooses (616.1). `TriggerQueue::push_provided_with_controller`
  carries the owner's control explicitly (603.3a), since an exiled card has no
  controller.
- Test card: Fiery Temper (real Oracle text, via Scryfall), reused by the madness
  cast job.

### Touched outside the home area
- None beyond the keyword/test registries for Fiery Temper and madness.

## 2026-12-19 (madness 2: cast for an alternative cost during resolution)

### Changed

- `events::CastWithoutPaying` renamed to `events::CastDuringResolution` (608.2g) with a
  `cost: Option<terms::AlternativeCost>` field (`None` = without paying its mana cost,
  `Some` = pay that alternative cost, 118.9) and a `cast: bool` written on the `Did`: a
  decline, a gone card (603.7c), a no-legal-target proposal (601.2e) and a cast returned
  before completion (732.1) report `cast: false`; only a completed cast (601.2i) reports
  `cast: true`. The rebound rule (general handler) carries the outcome on the stack spell
  (`stack::CastDuringResolution`) until 601.2i or a return site writes the `Did`.
- New `EffectKind::CastForAlternativeCost` + `cast_for(alternative)` card syntax (card words
  `without paying its mana cost` for the free kind unchanged); performer emits the renamed
  event with `cost: Some(..)`. `can_perform` unchanged: performability never judges the
  mana pool, so a player may accept and then fail to pay and be returned (732.1).
- `stack::FreeCast::alternative_id` replaced by `alternative: AlternativeCost`; cascade,
  ripple and rebound build the free one, the generic handler passes the announced cost.
  The pending cast marks `CastWithAlternativeCost(alternative)`, the no-target branch
  locks `UnpaidCost.mana = alternative.mana` (parts go to `UnpaidCastCostParts` with no
  stage, for 601.2e), and the card's own additional costs are offered first (601.2b) so
  the ordinary 601.2c machinery adds them (118.9d). Cost increases/reductions already
  applied via 601.2f (Thalia test was green before).
- Review madness1 fixes: 702.35c quoted in the keyword `# Notes` as not implemented; the
  two probes (two madness cards at once, three players) are tests in `r702_35a_madness`.

### Recorded differences

- Cascade/ripple: a cast returned after proposal (732.1) is not re-bottomed (Notes in
  `r702_85a_cascade.rs` / `r702_60a_ripple.rs` quote the missing words).

## 2026-12-19 (madness 3: its owner may cast it for the madness cost)

### Changed

- The madness keyword's triggered ability now announces `cast_for(madness cost)` on the
  exiled card (702.35a second ability, 702.35b): the cast-during-resolution handler asks
  the owner's may (608.2g), following 601.2a-i with no priority afterwards, during any
  resolution (an opponent's turn, cleanup). The madness cost is the one alternative cost;
  additional costs and increases apply through the ordinary stages (118.9d).
- `r702_35a_madness` also reads the cast's `Did` outcome: declined, no legal target, or
  returned unpayable (732.1) all report not cast, and a card still in exile is then put
  into its owner's graveyard once, only after the outcome is known (following `LeftZone`
  to the returned card). A cast card is not moved by the trigger: instants/sorceries go
  to the graveyard when they resolve (608.2n), permanents stay on the battlefield. A card
  that left exile before the trigger resolved is neither cast nor moved (400.7, 603.7c).
- `r305_6` basic-land mana abilities may now be activated while the player is paying a
  spell's cost even without priority (605.3a, the 601.2g window during a resolution);
  601.2g acceptance no longer depends on the pool at the moment of accepting.
- New fixture: Arrogant Wurm (real card; trample + madness {2}{G}) for the permanent case.

## 2026-12-19 (conspire refresh onto dredge)

### Agreed with the user
- Refresh only: the parent (with dredge, including Vision Skeins and
  Stinkweed Imp) merged into the conspire copy; no redesign and no
  behaviour change on either side.

### Changed
- Conflicts resolved as unions in the two testing registries and the
  fixture registry (Gleeful Sabotage kept with Stinkweed Imp and Vision
  Skeins, in file order) and in this file (the conspire entries kept with
  the parent's dredge refresh and dredge round 3 entries). No count
  changed on this side: `add_state_based_systems` stays at the parent's
  20 SBA systems and this job adds no SBA system.
- The job adds counted tap costs (`CastCostPart::Tap`, `tap_up_to` /
  `tap_exactly`), conspire (702.78a/b) on Gleeful Sabotage with tap
  parts taken when picked (601.2e/601.2g/601.2h, 701.26a, 732.1 untap on
  return), harmonize's power reduction scoped to the alternative cost's
  tap part (702.180a, origin recorded per part), and `grounded_holder`
  for `Of` conditions in pick filters. Gaps in the `# Notes`: 702.78b
  multiple instances share one keyword id (shared-id deviation); a
  sacrifice-part creature sacrificed to its own mana ability at 601.2g
  is not modelled (601.2h "Partial payments are not allowed"; no pool
  card has a sacrifice mana ability); 702.180b tap-as-you-pay timing.

### Touched outside the home area
- Registry re-exports in `vocabulary/src/testing/mod.rs`,
  `rule-engine/src/testing/mod.rs` and
  `rule-engine/src/testing/__fixtures__/mod.rs` (union of the conspire
  names with the parent's dredge names).

### Heads-up for other branches
- None beyond the entries above.

## 2026-12-19 (aura swap: 701.12 exchange and 702.65)

### Agreed with the user
- The exchange is 701.12 machinery, not keyword machinery: a generic `Exchange` event and
  `exchange(object, with-filter)` effect, performed by `r701_12d_exchange`, with the Aura filter
  (`card() & subtype(AURA) & in_zone(HAND.of(YOU))`) written on the effect in the keyword file.

### Changed
- New: `events::Exchange` + `ExchangeRequest`, `EffectKind::Exchange(filter)`,
  `card_text::exchange`, its performer (emits the request only when a card matches the filter,
  so an impossible `may` is never offered), and `r701_12d_exchange` (ask/auto-pick, then a
  checked plan: same owner 701.12d, all-or-nothing 701.12a, attachment transfer 701.12e with
  `Enchanting` set before the entering Aura moves, so 704.5m never sees it unattached).
- New keyword `aura_swap` (702.65a) and Arcanum Wings fixture played through MockGame
  (swapped with mana spent and abilities before/after; declined; no Aura in hand; Dead Weight
  cannot enchant White Knight; controlled-not-owned Aura is `#[ignore]`d: no pool card grants
  control of an Aura).
- Protection (702.16c/d in its keyword file): the cant-be-attached restrictions now read
  `(aura() | card() & subtype(AURA))` and the Equipment/Fortification equivalent, so an Aura
  or Equipment token (a permanent, not a card) and an off-battlefield card alike are refused;
  no pool card makes an Aura or Equipment token, so the filter is proved by the keyword's own
  unit test. The exchange test above is the first to reach 702.16c.
- Exchange pick (701.12d): a pick between several cards now carries the request's cause in
  `CandidateCheck::Exchange` (like Sacrifice's cause), so the auto-pick and pick paths agree
  on `Exchange.cause`; covered by a two-Aura-in-hand pick test.

### Heads-up for other branches
- `# Notes` in `r701_12d_exchange.rs`: zone-wide exchange (701.12f), control/life/numerical
  exchanges (701.12b/c/g) and a replacement redirecting one half (614.6) after the checks are
  not modelled.

## 2026-12-19 (castform1: `CastForm` on `Action::Cast`, J08.3a)

### Agreed with the user
- Refactor only, per brief-castform1: `Action::Cast` says the card and the form it is cast
  in (601.2b), but no play becomes legal or illegal. Only the forms that mean something
  today are declared (`Normal`, `Alternative(KeywordId)`); later variants are not declared
  early. A form the engine can't honour is refused, never silently cast another way.
  J08.3b follows in this copy and makes the announced form decide legality (601.3e).

### Changed
- `terms::CastForm` (`crates/vocabulary/src/terms/cast_form.rs:29`): a bare `Copy` name,
  `Normal` (default) or `Alternative(KeywordId)`; the cost data stays in the keyword's
  `AlternativeCost` parameters. `Action::Cast { spell, form }` with `Action::cast(spell)`
  (Normal, the short spelling: `p1.cast(x)`, the UI click and every test that casts
  normally keep it) and `Action::from_cast_in_form(spell, form)` (named `from_*` per
  LELE036, which the linter preferred over the plan's `cast_in_form`); test verbs
  `p1.cast_in_form(x, form)` / `TestPlayerActions::cast_in_form(..)` added.
- Every caller moved (16 files, 27 occurrences counted in this copy, as the plan lists):
  the legal-action listing still pushes `Normal` only
  (`push_three_term_actions.rs:33`), the UI click is `Normal`
  (`crates/ui/mtds/card_snapshot/click_action.rs`), and `oracle_engine_accepts` still
  ignores the form. No verdict change for `Normal`: `r601_2c` still infers the alternative
  cost from the origin zone.
- `r601_2a_cast` refuses an announced `Alternative` whose keyword is no usable alternative
  cost (its condition holding) from the zone the card is cast from: `CannotCast` before
  the move to the stack (`__rules__/r601_2a_cast.rs:84`), instead of silently casting the
  card another way. Round 2: the announced `Alternative`'s cost is recorded on the
  spell as `CastWithAlternativeCost` when it goes to the stack, and `r601_2c` takes
  exactly that cost (no MAY re-ask, no other cost, no mana-cost fall back); an
  announced cost that can't be paid is returned as any cast (732.1). `# Notes` in
  `r601_2a`, `r601_2c` and the flashback/retrace/jump-start notes record that
  `Normal` inference still differs from 601.2b (J08.3b).
- Tests: `casting_a_flashback_spell_from_graveyard_pays_flashback_cost` extended with a
  refused warp form (card stays in the graveyard, mana unspent) and the flashback form
  named on the successful cast; `cast_form` `test_usage` and the `Action` test extended
  per the plan. Red first: the warp form silently cast with flashback
  (`unwrap_err` on `Ok` at `r601_2c_targets.rs:1670`) before the refusal landed.

### Touched outside the home area
- `crates/ui/src/engine_host.rs` test and `crates/ui/mtds/card_snapshot/click_action.rs`
  (both in the plan's site list; the click is `Normal`, a form picker is a follow-up).
- `crates/rule-engine/src/testing/__app__/test_player.rs`: the `p1.cast_in_form` verb
  lives on `TestPlayer`, next to `p1.cast` (the plan named only `test_player_actions.rs`).

### Heads-up for other branches
- J08.3b changes behaviour on purpose: a `Normal` cast from a graveyard stops being
  inferred into its alternative cost there. Round 2 already made `r601_2c` skip the
  offer for an announced `Alternative` (its marker is read there). Nobody else reads
  the form yet.

## 2026-12-20 (facedown1: face-down permanents by an effect, J08.1+J08.7)

### Agreed with the user
- Both parts in one job so the status is tested in play (Cyber Conversion through
  MockGame); the values are layer 1b and copiable, effects/counters already on the
  permanent still apply on top, already face down does nothing (708.2b), and leaving
  the battlefield makes it the printed card again (400.7). Turning face up and the
  permanent's own printed abilities while face down (J08.2) are the next job.

### Changed
- `terms::FaceDown` + `FaceDownCharacteristics` (`crates/vocabulary/src/terms/face_down.rs`,
  `face_down_characteristics.rs`): the listed characteristics, defaulting to 708.2a
  (2/2 creature, no subtypes/colours/keywords). The 1b step
  (`mtds/characteristics/with_face_down.rs`, between `from_printed` and `with_effects`
  in both the layer pass and `Rules::characteristics`) replaces types/subtypes/colours/
  P/T/keywords/triggered abilities with the listed ones; name, supertypes and mana
  value are `Characteristics` fields the 1b step clears (round 2 below), so their
  readers ask `Rules::characteristics` instead of the printed definition.
- `events::TurnFaceDown` (Attempt → Resolve → Did, `characteristics` a non-arg field
  like `PutCounters::kind`), `EffectKind::TurnFaceDown(listed)` and
  `card_text::turn_face_down(subject, face_down()...)`; the performer lives in the
  renamed `perform_status_effects.rs` (phasing + face-down status effects, renamed
  because `perform.rs` and `entity_facts.rs` were at the 100-line clippy limit;
  `entity_definition_facts` was split out of `entity_facts.rs` for the same reason).
- Resolver `r708_2a_r708_2b_turn_face_down.rs` (renamed to list both rules, per
  VRDG003): inserts `FaceDown` only on a face-up permanent, so 708.2b does nothing
  and writes no `Did`; a phased-out permanent is skipped (702.26b). Registered in the
  settle pipeline before the layer pass. New object on a zone change carries no
  `FaceDown` (400.7); a phased-out face-down permanent phases in face down.
- Copies: `copied_definition` bakes a face-down source's listed values into the copy
  (707.2/707.3), which spawns face up; 708.10 noted in the rule file (no permanent
  copy effect exists yet).
- Cyber Conversion fixture (Scryfall text, `{U}{U}` instant) in both testing
  registries, plus `CYBERMAN` subtype const. Six MockGame tests in the rule file:
  characteristics before/after (types, subtype, colour, P/T, mana value, keywords),
  counters before + pump after, already face down, dies to Murder, copy via
  Replication Technique, phased-out round trip.
- Round 2 (review findings 1-4): `Characteristics` gained `name`, `supertypes` and
  `mana_value` (`from_printed` fills them, the 1b step clears them), and every
  permanent reader found now asks `Rules::characteristics`/`eval_*` (legend and
  world rules, `characteristic_amount`, `eval_supertype`/`eval_characteristic`,
  solver facts/`known_subtypes`/`burial_facts`, Aura/Equipment SBA, phase
  attachment checks; 305.6 reads the `EffectiveSubtypes` marker because `Rules`
  cannot join that system). A copy token keeps its copied name even when empty
  (`spawn_token` `is_copy`; created tokens still get the 111.4 subtype name).
  Refreshed onto Aura Swap (8b1fc4e0): the two rule-engine testing registries
  are unions (CYBER_CONVERSION with ARCANUM_WINGS).

### Touched outside the home area
- `perform_phasing_effects.rs` renamed to `perform_status_effects.rs` (delegate,
  shell and dispatch renamed to match) and `entity_definition_facts` split out of
  `entity_facts.rs`, both only to stay under the 100-line `too_many_lines` limit
  after adding the face-down arms; behaviour of both is unchanged.
- Registry lists in both crates' testing modules (Cyber Conversion) and the
  `FaceDown` re-exports in `cards/mod.rs`, the vocabulary prelude and `effects/mod.rs`.

### Heads-up for other branches
- J08.2 (next job in this copy) still has to gate the permanent's own abilities
  while face down: 1b already clears them from derived characteristics, but readers
  that walk the printed definition (statics, replacements, activated abilities)
  still see them. Recorded in the rule file's `# Notes`.
- Nobody else writes `FaceDown` yet; Morph/cast-face-down (J08.4) is the next writer.
- `Characteristics` is now also the name/supertype/mana-value answer for every
  object (printed values off the battlefield, last-known snapshot after leaving);
  readers that need the printed card in hand/library/graveyard or on the stack
  keep reading the definition there. `FaceDownCharacteristics` still cannot list
  a name, supertype or loyalty, or a non-creature type set (recorded in its
  `# Notes`).

## 2026-12-19 (madness 4: refresh onto conspire/phasing/castform, burial follows only a returned cast)

### Changed
- Refresh onto the slot (conspire, phasing, `CastForm` 8c1548e2): conflict markers
  resolved keeping both sides — registry unions (Arrogant Wurm/Fiery Temper with
  Gleeful Sabotage, Breezekeeper, Reality Ripple, Teferis Protection, Time and Tide),
  `r601_2c` reads both the cast-during-resolution outcome and the announced
  `CastWithAlternativeCost`, `r601_2e` keeps the incoming counted-Tap helpers,
  `r601_2g`/`r601_2h` keep both the outcome `Did` and the tap untap. A cast during a
  resolution already announces its cost through the same `CastWithAlternativeCost`
  marker `r601_2a` records for an announced form, so no second mechanism was replaced.
- Review madness3 finding 1 fixed: `put_the_uncast_card_into_the_graveyard` follows
  only the new object a returned cast leaves (exile, stack, back to exile, 732.1),
  recognised by the spell husk carrying this cast's outcome; a card that left exile
  another way is a new object (400.7, 603.7c) and is not moved even if in exile again.
- New test card Pull from Eternity ({W}, "Put target face-up exiled card into its
  owner's graveyard"): in response to the madness trigger the exiled card goes to
  the graveyard and nothing is cast. Targeting an exiled card needed the pick
  translator to accept shared zones (`InZoneOf(Exile|Stack, All)` via
  `shared_zone_literals`); `card()` cannot be the filter there (`Has(CardDefinition)`
  is untranslatable in a pick), so the card filters by zone only. Two madness
  creatures, one cast and one declined, is now a permanent test.
- Cascade/ripple `# Notes` now also record that the rest goes on the bottom before
  the cast is finished (at proposal), differing from "Then put all cards exiled this
  way that weren’t cast on the bottom of your library in a random order" / "then put
  all revealed cards not cast this way on the bottom of your library in any order".

## 2026-12-20 (castform3: legality in the announced form, 601.3e)

### Changed
- One seam: `CastForm::considered_definition` (`terms/cast_form.rs`) gives the
  definition legality, listing and the cast use; today's `Normal`/`Alternative`
  both give the printed card (118.9c), proven by its `test_usage`. No other form
  variant declared.
- Legality in a form: `legality_or_illegal_in_form` /
  `legality_with_facts_in_form` (Datalog, same cached Cast program — the form
  changes facts only) and `Evaluator::legal_in_form` (Rust) agree per form.
  Subject conditions now read `considered_*` relations, with fallback rules
  (`considered_card_type(X,T) :- card_type(X,T), !cast_form_card(X)`, and the
  colour/subtype/supertype/keyword/characteristic twins) so events without a
  form read exactly the plain facts as before. Continuous effects are included
  via `Rules::characteristics_in_form` (601.3e, last sentence).
- Zone permission by form: `normal_zone_permission` / `announced_form_usable`
  (Rules methods over `usable_alternative_costs`). A Normal cast from a zone
  where only an alternative cost allows it (flashback from the graveyard) is
  refused; the listing offers one `Action::Cast` per form
  (`push_cast_actions`, one Cast-program evaluation per distinct form).
- `r601_2a` judges the verdict in the announced form; `r601_2c` unchanged for
  announced forms (never re-asked) and for Normal casts from hand (still asked).
  Keyword `# Notes` (warp, spectacle, dash, evoke, blitz, flashback, retrace,
  jump-start, escape, harmonize, mayhem) made true for both ways.
- Tests migrated to the announced form where they cast from a graveyard
  (r601_2c/2e/2h, r701_9a madness cost, cost-changes origin, mayhem in
  translate_condition). New behaviour is tested by extending
  `casting_a_flashback_spell_from_graveyard_pays_flashback_cost` (Normal refused)
  and the insufficient-mana flashback test.
- UI unchanged: the click is a Normal hand cast (`click_action.rs`), and Normal
  hand casts still ask optional alternative costs in `r601_2c`, so warp/dash/
  evoke/blitz/spectacle stay reachable; the UI never offered a graveyard cast.
- Refresh onto Aura Swap, face-down permanents, linked abilities and the ability
  fields of `Characteristics`: the face-down step and `with_keyword_abilities`
  live in the one `characteristics_in_form` body (no second list of steps), and
  `form_facts` reads supertypes and mana value from those considered
  characteristics. Review follow-ups: announced spectacle/surge casts (and a
  refused announced form when the condition is false) are real tests in
  r601_2h, the seam doc names the other match sites, the cost-change bench query
  uses the considered fallbacks, and surge/prowl/freerunning notes gained the
  announced-form paragraph.

## 2026-12-20 (linked abilities: the exiled card, 607.2a)

### Changed
- Linked-object state for "the exiled card" (607.1, 607.2a, 406.6): new `terms::LinkedObjects`
  (designation to linked objects), `events::LinkObjects` performed by
  `r607_2a_linked_abilities`, `EffectKind::LinkObjects` + `linked(object, to, designation)`
  builder, `linked_objects(D)` / `owner_of_linked(D)` references, and trigger capture in
  `push_checked_with_event` so the link is captured when the referring ability triggers and
  survives the source leaving (also for a token source, 704.5d). The engine had no such
  record before: warp/madness only mark the exiled card itself with a designation,
  `LeftZone` is look-back for the moved object, and there is no 610.3 "until this leaves"
  record to extend.
- Journey to Nowhere fixture (real Oracle text): the entering ability exiles target
  creature and links the new exiled object to Journey; the leaves ability returns the
  linked card from exile to the battlefield under its owner's control. A follow-up on a
  move now binds `THIS` to the source of the effect that moved the object
  (`bind_then_source`), because the follow-up context in `r400_7j` has the moved object
  as its source: it rewrites `THIS` in the effect's `object` and in a `LinkObjects` `to`
  (the effect kind and each follow-up's kind, recursively through `then`), but not in
  `target`/`affected` or a follow-up's own `object`.
- Tests in `r607_2a_linked_abilities.rs`: the exiled card returns under its owner's
  control; Journey destroyed in response to its entering trigger (the leaves trigger
  resolves first, nothing returns, the creature is exiled for good); an exiled card that
  left exile in between (Pull from Eternity) is not returned; two Journeys each return
  only their own card, and a token Journey (Replication Technique) returns its card.
  607.3 (several cards from one pair) is in that file's `# Notes`: trigger copies are not
  implemented yet, and `owner_of_linked` would return nothing for cards of different
  owners and the first only for same-owner cards.
- Soulbond deliberately does not use `LinkedObjects` (orchestrator decision): pairing
  gets its own state under 702.95b in its own job.

### Heads-up for other branches
- System counts in `rules_plugin` tests change (one new settle system, r607_2a).
- `bind_then_source` changes the `then` follow-up stored on a move when it references
  `THIS` in its `object` or in a `LinkObjects` `to`: those now name the moving effect's
  source as a concrete entity (400.7j); `target`/`affected` and follow-ups' own `object`
  are not rewritten.

## 2026-12-20 (linked abilities refreshed onto turn face down)

### Changed
- Refresh of the linked-abilities job (607.1, 607.2a, 406.6; Journey to Nowhere)
  onto the parent's turn-face-down work (708.2a, 708.2b): conflict markers resolved
  keeping both sides — registry unions (`CYBERMAN`/`CYBER_CONVERSION` with
  `EXILED`/`JOURNEY_TO_NOWHERE`; `FaceDown`/`FaceDownCharacteristics` with
  `LinkedObjects`; `face_down`/`turn_face_down` with `linked`), and the settle
  pipeline registers both `LinkObjects` (607.2a) and `TurnFaceDown` (708.2a/708.2b).
  No behaviour changed on either side.
- Gaps recorded in `r607_2a_linked_abilities.rs` `# Notes` stand: 607.3 (several
  cards from one pair) — trigger copies are not implemented yet, and
  `owner_of_linked` returns nothing for different owners and the first only for
  same-owner cards.

## 2026-12-20 (abilities A: ability fields on Characteristics)

### Changed
- `Characteristics` gains `activated_abilities`, `continuous_abilities`,
  `replacement_abilities` and `spell_ability`, seeded in `from_printed` from the
  printed definition (113.3, 613.1, 613.1f); no reader moves yet (jobs C/D/E later).
- `with_keyword_triggers` renamed `with_keyword_abilities`: one final pass expands
  each keyword's triggered, activated and continuous modifications into the matching
  list; `Characteristic` stays in `from_printed` and `Rule` stays read from
  `keywords` (611.3b).
- New `with_ability` pushes one `logic::Ability` into its list; a keyword static
  pushes only to `keywords` (the final expansion owns keyword abilities).
- New `CardDefinition::replacement_abilities()` accessor mirroring
  `triggered_abilities()`. Face-down clearing of the new lists is job I, not A.
- Refresh onto abilities D/C1 (static/replacement/activated read from current
  characteristics): those readers call `characteristics()` = `Normal` form of
  the one `characteristics_in_form` body, so a cast is still judged in its
  announced form and every other object reads its current abilities as before.

## 2026-12-20 (abilities D: static/replacement readers read the layered list)

### Changed
- Static and replacement readers now read `Rules::characteristics(entity, false)`
  instead of the printed `CardDefinition`: `r611_3a_static_effects` (both the
  still-applies check and the spawn loop) reads `continuous_abilities`;
  `static_changes` and `replacements` read the same list (the `Rule` filter and
  `functions_in_zone` unchanged); `mods` reads `replacement_abilities` from the
  characteristics it already fetched (look-back kept); `stack_has_split_second`
  reads `keywords` from characteristics.
- Behaviour-preserving refactor (job D of the abilities plan): no test changed.
  A keyword lost in layer 6 no longer contributes its continuous abilities via
  these readers, and a granted keyword now counts for split second; face-down
  clearing of the new lists is still job I.

## 2026-12-20 (abilities C2: mana, cost-change and test-helper readers read the layered list)

### Changed
- Mana readers now read `Rules::characteristics(entity, false)` instead of the
  printed `CardDefinition`: `r605_3a_mana_abilities` and
  `r305_6_basic_land_mana_ability` (gained a `Rules` param in a `ParamSet` with
  the mana-pool query) read `activated_abilities`; `has_mana_source` reads the
  characteristics' subtypes (a basic land type, 305.6) and its tap-cost mana
  abilities; `r601_2h_pay` asks `answers.has_mana_source(controller)` (in a
  `ParamSet` with the cost payer) instead of its own untapped-permanent query.
- Cost-change readers: `ordered_cost_changes` now takes
  `&cards::Characteristics` (its continuous list, then keyword `Rule` mods;
  keyword continuous cost changes already sit in the continuous list, so they
  are not read twice). Callers moved: `compile_card_cost_changes`,
  `r601_2f_total_cost` (read-back by ordinal), both solver test files, and
  `cost_changes`. The test helper `mtds/test_ability/activated_ability`
  builds the list via `from_printed` + face-down + keyword expansion (it only
  has `&MockGame`, so it cannot run a `Rules` system).
- Behaviour-preserving refactor (job C2 of the abilities plan): no test's
  asserts changed. A granted tap mana ability now counts as a mana source and a
  face-down land (no basic land subtype in its characteristics) no longer does.
  Refreshed onto C1/castform3: `r605_3a` and `r305_6` read via C1's
  `Rules::activated_abilities`; `has_mana_source` keeps its single
  characteristics fetch (it also reads subtypes) and the test helper keeps
  its `from_printed` build (it has no `Rules` system to call).

## 2026-12-20 (abilities C1: activated readers read the layered list)

### Changed
- New `Rules::activated_abilities(entity)` returns
  `characteristics(entity, false).activated_abilities` (602.2a: index is a
  position in that list). Moved readers: `r602_2_activate_ability`,
  `activation_facts`, `push_activate_actions`, `pair_facts`,
  `extend_activation_program`, `eval_activation_condition` — each dropped its
  printed `ordered_activated_abilities()` read (and, where only the definition
  was read for it, the `CardDefinition` fetch). Zone checks unchanged.
- Behaviour-preserving refactor (job C1 of the abilities plan): no existing
  test's asserts changed; the `characteristics` `test_usage` now also checks
  Hateflayer (printed) and Bonesplitter (keyword equip) match the ordered
  printed list. Mana/cost-change/test-helper readers stay printed (job C2).

## 2026-12-20 (abilities E: spell-ability readers read the layered list)

### Changed
- Spell-ability readers now read `Rules::characteristics(entity, false).spell_ability`
  instead of the printed `CardDefinition`: `r608_2b_illegal_targets` (via
  `Targeting`'s Deref to `Rules`; its `CardDefinition` query component dropped),
  `r608_2_r608_2c_resolve` and `r701_10a_r701_10b_double_power` (both keep the
  `AbilityOnStack.effect` fallback for abilities on the stack).
- The resolving-spell keyword readers flagged by job D also moved to
  `characteristics(...).keywords`: `r702_131a_ascend` (ascend) and
  `r608_2n_graveyard` (rebound; `GameMut`+`Rules` as a `ParamSet`, type-line
  check still printed). Cast-path readers (601.2c/2e, copy spell) stay printed.
- Behaviour-preserving refactor (job E of the abilities plan): no test changed.
  Face-down clearing of `spell_ability` is still job I (`with_face_down` does
  not clear it yet), so no face-down spell changes behaviour here.

## 2026-12-20 (speed: current continuous abilities without rebuilding every card)

### Agreed with the user
- Job `speed` (orchestrator brief): restore the pre-02cad1e4 speed with exactly
  the post-02cad1e4 behaviour; one new `Rules` question for the continuous
  abilities an object has now (613.1f), no cache, no new resource/component.

### Changed
- New `Rules::continuous_abilities(entity)` (`mtds/rules/continuous_abilities.rs`,
  shell in `src/rules/rules.rs`): printed continuous abilities, then keyword
  continuous abilities, from the printed card alone — unless the object is face
  down, a continuous effect with a `Characteristic` modification is on it, or a
  printed keyword carries a `Characteristic` modification, in which case it
  answers with `characteristics(entity, false).continuous_abilities` as before.
- Readers moved to it: `static_changes`, `replacements`, `r611_3a_static_effects`
  (both reads). `has_mana_source` checks controller/battlefield/untapped before
  asking `characteristics` (trace kept for the candidates asked about).
- Guard in the new file's `test_usage`: every `ALL_CARDS` card (one hand game,
  ~0.5 s for the whole test) plus lost-keyword (Test Night of the Hunt),
  gained-keyword (Always Watching) and face-down (Cyber Conversion) scenarios
  assert equality with `characteristics(..).continuous_abilities`, order included.
  Breaking the shortcut to printed-only failed it (Arrogant Wurm madness).
- Partition hash:1/6, same command: 87.1 s wall / 525 s sum before,
  40.7 s / 217 s after (target was the 32 s / 163 s of 961b8153: not reached,
  see report-speed.md for the ranked remainder). `mods` fast path measured
  +~5% only and was reverted (outside this job's file list).

### Touched outside the home area
- None beyond the job's file list (no `crates/vocabulary` change).

### Heads-up for other branches
- New `Rules::continuous_abilities(entity)` method (atomic delegate into
  `mtds/rules/continuous_abilities.rs`); readers that need the current
  continuous list should use it instead of `characteristics(..).continuous_abilities`.

## 2026-12-20 (abilities B: layer-6 GainAbilities)

### Changed
- New `Layered::GainAbilities(Vec<logic::Ability>)` (613.1f, layer (6, 0)): one effect, one
  timestamp, abilities added in list order by `with_layered` via `with_ability`. A granted
  keyword static pushes only to `keywords` (the final keyword expansion owns its abilities);
  granted triggered/activated/continuous/replacement/spell abilities land in their lists.
- `Hash` added to `Ability`, `StaticAbility` and `Replacement` (the vec needs it; `Layered`
  already derived `Hash`).
- Checked the `Rules::continuous_abilities` shortcut (speed job): a `GainAbilities` effect is
  a `Modification::Characteristic` on its target, so the shortcut falls back to
  `characteristics(entity, false).continuous_abilities` exactly as for `GainKeyword`; no
  in-world card emits `GainAbilities` yet, so the existing gained-keyword guard scenario is
  the reachable proof.
- Known bug recorded (AGENTS rule 12, `r613` # Notes): a second granted instance of a keyword
  whose CR text counts instances (prowess 702.108b, annihilator 702.86b, etc.) is still dropped
  by the keyword dedup in `with_ability`/`with_layered`; ignored red test
  `gaining_prowess_twice_counts_twice`. Keywords the CR calls redundant stay deduped.
