# ApplyModification for players is handled in the general loop, for objects elsewhere

Seen: 2026-12-24, review of milestone m3 (report-review-m3.md, Refactor 1)
Where: crates/rule-engine/mtds/effect_performer/perform.rs:47-63 (player case in the general loop); crates/rule-engine/mtds/effect_performer/perform_continuous_effects.rs:8 (object case)
Why: one rule with two cases in two places. A reader has to read both to know what `ApplyModification` does.

Before: `if let EffectKind::ApplyModification(..) = &kind && effect.target.is_none() && .. { for player in &affected { outputs.push(.. ApplyModification ..) } continue; }` in perform.rs.
After: the player case moved into `perform_continuous_effects`, next to the object case.
