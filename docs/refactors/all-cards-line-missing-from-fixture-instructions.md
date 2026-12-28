# The ALL_CARDS registration line is missing from the fixture instructions

Seen: 2026-12-28, kw8 advisor review 2 (`report-advisor2.md`, Refactor); it failed both kw8 test jobs (`docs/branch-notes/delta/2026-12-28-kw8-test1.md:22`, `docs/branch-notes/delta/2026-12-28-kw8-test2.md:14`)
Where: `.opencode/skills/verdigris-testing/SKILL.md:121` (the fixtures paragraph in §3 says only where a missing card's fixture goes); `crates/rule-engine/src/testing/cards/mod.rs` (module declaration and `pub use`) and `crates/rule-engine/src/testing/cards/all_cards.rs` (`ALL_CARDS`) are the three registration points a new fixture needs
Why: a fixture exported in `mod.rs` but missing from `ALL_CARDS` compiles and passes its own tests, and is only caught later by the milestone test job's count check — twice in kw8 alone.

Before: "A missing card gets a new fixture in `crates/rule-engine/src/testing/cards/`" with no mention of `ALL_CARDS`.
After: that sentence also names all three registration points (module, `pub use`, and the `ALL_CARDS` line), so a new fixture is complete in one pass.
