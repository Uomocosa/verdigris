# crates/parser

Owned by branch `verdigris-parser` (see `docs/WORKFLOW.md`).

- Turns Oracle text into `CardDefinition`s. The output must read like the printed card
  (AGENTS.md "Verdigris rules" 2): the parser produces the card-text syntax; it never
  rewrites it into engine terms.
- `CardDefinition` and the types it is built from are read by the rule engine. Change them
  only at a lock; until then, report the change you need.
