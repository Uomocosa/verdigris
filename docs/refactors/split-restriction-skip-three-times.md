# The `is_split` skip for `Cast` restrictions is written three times

Seen: 2026-12-27, kr4 milestone review (report-advisor, Refactor 1), recorded by the b10fix job
Where: crates/rule-engine/mtds/rules/holder_changes.rs:17-26; crates/rule-engine/mtds/solver/holder_changes.rs:36-45; crates/rule-engine/mtds/solver/compile_card_restrictions.rs:35-45
Why: the same condition — target is `Cast`, the change is a `Restrict`, the holder is the spell and its definition `is_split` — is spelled out in the Rust evaluator, the solver holder walk and the solver compiler. A change to when a split card's own restrictions are skipped must be made in three places, and the three can drift apart (see the known bug in `r601_2a_cast.rs` # Notes).

Before: `if target == Cast && matches!(change, Restrict { .. }) && reference == SPELL.into() && answers.definitions.get(entity).is_ok_and(CardDefinition::is_split) { continue; }` written three times, with a fourth near-copy spelling the same test in `compile_card_restrictions`.
After: one named question on `Rules`, e.g. `answers.skips_split_cast_restriction(definition, holder) -> bool`, called from all three places.
