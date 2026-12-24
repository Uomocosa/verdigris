# Two ways to write a damage hook: toxic uses the old one

Seen: 2026-12-23, review of milestone m1 (report-review-m1.md, Refactor 4)
Where: crates/vocabulary/src/keywords/r702_164a_toxic.rs:25-28 (old form); crates/vocabulary/src/keywords/r702_15b_lifelink.rs:25 (closure form); .opencode/skills/verdigris-vocabulary/SKILL.md:103 and :208 (teach the old form)
Why: the same damage hook is written two ways. Lifelink and `TypedTrigger::also` use the closure form; toxic and the skill still show the `Effect` form, so a new card copies the old one.

Before: `THIS.whenever(deals_damage().provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player()))).also((n * POISON).on(recipient()))`
After: toxic written with the closure `.also(|damage| ..)` as lifelink does (check what `DamageRoles` offers for the recipient first); the two skill examples updated to that form and the old one dropped.
