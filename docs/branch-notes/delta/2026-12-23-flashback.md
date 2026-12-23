## 2026-12-23 (flashback: cast-from and stack-exile read like the preview)

### Agreed with the user

- Plan "Batch 2", item 8 (J6 in `plan-b2.md`): flashback reads like the preview, and the files that repeat its two shapes use the same words. Behaviour is kept; no new test.
- Brief decision: the preview's `THIS.may_be_cast_from(GRAVEYARD)` did not exist, so it is built as a new vocabulary piece on top of the existing `Allow` on `NOT_IN_HAND`.

### Changed

- `crates/vocabulary/src/logic/may_cast_from.rs` (new): `MayCastFrom`, the graveyard-cast permission. `.if_(condition)` adds a condition; used as is it is the plain permission. Has `test_usage`.
- `crates/vocabulary/src/logic/mod.rs`: `pub mod may_cast_from;` and `pub use may_cast_from::MayCastFrom;`.
- `crates/vocabulary/src/terms/this.rs`: `THIS.may_be_cast_from(zone: OwnedZoneName) -> MayCastFrom` (const fn).
- `keywords/r702_34a_flashback.rs`, `r702_133a_jump_start.rs`: permission becomes `THIS.may_be_cast_from(GRAVEYARD).if_(SPELL is instant | sorcery)`; the stack exile becomes `if_(THIS).would(leave(STACK) & !put_into(EXILE)).when(cost(ID).was_paid()).instead(exile(THIS))`.
- `keywords/r702_180a_harmonize.rs`: permission plus the same exile replacement. Unused `events` import removed.
- `keywords/r702_127a_aftermath.rs`: permission plus the exile replacement, keeping its own `CastFromZone(Graveyard)` condition.
- `keywords/r702_138a_escape.rs`, `r702_146a_disturb.rs`, `r702_81a_retrace.rs`: permission only. Disturb and retrace lose their unused `events` import.
- `keywords/r702_187a_r702_187b_mayhem.rs`: permission `.if_(discarded_this_turn())`.
- Not converted: foretell, plot, warp (their permission predicate already contains the exile zone check; see the details file).

### Touched outside the home area

- `crates/vocabulary/` is shared (see its CLAUDE.md). All edits there are additive: one new file, one new `This` method, one new export. No existing type changed.

### Heads-up for other branches

- New API: `THIS.may_be_cast_from(zone)` and `MayCastFrom::if_`. Use them for any "may cast from [graveyard]" permission.
