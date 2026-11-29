# crates/vocabulary

Shared: no branch owns it (see `docs/WORKFLOW.md`). The bottom data layer: MTG vocabulary
types with no game orchestration.

- Every branch builds on it, so keep changes small and additive, and list each one in your
  report.
- Nothing here may depend on the rule engine, the parser or the UI.
