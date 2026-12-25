# alternative_cast_costs and additional_cast_costs collect the spell's keywords twice

Seen: 2026-12-25, advisor report 3 (Refactor 3), recorded by the m3fix job
Where: crates/rule-engine/mtds/rules/alternative_cast_costs.rs:13 and crates/rule-engine/mtds/rules/additional_cast_costs.rs:13 (the printed-or-layered keywords plus `granted_keywords`, about 20 lines each)
Why: both files start with the same collection — layered characteristics if an effect applies, else the printed keywords, with granted keywords merged in. A fix to one copy (ordering, deduplication) must be made in the other by hand.

Before: the same 20-line keyword collection at the top of both files.
After: one `cast_keywords(spell)` on `Rules`, used by both.
