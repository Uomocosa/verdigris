## 2026-12-29 (benchmark: the engine's tests use 28 % less CPU)

### Agreed with the user

- Tests stay in the same file as the code.
- The `bevy_ecs` build setting is measured, not applied: the user decides later.

### Changed

- `perf(rule-engine)`: `Rules::functioning_static_changes` builds the list of static changes that function now once; `ModificationsCache` reuses it for every entity.
  `compile_rules` and `build_all_program` use the cache.
- `perf(rule-engine)`: `holder_changes`, `performs` and `waiver_rules` share one cache per call.
- `perf(frogmyr)`: `stratify` stops when no level changes any more.
- `docs/benchmark.md`: new, results and ideas left. `docs/refactors/two-systems-per-event-type.md`: new.

### Touched outside the home area

- None.

### Heads-up for other branches

- `Rules::mods(entity)` still exists. Code that asks about several entities in one system uses `ModificationsCache::of(entity)`.
- `Solver::waiver_rules` and `Solver::registry_rules` take a `&ModificationsCache` instead of `&Rules`; `Solver::build_all_program` takes one as well.
