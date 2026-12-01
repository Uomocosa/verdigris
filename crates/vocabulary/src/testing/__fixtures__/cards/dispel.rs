use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::instant_spell;
use crate::testing;

pub const DISPEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dispel",
    definition: || {
        cards::instant("Dispel", cost![U])
            .spell(card_text::counter(card_text::target(1, instant_spell())))
    },
};
