use crate::prelude::*;
pub const ESSENCE_SCATTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Essence Scatter",
    definition: || {
        cards::instant("Essence Scatter", cost![1, U])
            .spell(card_text::counter(card_text::target(1, creature_spell())))
    },
};
