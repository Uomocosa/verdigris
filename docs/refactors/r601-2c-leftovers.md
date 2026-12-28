# Leftovers in r601_2c and keyword/alternative_cost

Seen: 2026-12-25, advisor report 3 (Refactor 5), recorded by the m3fix job
Where: crates/rule-engine/__comprehensive_rules__/r601_2c_targets.rs:63 (unused `_definition` parameter of `alternative_cast_costs`); crates/rule-engine/__comprehensive_rules__/r601_2c_targets.rs:1737 and :2392 (`let form_id = paid_alternative;`); crates/vocabulary/mtds/keyword/alternative_cost.rs:8 (the plot and foretell branches)
Why: the `_definition` parameter is never read, `form_id` is a second name for `paid_alternative` used once, and no keyword stores `PlotAbility`/`ForetellAbility` params for `alternative_cost` to reach now, so those two branches are dead weight a reader must check.

Before: `fn alternative_cast_costs(…, _definition: &CardDefinition, …)`, `let form_id = paid_alternative; let form = form_for_cast(…, form_id);`, and `.or_else(|| keyword.params::<PlotAbility>()…)` / `ForetellAbility` arms.
After: the parameter and the alias deleted; the plot and foretell arms deleted until a keyword reaches them.
