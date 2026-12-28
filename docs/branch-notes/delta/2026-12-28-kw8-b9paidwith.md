# kw8-b9paidwith

## 2026-12-28 (kw8-b9paidwith: paid_with(ID) cost reductions; station tap shape; bugs 6 and harmonize half of 9)

### Agreed with the user

Plan `kw8/plan.md` batch 9, decisions K11/K16 (`paid_with` accepted), and the 2026-12-28
update in `worker-env.md` (new names within the plan need no separate yes; list them in the
report). Each cast-cost reduction is written in its keyword with `paid_with(ID)`; the engine
reads it back by the named cost's id/instance, not by keyword id spelled in the engine or by
cost-part shape. Then bug 6 (offering reads only its first instance) and the harmonize half
of bug 9 (any tapping alternative cost reduced), each red first. Station follows
`docs/refactors/station-tap-shape-matched-twice.md` (deleted with this job).

### Changed

- New `paid_with(ID)` (`crates/vocabulary/src/card_text/conditions.rs:299`,
  `terms::PaidWith` in `crates/vocabulary/src/terms/paid_with.rs`): `.power()`,
  `.mana_value()`, `.mana_cost()` (`crates/vocabulary/mtds/paid_with/{power,mana_value,mana_cost}.rs`)
  build a `CostAmount` whose `paid_with` (`terms::PaidWithAmount`/`PaidWithKind`,
  `crates/vocabulary/src/terms/cost_amount.rs`) names the cost and which characteristic to
  read. The instance is stamped like `cost_of(ID)`'s
  (`crates/vocabulary/mtds/rule_change/stamp_paid_instance.rs`).
- Keywords write their reductions: emerge and emerge-from `.mana_value()`
  (`r702_119a_emerge.rs:39,55`), offering `.mana_cost()` (`r702_48a_offering.rs:41`),
  harmonize `.power()` (`r702_180a_harmonize.rs:42`).
- `r601_2h_pay` reads them when the cost answer is taken: `paid_with_object`
  (`r601_2h_pay.rs:244`) resolves the named (id, instance) to its chosen object via the new
  `UnpaidCastCostPart.cost` tag, `cost_reduced_by_paid_with` (`r601_2h_pay.rs:260`) applies
  power (702.180a), mana value (702.119a) or mana cost (702.48a, 118.7). The old readers in
  that file (emerge/offering ids, `paid.contains&(offering, 0)`, harmonize's any-tap shape)
  are gone. 601.2f's Datalog compiler skips `paid_with` entries
  (`crates/rule-engine/mtds/solver/compile_cost_change_entry.rs:43`), so no double count.
- Cast-cost parts are tagged with the cost they came from: `UnpaidCastCostPart.cost`
  (`crates/rule-engine/src/stack/__basic__/structs.rs:103`) and the parallel
  `CastWithAdditionalCosts.part_costs`, filled where parts are appended (`r601_2c_targets`,
  `cast_costs` flattening) and in the free-cast path.
- Station: the spelled-out `Tap { count: 1, minimum: 1, filter }` arm is deleted from
  `activation_parts_payable` (`crates/vocabulary/mtds/cost/activation_parts_payable.rs`); a
  station tap is exactly `CostPart::TapOthers(_)`, as `tap_others` already read it.
- Bug 6: declining an offering returns the cast only when no offering instance was paid and
  none is still pending (`r601_2c_targets.rs:1669`); the reduction now reads the paid
  instance (above). Red test `declining_the_first_offering_and_paying_the_second_...`
  (`tests/keywords/offering.rs:55`, local `TEST_OFFERING_TWICE`).
- Bug 9 (harmonize half): a non-harmonize tapping alternative cost reduces nothing. Red test
  `tapping_a_creature_for_a_non_harmonize_alternative_cost_reduces_nothing`
  (`tests/keywords/harmonize.rs:66`, local `TEST_TAP_ALTERNATIVE`).
- The `verdigris-vocabulary` skill §2 gains the `paid_with(ID)` row.

### Touched outside the home area

- `crates/vocabulary/src/terms/cost_amount.rs`: `CostAmount` gains `paid_with:
  Option<PaidWithAmount>`; its few literals (mul_count, all/costs_less test, one solver
  test) name `paid_with: None`.
- `crates/rule-engine/src/stack/__basic__/{structs,cast_with_additional_costs,pending_free_cast}.rs`:
  part tagging above; every `CastWithAdditionalCosts` literal names `part_costs`.
- `crates/rule-engine/__comprehensive_rules__/r601_2c_targets.rs`: `cast_costs` tags parts;
  `hold_for_cost_parts_or_payment` takes the alternative cost (its parts and id/instance);
  the offering decline check is instance-agnostic. `r601_2f_total_cost.rs`: notes only.
- `crates/rule-engine/mtds/pending_free_cast/offer_additional_costs.rs`,
  `mtds/cost_payment/pay_cast_cost_parts.rs` (test literal): the new fields.
- `docs/refactors/station-tap-shape-matched-twice.md`: deleted (done by this job).

### Heads-up for other branches

- `CostAmount` has a third field; `UnpaidCastCostPart` and `CastWithAdditionalCosts` gained
  fields — literals must name them.
- A `paid_with` reduction is read at 601.2h from the chosen object, not by 601.2f's Datalog
  reductions; the pre-existing ordering known bug in `r601_2h_pay` (reduction subtracted
  before 601.2f's increases) is unchanged and still noted there.
- Offering's cast-return on decline still matches the offering id in `r601_2c_targets`
  (its instant-speed permission is conditional on paying); it now reads any instance.
- `Amount::TappedCreaturePower` (station) is unchanged.
