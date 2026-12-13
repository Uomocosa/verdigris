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
