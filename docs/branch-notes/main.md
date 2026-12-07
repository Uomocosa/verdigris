# main

## 2026-12-07

### Agreed with the user

- Z6-1 of the Z6 plan: `Change::Modify { holder, when, modification }` with `terms::EnteringModification` (not `MoveModification`); `EntersTapped` and `EntersWithCounters(CounterAmount)` now, no `EntersUnder` yet.

### Changed

- (pending commit) `feat(vocabulary): a Modify change for entering replacements`
- `terms/entering_modification.rs` (new): `EnteringModification`, the 614.1c/d modification a replacement applies to an entering event.
- `terms/replacement_outcome.rs` (new): `ReplacementOutcome::{Replaced(Then), Modified(EnteringModification)}`, re-exported as `rules::ReplacementOutcome` next to `rules::ReplacementInstance`.
- `terms/change.rs`: `Change::Modify` after `Instead`; `logic/event.rs`: `Event::modified` defaults to `None` (MoveToZone overrides it in Z6-3/4).
- `mtds/rules/replacements.rs`: one shared filter/eval/resolve/source path for `Instead` and `Modify`; returns `(ReplacementInstance, ReplacementOutcome)`.
- `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: `Replaced` is today's path; `Modified` asks `event.modified`, logs at `verdigris::614.1c` trace, and re-announces `ReplacedAttempt` with the applied set (614.5, 616.1f).
- `PendingReplacement.options` and `actions::ReplacementChoice.options` carry `ReplacementOutcome`; both `holder_changes` treat `Modify` like `Instead`; `keyword_rule_change::to_datalog` reports `Modify` as untranslatable.

### Touched outside the home area

- `crates/vocabulary/src/terms/{change,entering_modification,replacement_outcome}.rs`, `crates/vocabulary/src/logic/event.rs`, `crates/vocabulary/src/prelude.rs`, `crates/vocabulary/mtds/keyword_rule_change/to_datalog.rs`.
- `.opencode/skills/verdigris-rules-style/references/CHANGEABLE_RULES.md` (the `Change` list gains `Modify`).

### Heads-up for other branches

- `Rules::replacements`, `PendingReplacement.options` and `ReplacementChoice.options` now hold `rules::ReplacementOutcome` instead of `rules::Then`; match `Replaced(then)` for the old behaviour.
- `Event::modified` is a new default method; an event that can be modified overrides it.

## 2026-12-07 (Z6-1 follow-up)

### Agreed with the user

- An inapplicable entering modification must not drop the event: CR 616.1f repeats the process "taking into account only replacement or prevention effects that would now be applicable".

### Changed

- (pending commit) `fix(rule-engine): an inapplicable entering modification keeps the event (616.1f)`
- `__rules__/r614_1a_r614_5_r616_1_replacement_effects.rs`: `apply_outcome` pushes the `Modify` instance into `applied` and re-announces the unchanged event as `ReplacedAttempt` when `Event::modified` returns `None`, so the same instance is not offered again (614.5) and the event still happens (616.1f). The 616.1f note lives in the system's doc comment (VRDG007 forbids other comments).

### Touched outside the home area

- None (rule-engine only).

### Heads-up for other branches

- None.

## 2026-12-07 (Z6-2a)

### Agreed with the user

- `MoveToZone.from` is `Option<Entity>` (400.7): `None` means 111.1 / 103.6a created the object there, so there is no prior zone and no sentinel entity.

### Changed

- (pending commit) `refactor(vocabulary): a move may have no prior zone (400.7)`
- `crates/vocabulary/src/events/move_to_zone.rs`: `from: Option<Entity>`; `arg(FROM)` is `None` when there is no prior zone.
- `crates/event-derive/src/lib.rs`: an `Option<Entity>` `#[arg]` reads as `self.field.map(ArgValue::from)` with `ArgKind::Entity`; the `Vec<Entity>` arm shares the new `require_entity_argument` check.
- Every `MoveToZone` producer wraps its zone in `Some(..)` (10 construction sites); nobody writes `None` yet (tokens / begin-the-game come in Z6-2b).
- `__rules__/r400_6_move_to_zone.rs`: the 400.7 "from changed" guard applies only when `from` is `Some`.
- `__rules__/r603_6c_r700_4_leaves_the_battlefield.rs`: only a `Some(from)` in a battlefield zone is a leave.
- `__legality_rules__/event_args_tests.rs`: `move_to_zone_args_are_bound` asserts `Some(Entity)` for `Some(zone)` and `None` for `from: None`.

### Touched outside the home area

- `crates/vocabulary/src/events/move_to_zone.rs` (shared crate), `crates/event-derive/src/lib.rs`, `crates/rule-engine/__legality_rules__/event_args_tests.rs` (legality path).
- `MoveToZone.from` is a type other crates read: any reader matching on it must handle `Some(..)`.

### Heads-up for other branches

- `MoveToZone.from` is now `Option<Entity>`: wrap producers in `Some(..)` and match `Some(from)` in readers. `record_did` already writes no WAS Zone for `None`, and `DIE` / `LEAVE_THE_BATTLEFIELD` are false for `None` through `eval_in_zone`.
