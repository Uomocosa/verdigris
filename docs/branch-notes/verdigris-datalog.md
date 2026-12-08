# verdigris-datalog

## 2026-12-08

### Agreed with the user
- Every definition is a named `pub const` in `definitions/` with a `DefinitionId` citing the rule that first defines it; a definition used by one ability still gets a name (RATIONALE #15, decided 2026-12-08).

### Changed
- `refactor(vocabulary): name the last-time-counter-removed definition` (this commit; hash in the J1 report): moved the inline `RemoveCounters` condition out of `keywords/r702_63a_vanishing.rs` into `definitions/last_time_counter_removed.rs` as `LAST_TIME_COUNTER_REMOVED`, registered/re-exported it, and recorded RATIONALE #15 plus the SMELLS entry. No test added (refactor); gate green.

### Touched outside the home area
- `crates/vocabulary/src/definitions/`, `crates/vocabulary/src/lib.rs`, `crates/vocabulary/src/keywords/r702_63a_vanishing.rs`, `.opencode/skills/verdigris-style/references/{RATIONALE,SMELLS}.md` — shared vocabulary/style, outside the datalog home area.
- Public API: new `vocabulary::LAST_TIME_COUNTER_REMOVED` and `DefinitionId("702.63a/last-time-counter-removed")`.
- Proposal outside scope (not edited): list the const in `DEFINITIONS` (`crates/vocabulary/src/constants.rs:145-168`); `mtds/rule_registry/engine.rs:19-20` builds the registry ids from that list, while `mtds/rules/eval_defines.rs:12-19` resolves the default straight from the `DefinitionRef`, so today's behaviour is unchanged without it.

### Heads-up for other branches
- Suspend (702.62a) can reuse this definition when implemented; the default currently matches vanishing's permanent case.
- A future `counts_as`/rule change targeting this definition needs it added to `DEFINITIONS` first.
