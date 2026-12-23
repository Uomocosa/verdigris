use crate::prelude::*;

pub const SPACE_BELEREN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Space Beleren",
    definition: || {
        card! {
            cards::planeswalker("Space Beleren", cost![2, W, U], 3)
                .supertype(terms::Supertype::Legendary)
                .subtype(JACE);
            space_sculptor(),
        }
    },
};
// no test_usage necessary
