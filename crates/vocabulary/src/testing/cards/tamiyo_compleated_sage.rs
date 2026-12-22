use crate::prelude::*;

pub const TAMIYO_COMPLEATED_SAGE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tamiyo, Compleated Sage",
    definition: || {
        cards::planeswalker(
            "Tamiyo, Compleated Sage",
            logic::Cost {
                generic: 2,
                green: 2,
                blue: 1,
                phyrexian: Some(terms::Color::Green),
                ..logic::Cost::default()
            },
            5,
        )
        .supertype(terms::Supertype::Legendary)
        .subtype(TAMYIO)
    },
};
// no test_usage necessary
