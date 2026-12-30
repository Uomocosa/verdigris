## 2026-12-30 (c6-cleanup round 2: each special-action keyword is one line, without a fallback)

### Agreed with the user

- Round 2 of `c6/brief-cleanup.md` (review of `45f20243`): in
  `crates/rule-engine/mtds/solver/special_actions.rs` every keyword was written twice
  (the keyword array and the `match`), and the `_ => Suspend` arm would silently list a
  future keyword as Suspend. Wanted: one line per keyword holding its id, its `Action`
  variant and its legality function together, no `match` on the keyword, no fallback arm,
  same actions in the same order.

### Changed

- `mtds/solver/special_actions.rs`: the array of keyword ids and the `match *keyword`
  are gone. One `[Special; 3]` table carries
  `(KeywordId, fn(Entity) -> Action, legality fn pointer)` per keyword (plot, foretell,
  suspend, in that order); the loop calls `action(card)` and
  `legality(&answers.rules, card, viewer)`. The fn-pointer types are named by a
  function-local `type Special` alias (the `for<'a, 'b, 'c>` legality pointer needs the
  higher-ranked form so the three distinct fn items coerce to one type). The table lines
  exceed the 100-column width, so the `let` carries `#[rustfmt::skip]` (the pattern used
  for one-liner blocks elsewhere in `mtds/solver/`).

### Touched outside the home area

- None. One file.

### Heads-up for other branches

- None. Behaviour-preserving: same actions, same order, same legality calls gainable by
  adding one table line instead of an array entry plus a `match` arm.
