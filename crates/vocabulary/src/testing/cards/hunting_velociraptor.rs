use crate::prelude::*;

pub const HUNTING_VELOCIRAPTOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Hunting Velociraptor",
    definition: || {
        card! {
            cards::creature("Hunting Velociraptor", cost![2, R], pt!(3, 2))
                .subtype(DINOSAUR);
            first_strike(),
            all(spell() & subtype(DINOSAUR) & controlled_by(YOU)).gain(prowl(cost![2, R]))
        }
    },
};
// no test_usage necessary
