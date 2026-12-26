# The cast-form lookup is copied from `characteristics` into `continuous_abilities`

Seen: 2026-12-27, kr4 milestone review (report-advisor, Refactor 2), recorded by the b10fix job
Where: crates/rule-engine/mtds/rules/characteristics.rs:14-42; crates/rule-engine/mtds/rules/continuous_abilities.rs (the `is_split` branch after b10fix, formerly the whole form lookup at :25-57)
Why: both readers work out an entity's cast form the same way — `Prototyped`, then `Bestowed`, then `SplitCast`, then the announced form on the stack, else `Normal` (`characteristics`) or `Normal` (`continuous_abilities`). Adding a form (a new component marking how a card was cast) must be added in both places, and a miss makes continuous abilities read a different form than characteristics.

Before: the `Prototyped`/`Bestowed`/`SplitCast`/`announced_form` chain written out in both files.
After: one `form_of(entity)` question on `Rules` (or `answers.form_of(entity) -> CastForm`) used by both; `continuous_abilities` calls it only for split cards, as b10fix left it.
