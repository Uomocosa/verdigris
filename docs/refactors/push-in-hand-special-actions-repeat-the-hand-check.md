# The in-hand special-action push lists repeat the hand check

Seen: 2026-12-29, c6 special job (`report-special.md`), while changing their keyword test to `special_action_for`
Where: `crates/rule-engine/mtds/solver/push_suspend_actions.rs`, `push_foretell_actions.rs`, `push_plot_actions.rs`
Why: the hand-zone lookup, entity loop and legality push are copied three times; only the keyword id, the legality fn and the action variant differ, so a change to how in-hand cards are listed edits three files

Before: three near-identical `push_*_actions` bodies, each with its own hand lookup and loop
After: one shared `Solver` helper parameterised by keyword id, legality fn and action constructor; companion stays separate (it reads the revealed-companion designation, not a hand)
