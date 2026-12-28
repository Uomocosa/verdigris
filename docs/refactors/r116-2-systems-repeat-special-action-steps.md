# The four 116.2 special-action systems repeat the same steps, and the push lists decode by keyword beside `special_actions()`

Seen: 2026-12-28, kw8 milestone review (`report-advisor1.md`, "Refactor"), while fixing which keyword's special action a rule runs
Where: `crates/rule-engine/__comprehensive_rules__/r116_2f_suspend_special_action.rs`, `r116_2g_companion_special_action.rs`, `r116_2h_foretell_special_action.rs`, `r116_2k_plot_special_action.rs`; `crates/rule-engine/mtds/solver/push_suspend_actions.rs:27`, `push_companion_actions.rs:29`, `push_foretell_actions.rs:27`, `push_plot_actions.rs:27`
Why: each 116.2 system repeats legality, plan, pay, `Did`, move in the same order, so a change to that sequence edits four files; and each `push_*_actions` still decides "does this card have the keyword" through its own decoder (`suspend_abilities()`, `companion_abilities()`, `foretell_abilities()`, `plot_abilities()`), beside the keyword-id lookup `special_action_for` now gives the legality and the runner

Before: four near-identical systems; `!definition.plot_abilities().is_empty()` (and its three siblings) as the keyword test in each push list
After: one shared runner parameterised by the rule's event, rejection and keyword id (each 116.2 file keeps only its `Did`/`Rejected`); each push list asks `definition.special_action_for(<keyword id>).is_some()` instead of its decoder
