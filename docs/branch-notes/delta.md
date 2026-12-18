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
