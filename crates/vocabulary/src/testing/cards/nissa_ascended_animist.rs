use crate::prelude::*;

pub const NISSA_ASCENDED_ANIMIST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Nissa, Ascended Animist",
    definition: || {
        cards::planeswalker(
            "Nissa, Ascended Animist",
            logic::Mana {
                generic: 3,
                green: 2,
                ..logic::Mana::default()
            }
            .with_phyrexian(terms::Color::Green)
            .with_phyrexian(terms::Color::Green),
            7,
        )
        .supertype(LEGENDARY)
        .subtype(NISSA)
        .keyword(compleated())
    },
};
// no test_usage necessary
