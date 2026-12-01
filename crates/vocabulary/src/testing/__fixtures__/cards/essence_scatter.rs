use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::creature_spell;
use crate::testing;

pub const ESSENCE_SCATTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Essence Scatter",
    definition: || {
        cards::instant("Essence Scatter", cost![1, U])
            .spell(card_text::counter(card_text::target(1, creature_spell())))
    },
};
