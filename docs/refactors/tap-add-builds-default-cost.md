# `tap_add` builds `(Cost::default(), tap_this())` where `tap_this()` would do

Seen: 2026-12-27, b10fix job (brief item 5)
Where: crates/vocabulary/src/card_text/abilities.rs:125-133 (`tap_add`); `tap_this` at crates/vocabulary/src/card_text/abilities.rs:81-83
Why: `tap_add` writes its cost as a two-tuple starting from an empty mana cost, `ActivationCost::from((logic::Cost::default(), tap_this()))`. `tap_this()` alone already converts (`impl From<terms::PermanentActivation> for ActivationCost`, terms/activation_cost.rs), so the default mana part is dead weight a reader must decode.

Before: `cost: terms::ActivationCost::from((logic::Cost::default(), tap_this()))`
After: `cost: tap_this().into()`
