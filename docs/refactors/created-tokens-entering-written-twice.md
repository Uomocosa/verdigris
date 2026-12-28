# Putting a created token onto the battlefield is written in both r701_7a and r608_2

Seen: 2026-12-25, advisor report 1 (Refactor, last bullet, second half)
Where: crates/rule-engine/__comprehensive_rules__/r701_7a_create_tokens.rs:22-56; crates/rule-engine/__comprehensive_rules__/r608_2_r608_2c_resolve.rs:373 (`enter_created_tokens`, the `MoveToZone` write at :402-413)
Why: the same loop — skip a token already in a zone, find its owner and battlefield, write the `MoveToZone` attempt with `cause: events::Create::ID`, remove `EnteringTapped` — exists twice. A change to how a created token enters (counters, tapped, face) must be made in both, and the copies can drift.

Before: `entering.write(Attempt(events::MoveToZone { exiled_by: None, object: request.token, to: battlefield, from: None, cause: events::Create::ID, counters: Vec::new(), is_entering_tapped, enters_face: None, then: None }));` in r701_7a, and the same block in `enter_created_tokens`.
After: one helper writes the entering move for a created token, used by both; r701_7a still writes its `Did<Create>`.
