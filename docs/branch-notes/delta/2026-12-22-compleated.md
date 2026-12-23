# 2026-12-22 compleated: paying life for Phyrexian symbols and entering with fewer loyalty (702.150a, 107.4f)

## 2026-12-22 (compleated: Phyrexian life payment recorded, compleated planeswalkers enter with loyalty minus two per symbol)

### Agreed with the user

- Brief `kw/compleated` (plan-compleated jobs 2 and 3, checked against the
  code after the planeswalker job landed): a player may pay a Phyrexian mana
  symbol with 2 life even when they have the mana (107.4f), the engine
  remembers how many symbols of the spell were paid with life, and a
  compleated planeswalker enters with two fewer loyalty counters for each.
  A card with several Phyrexian symbols, hybrid ones included, works.
- The choice changes how existing tests pay Phyrexian costs in exactly two
  places, both updated to announce paying mana: Tamiyo's cast test in
  `r122_6_put_counters.rs` and the Gut Shot cast in
  `r120_3e_damage_to_a_creature.rs` (`absorb_prevents_...`). The three
  Gut Shot tests in `r119_4_r119_8_pay_life.rs` and the one in
  `r611_3a_static_effects.rs` cast with no mana to pay the symbol with, so
  they needed no announcement and are unchanged.

### Changed

- `Cost` (`crates/vocabulary/src/logic/cost.rs`): `phyrexian: Option<Color>`
  is now `phyrexian: [u8; 5]` (how many of each color count are plain
  Phyrexian symbols) plus `phyrexian_hybrid: [u8; 10]` (one slot per
  unordered color pair), with `phyrexian_index` /
  `phyrexian_hybrid_index` in their own files, `with_phyrexian_hybrid`,
  `phyrexian_total`, `phyrexian_symbols` and `paying_life_for` in
  `mtds/cost/`. `plus` accepts `PhyrexianHybrid`; `printed_symbols`,
  `mana_value`, `increased_by`, `reduced_by` and `times` carry both fields.
  `with_phyrexian` now adds to the color count instead of setting it to 1,
  so two {R/P} symbols count 2 (the parser's per-symbol builds relied on
  the overwrite for a single symbol only).
- Parser: all twenty-one spellings of the ten hybrid Phyrexian symbols
  parse (`crates/parser/mtds/oracle_card/parsed_cost.rs`).
- Payment (`r119_4_r119_8_pay_life.rs`, now three chained systems): when
  the pool can pay every Phyrexian symbol with mana and the caster could
  pay 2 life, the caster is asked how many of the spell's Phyrexian
  symbols to pay with life (a `Number` choice, taken at payment as the
  Notes there record against 601.2b). When the pool cannot pay the whole
  cost, the smallest set of Phyrexian symbols paid with life that leaves
  the rest payable is taken, in printed order. Life is paid as one
  `LoseLife` of 2 per symbol, the symbols leave the locked-in cost, and
  the count is recorded on the spell as `stack::PhyrexianLifePaid`;
  601.2h then pays the remainder. Existing Gut Shot behaviour (no mana,
  1 life, can't lose life) is kept.
- `ManaPool::pay` pays a hybrid Phyrexian symbol with either component
  color (`assign_hybrid_phyrexian` in `mtds/mana_pool/`, backtracking over
  the pairs); plain Phyrexian symbols pay with their color as before.
- Compleated keyword (`r702_150a_compleated`, sample added): an entering
  modification resolved by the 614 pipeline after the other enters-with
  replacements (`ReplacementStep::Compleated`), reading the loyalty
  counters already on the entering move and taking two off per
  life-paid symbol. The collector in `mtds/rules/replacements.rs` now
  dedupes by (source, change) instead of by source alone, so a card's own
  intrinsic enters-with (306.5b) and its compleated keyword both apply.
- Fixtures: Tamiyo, Compleated Sage rewritten with its real cost
  {2}{G}{G/U/P}{U} and the compleated keyword; Nissa, Ascended Animist
  added ({3}{G}{G}{G/P}{G/P}, loyalty 7, compleated). Neither fixture
  writes loyalty abilities (306.5d/606 not modelled yet).

### Touched outside the home area

- `Cost` is read by every crate: the `phyrexian` field changed type and
  every exhaustive `Cost` literal gained the two array fields.
- `mtds/rules/replacements.rs`: per-source dedupe is now per
  (source, change); see Heads-up.
- `Event` trait gained `entering_counters` / `with_entering_counters`
  (default empty/`None`; only `MoveToZone` overrides).
- `r601_2h_pay.rs` also skips payment while a Phyrexian announcement is
  being taken down, and convoke clearing a color now zeroes that color's
  plain Phyrexian count.

### Heads-up for other branches

- Two different `Modify`/`Instead` changes from the same source now both
  reach the 616 pipeline in turn (616.1f). Identical source+change pairs
  still collapse to one (702.64c absorb note in the 614 file).
- Compleated always applies after other enters-with replacements; the
  616.1 order choice against them is not asked (recorded in the 614
  file's Notes and the keyword's).
- The 601.2b announcement is taken at payment as a count, not per symbol
  before 601.2g (recorded in `r119_4_r119_8_pay_life.rs` # Notes);
  activated abilities with Phyrexian costs are not covered there.
- 118.7e's choice of half for a hybrid Phyrexian symbol under cost
  reduction is not modelled (recorded on `Cost::reduced_by`).
