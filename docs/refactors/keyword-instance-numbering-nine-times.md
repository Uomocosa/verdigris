# Numbering keyword instances is the same loop in nine files

Seen: 2026-12-25, advisor report 3 (Refactor 2), recorded by the m3fix job
Where: crates/rule-engine/mtds/characteristics/with_keyword_abilities.rs:8, crates/rule-engine/mtds/rules/continuous_abilities.rs:27, crates/rule-engine/mtds/rules/additional_cast_costs.rs:33, crates/rule-engine/mtds/rules/mods.rs:17, crates/rule-engine/mtds/rules/alternative_cast_costs.rs:41; crates/vocabulary/mtds/card_definition/additional_cast_costs.rs:6, crates/vocabulary/mtds/card_definition/keyword_continuous_abilities.rs:5, crates/vocabulary/mtds/card_definition/alternative_cast_costs_from.rs:9, crates/vocabulary/mtds/card_definition/ordered_activated_abilities.rs:9
Why: each file keeps a `HashMap<KeywordId, u32>` and stamps instances 0, 1, 2… in printed order. They must all agree, or a cost is paid for one instance and read back for another.

Before: nine copies of `let instance = instances.entry(keyword.id).or_insert(0); let current = *instance; *instance = current.saturating_add(1);`.
After: one helper that yields `(keyword, instance)` pairs in order, used by all nine.
