# Undaunted builds its cost change by hand

Seen: 2026-12-23, review of milestone m1 (report-review-m1.md, Refactor 5)
Where: crates/vocabulary/src/keywords/r702_125a_undaunted.rs:9-25; affinity already uses the short form at crates/vocabulary/src/keywords/r702_41a_affinity.rs:16; `THIS.costs_less` at crates/vocabulary/src/terms/this.rs:100
Why: undaunted spells "cost {1} less for each opponent" and build a `RuleChange` with `CostReduction` and a `CostAmount` by hand. `THIS.costs_less` says the same in one line, as affinity does.

Before: `vec![terms::Modification::Rule(terms::RuleChange { target: terms::Target::event::<Cast>(), change: terms::Change::CostReduction { amount: terms::CostAmount { mana: cost![1], per: Some(terms::Count::Matching(player() & controlled_by(OPPONENT))) } } })]`
After: `modifications![THIS.costs_less(cost![1] * count(player() & controlled_by(OPPONENT)))]`
