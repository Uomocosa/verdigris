# The ~40-line PendingFreeCast test setup is the same in two test_usage tests

Seen: 2026-12-29, c6 advisor2 review (Refactor 4), confirmed in this job
Where: `crates/rule-engine/mtds/pending_free_cast/prohibited_reasons.rs` (test_usage, from line 88) and `crates/rule-engine/mtds/pending_free_cast/move_to_stack.rs` (test_usage, from line 87)
Why: both tests build the same `PendingFreeCast` and `FreeCast` values by hand (stack zone lookup, definition/owner query, madness alternative cost) to call one function each. A change to either struct's fields edits both setups, and the setups are longer than the assertions they serve.

Before: the same hand-built `PendingFreeCast`/`FreeCast` setup copied in both `test_usage` tests.
After: one test helper (in `testing/` or beside the type) that builds the pending cast and the free cast for a card, used by both tests.
