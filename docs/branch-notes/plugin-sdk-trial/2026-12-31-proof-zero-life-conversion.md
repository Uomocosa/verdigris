## 2026-12-31 (proof: convert 704.5a with only the guide)

### Agreed with the user
- Convert 704.5a ("If a player has 0 or less life, that player loses the game.", CR 704.5a) to `plugins/magic/rules` running natively and from WASM; step 4 of the convert skill (show the user) is done in the job report. The rule body already reads as it should and stays as it is; behaviour-preserving, no test weakened.

### Changed
- `feat: losing at zero life lives in plugins/magic/rules`: new `plugins/magic/rules/__comprehensive_rules__/r704_5a_zero_life.rs` (same body, `use magic_engine::prelude::*;`, `#[must_use]`), declared in that folder's `mod.rs`; old `crates/rule-engine/__comprehensive_rules__/r704_5a_zero_life.rs` and its `pub mod` line deleted (it used no helpers of its own). Registration in `crates/rule-engine/mtds/rules_plugin/add_state_based_systems.rs` now names `magic_rules::comprehensive_rules::r704_5a_zero_life::r704_5a_zero_life` with the same `game_rule(...)` wrapper, cause strings (`704.5a/zero-life`, `704.5a`) and `Rule("704.5a")` set. `"704.5a"` line added to `wasm_rules!` in `plugins/magic/rules-wasm/src/lib.rs`. The two existing tests moved unchanged apart from imports; a third, `bolt_to_zero_life_loses_the_game_from_wasm`, repeats the bolt scenario through the built guest.
- The convert skill (`.opencode/skills/verdigris-convert-rule/SKILL.md` and `references/order.md`) corrected for the gaps this job hit: see the report.

### Touched outside the home area
- `.opencode/skills/verdigris-convert-rule/SKILL.md` and `references/order.md`: stale paths to the old file, the converted-rules count (six to seven) and table, and the gaps named in the report. No type another crate reads changed.

### Heads-up for other branches
- 704.5a is the seventh converted rule; counts in the skill that said "six" converted rules are updated there. The engine-side fixture test `a_wasm_zero_life_rule_loses_the_game_at_zero_life` (fixture guest, by CR id) is untouched and unaffected.
