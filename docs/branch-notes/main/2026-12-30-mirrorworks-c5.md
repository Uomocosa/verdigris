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

## 2026-12-30 (mirrorworks c5, round 2: the costs of a hand are worked out together)

### Agreed with the user

- Round 2 of c5: `EngineHost::snapshot` was measured at ~0.13 ms before c5
  and ~8-13 ms after (dev, 10 permanents + 7 hand cards). One read for the
  whole hand instead of one per card: compile the cost-change program once,
  project its facts once, evaluate per card with that card's hypothetical
  facts only. No cache, no rule change. Goal under 4 ms in dev; not reached
  means report the split and stop.

### Changed

- Engine: `MockGame::hand_cost_changes` (`pub(crate)`) now takes the whole
  slice of hand cards and returns a flat
  `Vec<(card, source, ordinal, times)>`: the program is compiled once and
  the base facts projected once, then per card a clone of the base facts
  gets that card's `form_facts`/`ON_STACK`/`CAST_FROM` and is evaluated
  alone, so no card's hypothetical facts are ever seen by another card's
  evaluation. New `pub(crate)` `MockGame::costs_now(answers, caster, cards)`
  turns the changes into a total per card (land or unknown card: `None`;
  untranslatable or unreadable change: the printed cost, as `cost_now`
  did). New `MockGame::hand_costs_now(player)` enumerates that player's
  hand in one `Answers` read and returns every hand card's cost now;
  `cost_now(card)` is a thin wrapper over `costs_now` for one card and
  gives exactly what it gave in round 1 (its tests are unchanged).
- UI: `CardSnapshot::from_zone` asks `hand_costs_now(owner)` once for a
  front-visible hand instead of `cost_now` per card.
- Tests: `hand_costs_now::test_usage` and the new
  `only_the_affected_card_in_hand_costs_more` (Thalia in play; Lightning
  Bolt in hand costs {1}{R} now, Grizzly Bears in the same hand keeps
  {1}{G}); `costs_now::test_usage` (Bolt affected, Forest `None`);
  `hand_cost_changes::test_usage` updated to the batch signature (Bolt
  sees Thalia's change, Bears see none). All round-1 tests unchanged and
  green.

### Touched outside the home area

- None beyond round 1's files.

### Heads-up for other branches

- Timing (temporary probe, removed; 50 snapshots, P1 10 permanents + 7
  hand cards, P2 2 permanents): dev 5.28 ms and 6.34 ms per snapshot on
  two runs — characteristics 1.24-1.41 ms, hand costs 3.44-3.72 ms, the
  rest 0.60-1.21 ms — so the under-4 ms dev goal is **not reached**;
  release is 1.18 ms per snapshot (characteristics 0.12 ms, costs
  0.97 ms, rest 0.09 ms). Per the brief, no further optimisation was
  built. The remaining per-card cost in dev is the per-card facts clone
  and program evaluation, which the isolation requirement keeps.
