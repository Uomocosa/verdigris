# `FollowUp` has more fields than it needs

Seen: 2026-12-28, advisor review of the follow-up refactor (report-advisor1.md, Refactor 2)
Where: crates/rule-engine/src/rules/follow_up.rs:17 (`battlefield_target`), :18 (`is_agreed`), :19 (`replaces_controller_only_if_placeholder`); crates/rule-engine/mtds/follow_up/context.rs:17 (the `if` on that field); single users at crates/rule-engine/__comprehensive_rules__/r608_2d_choose_on_resolution.rs:164 and :235 (`replaces_controller_only_if_placeholder: true`, read at :156), crates/rule-engine/__comprehensive_rules__/r701_13a_exile_from_top.rs:168 (`battlefield_target`), crates/rule-engine/__comprehensive_rules__/r701_20a_reveal_top.rs:137 (`is_agreed: true`); most call sites spell out `None`/`false`, e.g. crates/rule-engine/src/stack/__bevy_systems__/put_rest_after_cast.rs:86
Why: a shared type carrying a flag per caller: `replaces_controller_only_if_placeholder` serves only r608_2d, and `battlefield_target`/`is_agreed` have one user each, so the other call sites pay for fields they never set.

Before: eight-field struct literal at every call site, controller replacement decided by a bool field in `context.rs:17`.
After: r608_2d works out the controller itself and passes it (field and `if` gone); a constructor taking the four common values (`source`, `player`, `cause`, `created`) plus setters for `pair`/`battlefield_target`/`is_agreed` shortens the rest.
