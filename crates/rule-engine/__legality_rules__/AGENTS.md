# crates/rule-engine/__legality_rules__

Owned by branch `verdigris-datalog`, together with `src/legality/` and
`__methods__/datalog_legality/` (see `docs/WORKFLOW.md`). No other branch writes here.

- One CR rule per file, `r<num>_<slug>.rs`; its `pub fn <stem>() -> Vec<frogmyr::Rule>` is
  built with `frogmyr::rules![...]`.
- Answers "may this player do this, and if not, why?". Ordering (stack, replacement
  effects, triggers, layers) stays in the rule engine.
- Before fixing a bug, look for `#[ignore = "legality bug: ..."]` tests other branches left
  in `__rules__/`; un-ignoring them is the proof of the fix.
