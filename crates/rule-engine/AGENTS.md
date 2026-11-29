# crates/rule-engine

Owned by branch `verdigris-rule-engine`, except the legality paths, which belong to
`verdigris-datalog` (see `docs/WORKFLOW.md`):
`__legality_rules__/`, `src/legality/`, `__methods__/datalog_legality/`.

- Rule systems live in `__rules__/`, one file per CR rule (AGENTS.md "Verdigris rules").
- A legality bug found here is not fixed here: write the failing `MockGame` test in
  `__rules__/` with `#[ignore = "legality bug: <CR rule>, owned by verdigris-datalog"]`
  and list it in your report.
