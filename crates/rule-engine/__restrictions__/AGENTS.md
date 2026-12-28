# crates/rule-engine/__restrictions__

CR restrictions as values, read by both the Datalog and the Rust interpreter.
Owned by branch `verdigris-datalog`, together with `src/rule_interpreters/datalog/` and
`mtds/solver/` (see `docs/WORKFLOW.md`). No other branch writes here.

- One CR rule per file, `r<num>_<slug>.rs`; its `pub fn <stem>() -> Vec<rules::Restriction>`
  states the event's legality as `Restriction` values with `Condition` syntax (the same
  ids/conditions as the vocabulary copy, which stays until the trait is deleted). The old
  hand-written `frogmyr::rules![...]` body lives in a file-level `#[cfg(test)] pub fn
  expected()`, proved equivalent to the translation by a test in the file's own test module.
- Answers "may this player do this, and if not, why?". Ordering (stack, replacement
  effects, triggers, layers) stays in the rule engine.
- Before fixing a bug, look for `#[ignore = "known bug: legality, ..."]` tests other branches left
  in `__comprehensive_rules__/`; un-ignoring them is the proof of the fix.
