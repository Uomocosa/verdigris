# PaymentChoice is an enum with one variant

Seen: 2026-12-23, review of milestone m2 (report-review-m2.md, Refactor 5)
Where: crates/rule-engine/src/stack/__basic__/enums.rs:4-8; destructured at crates/rule-engine/src/rule_interpreters/datalog/solver.rs:1392
Why: the enum has one variant, `MayPay`, so the match is always irrefutable and the enum adds nothing. A struct says the same.

Before: `pub enum PaymentChoice { MayPay { colors: Vec<terms::Color>, with: terms::CastCostPart } }` and `let stack::PaymentChoice::MayPay { colors, with } = kind;`
After: `pub struct PaymentChoice { pub colors: Vec<terms::Color>, pub with: terms::CastCostPart }` and `let stack::PaymentChoice { colors, with } = kind;`. Keep it in `__basic__` (role file, no behaviour).
