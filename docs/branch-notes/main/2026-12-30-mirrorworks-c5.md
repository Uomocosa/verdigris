## 2026-12-30 (mirrorworks c5: current characteristics and cost now on CardSnapshot)

### Agreed with the user

- The two read-only reads approved 2026-12-30: (1) a card's characteristics
  now (name, supertypes, types, subtypes, colours, power/toughness,
  keywords) after all continuous effects, in any zone; (2) what its owner
  would pay to cast it from hand the ordinary way now (601.2f mana cost
  plus increases minus reductions), without casting. No rule changes.

### Changed

- Engine (`crates/rule-engine/mtds/mock_game/`, shells in
  `src/testing/mock_game/mock_game.rs`): `MockGame::characteristics_now`
  (inline one-liner over `Rules::characteristics(entity, false)`) and
  `MockGame::cost_now` (+ `pub(crate)` helper `hand_cost_changes`, and its
  mtds file). `Solver::cost_changes` alone answers nothing for a hand card
  (its spell filters require `ON_STACK`/`CONSIDERED_*` facts, see
  `translate_pick_condition.rs:78`), so `hand_cost_changes` evaluates the
  same compiled cost-change program `Solver::cost_changes` builds, with the
  hypothetical-cast facts legal actions add in `push_cast_actions`
  (`Solver::form_facts` for `Normal`, plus `ON_STACK` and
  `CAST_FROM(card, Hand)`). `cost_now` then reads the answers back and
  applies `Solver::total_mana_cost` exactly as `locked_in_total`
  (`r601_2f_total_cost.rs`) does; a land or a card not in hand gives `None`.
- UI: `CardSnapshot` gains `current_characteristics:
  Option<Box<crates::Characteristics>>` (boxed: an unboxed field pushed an
  existing test's snapshot array over the large-stack-arrays limit) and
  `cost_now: Option<Vec<cards::ManaSymbol>>`, both `None` unless the card's
  front is visible to the viewer; `cost_now` only for hand cards.
  `is_land`, `is_creature` and `colors` now read the current
  characteristics (falling back to printed when none were read, e.g.
  previews); `type_line` and `mana_cost` stay printed. New drawing
  helpers in `mtds/card_snapshot/`: `current_type_line`, `keywords_now`,
  `gained_keywords`, `lost_keywords` (methods moved there per LELECORE009:
  `is_land`, `is_creature`, `colors`, `power_toughness` too).
  `EngineHost::snapshot` preserves the new fields when it rebuilds hand
  and battlefield snapshots for playability.
- Tests: engine `cost_now` (Thalia {1} more, Frogmite affinity {4}->{2},
  untouched = printed, land = None, nothing cast), `hand_cost_changes`,
  `characteristics_now` (Wind Drake loses flying under Gravity Sphere).
  UI `from_zone` (Giant Growth + Jump: 5/5 and flying gained; Gravity
  Sphere: flying lost; Thalia/Frogmite cost now vs printed, nothing cast;
  opponent hand and library give nothing away) and `CardSnapshot`
  `test_usage` extended (untouched card: current = printed, land cost
  `None`). Searched for type-changing/lose-abilities cards with
  `grep '\.becomes('` and `lose(flying` in `testing/cards`: no Frogify,
  Humility or Lignify in the pool; Gravity Sphere (`lose(flying())`) and
  the `becomes(...)` cards (Awakening of Vitu Ghazi, Brave the Wilds,
  Warrior's Sword) are the closest — Gravity Sphere covers lost keywords.

### Touched outside the home area

- `crates/ui/mtds/card_snapshot/is_buffed.rs` and `is_weakened.rs` (test
  call sites of the widened `CardSnapshot::from_engine`) and
  `crates/ui/src/testing/preview_data/preview_card.rs` (same).
- `CardSnapshot` is a type other crates (the UI drawing code) read: it
  gains two fields and `from_engine` two parameters; `colors`,
  `is_land`, `is_creature` and `power_toughness` now prefer current
  characteristics. No engine rule file changed
  (`git diff local/main -- crates/rule-engine/__comprehensive_rules__`
  is empty).

### Heads-up for other branches

- `EngineHost::snapshot` is much slower (see the c5 report: ~0.13 ms to
  ~8-13 ms per snapshot with 10 permanents and 7 hand cards, measured
  before/after; the brief said report and propose, not build a cache).
  Proposal recorded in the report: batch the cost-change program compile
  once per hand read, and/or skip cost now for cards the drawing does not
  show. `MockGame::cost_now`/`hand_cost_changes` are the engine-side
  surface for any follow-up.
