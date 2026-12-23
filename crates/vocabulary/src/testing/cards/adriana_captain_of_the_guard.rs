use crate::prelude::*;
pub const ADRIANA_CAPTAIN_OF_THE_GUARD: testing::ReferenceCard = testing::ReferenceCard {
    name: "Adriana, Captain of the Guard",
    definition: || {
        card! {
            cards::creature("Adriana, Captain of the Guard", cost![3, R, W], pt!(4, 4))
                .supertype(terms::Supertype::Legendary)
                .subtype(HUMAN)
                .subtype(KNIGHT);
            keywords::melee(),
            all(another_creature() & controlled_by(YOU)).gain(keywords::melee()),
        }
    },
};
// no test_usage necessary
