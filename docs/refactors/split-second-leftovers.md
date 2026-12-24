# Two constants left from the first split-second version

Seen: 2026-12-23, review of milestone m2 (report-review-m2.md, Refactor 3)
Where: crates/vocabulary/src/datalog/constants.rs:10 (`ON_STACK`), crates/vocabulary/src/keywords/r702_61a_split_second.rs:34 (`SPLIT_SECOND`)
Why: neither has a user in crates (grep the name). The engine's own `ON_STACK` in rule-engine/src/rule_interpreters/datalog/solver.rs:973 is a different item.

Before: `pub const ON_STACK: frogmyr::Rel = frogmyr::Rel("on_stack");` and `pub const SPLIT_SECOND: logic::RestrictionId = logic::RestrictionId::rule("702.61a/split-second");`
After: delete both.
