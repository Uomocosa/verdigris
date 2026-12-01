# verdigris-rule-engine

## 2026-12-01 · lele.toml restructure, vocabulary move

- lele.toml is now a workspace file plus one `crates/<c>/lele.toml` per crate (paths crate-relative).
  Merging this branch moves the whole repo to that layout; other clones' old single `lele.toml`
  conflicts are resolved by taking this branch's files.
- verdigris-datalog: drop the `methods_layout` exemption for `vocabulary/__methods__/mod.rs` when
  resolving (datalog already removed it).
- `crates/vocabulary`: `__events__/` → `src/events/`, `__keywords__/` → `src/keywords/` (renames;
  datalog's event edits carry over by rename detection). More vocabulary moves follow on this branch.
- **AFTER THIS MERGE:** once no clone has a `[lele…]` single-file config, run lele-lint job J9
  (drop legacy config parsing): `lele-rust-linter/.local-run/orchestrator/2026-12-01-lele-toml-workspace/`.
