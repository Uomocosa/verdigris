use crate::prelude::*;

pub const TAMIYO_COMPLEATED_SAGE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tamiyo, Compleated Sage",
    definition: || {
        cards::planeswalker(
            "Tamiyo, Compleated Sage",
            logic::Cost {
                generic: 2,
                green: 1,
                blue: 1,
                ..logic::Cost::default()
            }
            .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue),
            5,
        )
        .supertype(terms::Supertype::Legendary)
        .subtype(TAMYIO)
        .keyword(compleated())
    },
};
// no test_usage necessary
