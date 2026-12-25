# `search_outputs` repeats the body of `spell_of`

Seen: 2026-12-25, advisor report 2 (Refactor 4)
Where: crates/rule-engine/mtds/effect_performer/search_outputs.rs:27-31; crates/rule-engine/mtds/effect_performer/spell_of.rs:8-15
Why: both read `SPELL_OR_ABILITY` from the context event and fall back to `context.source`. A change to how the spell or ability is found must be made in both places.

Before: `let spell = context.event.arg(events::AbilityContext::SPELL_OR_ABILITY).and_then(|value| value.entity()).unwrap_or(source);` in search_outputs.
After: `let spell = performer.spell_of(context);` (the `EffectPerformer` method at crates/rule-engine/src/rules/effect_performer.rs:215).
