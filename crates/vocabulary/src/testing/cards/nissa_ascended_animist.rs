use crate::prelude::*;

pub const NISSA_ASCENDED_ANIMIST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Nissa, Ascended Animist",
    definition: || {
        cards::planeswalker(
            "Nissa, Ascended Animist",
            logic::Cost {
                generic: 3,
                green: 2,
                ..logic::Cost::default()
            }
            .with_phyrexian(terms::Color::Green)
            .with_phyrexian(terms::Color::Green),
            7,
        )
        .supertype(terms::Supertype::Legendary)
        .subtype(NISSA)
        .keyword(compleated())
    },
};
// no test_usage necessary
