use crate::prelude::*;
pub const DISPEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dispel",
    definition: || {
        cards::instant("Dispel", cost![U])
            .spell(card_text::counter(card_text::target(1, instant_spell())))
    },
};
