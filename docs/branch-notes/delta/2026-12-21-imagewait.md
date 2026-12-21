## 2026-12-21 (imagewait: card image tests wait for the worker event)

### Agreed with the user

- Orchestrator brief `brief-imagewait.md` (tests only, no MTG rule): wait for the worker's
  own event instead of polling ~100 x 10 ms, so the tests pass on a starved machine.
  No production code changes, no assert weakened or removed.

### Changed

- `crates/ui/mtds/card_image_worker/start.rs` tests: `test_usage` and
  `rate_limit_retry_is_capped_at_60_seconds` now await the two `ImageReady` messages
  (files are written before `notify` at `start.rs:47-60`) before reading files;
  `spaces_requests_by_at_least_100ms` (404, no ready message) awaits a channel its
  own sleep-recorder closure sends on after recording.
- `crates/ui/mtds/card_image_cache/from_worker_parts.rs` test: thread-wait poll
  deadline 5 s -> 60 s (no channel reaches it; same long-deadline fallback).
- Proof: with a temporary 2 s sleep in both success sources the old polls failed
  (`test_usage` NotFound at `start.rs:139`, `normal.exists()` at `:221`) and the new
  waits passed (2.007 s / 4.008 s); the sleep was then removed.

### Touched outside the home area

- `crates/ui/mtds/card_image_cache/from_worker_parts.rs` (deadline only, see above).
  Checked the other `for _ in 0..100` loops in `crates/ui` (`engine_host.rs`,
  `testing/__app__/engine_for_preview.rs`): synchronous game ticks on the same
  thread, not waits for a worker thread, so left alone.

### Heads-up for other branches

- None. Test-only change; no API or behaviour change.
