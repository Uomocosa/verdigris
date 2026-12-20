# crates/rule-engine

Owned by branch `verdigris-rule-engine`, except the legality paths, which belong to
`verdigris-datalog` (see `docs/WORKFLOW.md`):
`__restrictions__/` (CR restrictions as values, read by both the Datalog and the Rust interpreter), `src/rule_interpreters/datalog/`, `mtds/solver/`.

- Rule systems live in `__rules__/`, one file per CR rule (AGENTS.md "Verdigris rules").
- A legality bug found here is not fixed here: write the failing `MockGame` test in
  `__rules__/` with `#[ignore = "known bug: legality, <what is wrong>; expected: <CR rule>; fix: <proposal>"]`
  and list it in your report.
