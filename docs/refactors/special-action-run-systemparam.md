# `run_special_action` takes a fourteen-lifetime run struct

Seen: 2026-12-29, c6 advisor milestone 1 review (`report-advisor1.md`, Refactor 1)
Where: `crates/rule-engine/mtds/cost_payment/run_special_action.rs:13`, `crates/rule-engine/src/stack/__basic__/structs.rs:109` (`SpecialActionRun`)
Why: `run_special_action` is better than four copies (the 116.2 special-action steps are written once, each rule file shows its differences), but every caller names `SpecialActionRun` with fourteen lifetimes plus the event type to pass its query sets in. Deriving `SystemParam` for the run struct would let each rule take one parameter and leave the struct with two lifetimes.

Before: `run: &mut stack::SpecialActionRun<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, E>`
After: derive `SystemParam` for `SpecialActionRun`; each special-action rule takes it as a single parameter.
