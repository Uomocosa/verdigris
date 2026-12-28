# "Distinct requirements" is written three times

Seen: 2026-12-25, advisor report 3 (Refactor 1), recorded by the m3fix job
Where: crates/rule-engine/__comprehensive_rules__/r601_2c_targets.rs:291 (`distinct_requirements`); crates/rule-engine/__comprehensive_rules__/r608_2_r608_2c_resolve.rs:842; crates/rule-engine/__comprehensive_rules__/r608_2b_illegal_targets.rs:145
Why: the same deduplicate-by-equality loop over `fused_target_requirements` is written in casting (`r601_2c`) and in both resolution readers (`r608_2`, `r608_2b`). They have already drifted in effect: casting counts distinct requirements while resolution counts one per instruction, which is the ignored known-bug test `same_target_in_two_instructions_then_a_land_pumps_and_destroys_the_land` (608.2c).

Before: three hand loops building a `Vec<effects::Target>` with `contains` checks.
After: one `distinct_requirements` beside `fused_target_requirements` (crates/vocabulary/src/terms/fused_target_requirements.rs), used by all three, also fixing that known bug.
