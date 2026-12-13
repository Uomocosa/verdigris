# verdigris-datalog

## 2026-12-13

### Agreed with the user
- Job P7-3a: `{C}` is its own cost component, payable only with colorless mana
  (107.4c), instead of folding into generic (107.4b). Generic still pays with any
  mana; a colorless reduction spilling into generic (118.7d) is P7-3, not this job.

### Changed
- `feat(vocabulary): {C} is a colorless cost component` (this commit; hash in
  `report-P7-3a.md`): `Cost.colorless: u8`, `Cost::plus(Colorless)`, `cost!` `C` arm,
  `mana_value`, `printed_symbols` (Generic first, then Colorless per pip), `times`,
  and `ManaPool::pay` paying the colorless component first from `pool.colorless`.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test`
  (2123 passed, 35 skipped).

### Touched outside the home area
- `crates/vocabulary/src/card_text/macros.rs` — the `cost!` macro's `C` arm
  (one line): `cost![C]` must build the colorless component or the asserts cannot
  pass; the archived proposal (`docs/branch-notes/archive/2026-12-07.md:239`) named
  this arm. `vocabulary::logic::Cost` gained a field every crate reads; no other
  crate's code changed (all other `Cost { .. }` literals use `..Default`).

### Heads-up for other branches
- Parser: `parsed_cost` already routes `{C}` through `Cost::plus`
  (`crates/parser/mtds/oracle_card/parsed_cost.rs:38`), so parsed Eldrazi costs
  now carry `colorless` instead of `generic` — no parser change needed, and
  parsed == `cost![C]` again.
- UI: `printed_symbols` now returns `ManaSymbol::Colorless` pips (after the
  colored pips); the icon code already handled `Colorless`.
- `Cost` exhaustive literals must add `colorless` or use `..`; mana value counts
  `{C}` as 1 (202.3).

## 2026-12-13

### Agreed with the user
- Job P7-2: Datalog says WHICH cost changes apply to a spell and how many times
  (`cost_change(Spell, Source, Ordinal, Times)`), no arithmetic, no order; the
  `Cost` itself stays in Rust, read by ordinal through one shared helper.
  Helper lives in the rule engine (`DatalogLegality::ordered_cost_changes`,
  `pub(crate)`), beside `ordered_activated_abilities`, not in vocabulary:
  the only present and planned readers are rule-engine code in this crate.

### Changed
- `feat(rule-engine): datalog says which cost changes apply to a spell` (this
  commit; hash in `report-P7-2.md`): `cost_change` relation;
  `DatalogLegality::cost_changes(answers, spell) -> Vec<(source, ordinal, times)>`
  (atomic shell + `mtds/datalog_legality/cost_changes.rs`), compiler
  `compile_card_cost_changes` (continuous statics need `in_zone(src,
  "Battlefield", _)` per 113.6, the spell's own keyword needs `on_stack(spell)`
  per 702.41a), and `cost_change_count_branches` (per-count DNF atoms with
  `Eq`-to-ground substitution and counted-var renaming). Test cards Thalia,
  Guardian of Thraben, Frogmite and Ornithopter. Affinity with zero artifacts
  yields no row (frogmyr `Count` has no zero-match row), pinned by test.
  Gate green: `just fmt`, `just clippy`, `just lint`, `just test`.

### Touched outside the home area
- `crates/rule-engine/src/testing/` fixtures (+ the `mod.rs` export lists and
  `ALL_CARDS`): three real test cards. No vocabulary change: the ordinal
  helper is rule-engine `pub(crate)`, so no shared type changed and no other
  crate reads a new item.

### Heads-up for other branches
- P7-4 (payment wiring, another branch's job next): read each answer's
  `Change` back through `ordered_cost_changes(definition)[ordinal]`;
  a `TranslationError` from `cost_changes` is the fallback signal, nothing
  is silently dropped. A zero `per` count is absent, not a zero row.
- Frogmite's fixture filter spells `permanent()` out
  (`permanent() & artifact() & controlled_by(YOU)`) because today's
  `card_text::artifact()` is a bare card-type filter (109.2) and the spell
  itself would otherwise count as an artifact its caster controls.
  P7-5's `affinity_for(artifact())` should fold permanent + control in.
