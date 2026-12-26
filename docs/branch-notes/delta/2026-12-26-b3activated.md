# b3activated

## 2026-12-26 (b3activated: an activated cost is a lone cost verb)

### Agreed with the user

Plan M1/M2 (batch 3 steps 4 and 6) and the brief `brief-b3activated.md`: costs use effect verbs; `activated(..)`
takes a lone cost verb joined with `&` to others; crew, saddle, station say their cost with `tap(..)` and
`with_total_power(at_least(..))`; plot says `cast_without_paying(THIS)` again without bringing bug 4 back.
No new `Change` / `EffectKind` / `Modification` variant. Refactor: no new test, no behaviour change.

### Changed

- `terms::Selection` gains `total_power: Option<terms::TotalPower>`; `AnyNumberOf::with_total_power(at_least(..))`
  (`crates/vocabulary/src/terms/any_number_of.rs`) builds the crew/saddle selection.
- `tap(..)` (`crates/vocabulary/src/card_text/effects/tap.rs`) carries the tap-others reading on
  `logic::CostOrEffect` (`tap_others` field); a total-power tap's casting side stays `CostExpr::unpayable()`.
  `&` of two different tap-others readings is unpayable, never one silently kept
  (`crates/vocabulary/mtds/cost_or_effect/bit_and_bitand.rs`).
- `terms::ActivationCost` converts from a lone `CostAction`, `TapOthers`, `PermanentActivation`, `SelfCost`,
  `logic::CostExpr` and `logic::CostOrEffect` (`crates/vocabulary/src/terms/activation_cost.rs`): mana becomes
  `Pay` (only when non-empty), station's tap becomes `OneOther`, a part with no activation shape becomes an
  unpayable total-power bound (118.3), never a free cost. Engine storage `TapOthers` and its solver are unchanged;
  “untapped” and “you control” are still added by `tap_others_choice`.
- crew (`r702_122a_crew.rs`), saddle (`r702_171a_saddle.rs`):
  `activated(tap(any_number_of(another_creature()).with_total_power(at_least(amount))), ..)`; station
  (`r702_184a_station.rs`): `activated(tap(one(another_creature())), ..)`. No `logic::Cost::default() & ..` left.
- `cast_without_paying(..)` (`crates/vocabulary/src/card_text/effects/cast_without_paying.rs`) returns
  `logic::CostOrEffect` with an empty cost, so plot (`r702_170a_plot.rs`) reads
  `YOU.may(cast_without_paying(THIS)).rather_than(MANA_COST)` again and bug 4 stays impossible by type.
  Its other callers were checked: cascade (new `CostOrEffect::if_` delegate), rebound, cipher (one closure line).

### Touched outside the home area

- `crates/vocabulary/src/terms/selection.rs`, `any_number_of.rs`, `card_text/one.rs`, `card_text/up_to.rs`:
  `Selection` has a new field; every construction sets `total_power: None` except crew/saddle's.
- `crates/vocabulary/src/logic/cost_or_effect.rs`: new `tap_others` field and `if_` delegate; existing
  `test_usage` extended with the activation conversions and the empty `cast_without_paying` cost (no new test).
- `crates/vocabulary/src/card_text/effects/cast_without_paying.rs`: return type `Effect` -> `CostOrEffect`.
- `crates/vocabulary/src/keywords/r702_99a_r702_99b_r702_99c_cipher.rs`: `.then(cast_without_paying)` ->
  `.then(|created| cast_without_paying(created).into())` (the return-type change above).

### Heads-up for other branches

- A `Selection` literal anywhere must now name `total_power` (or `..`).
- `cast_without_paying(..)` is a `CostOrEffect`: it still converts into an `Effect` (`Into`), and gains
  `.rather_than(..)`; a bare use as a closure returning `Effect` (`.then(cast_without_paying)`) no longer
  typechecks — wrap it.
- Trading watch: `From<CostOrEffect>`/`From<CostExpr>` for `ActivationCost` maps a part with no activation
  shape to `TapOthers::TotalPower(u32::MAX)` (unpayable); a future activation verb (sacrifice others, discard)
  needs its own `CostAction` handling there, on purpose.
