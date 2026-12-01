use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::creature;
use crate::terms;
use crate::testing;

pub const SEA_KINGS_BLESSING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sea Kings' Blessing",
    definition: || {
        cards::instant("Sea Kings' Blessing", cost![U])
            .spell(card_text::target(1, creature()).become_color(terms::Color::Blue))
    },
};
