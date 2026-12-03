use crate::prelude::*;
pub const SPIRIT_OF_THE_LABYRINTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spirit of the Labyrinth",
    definition: || {
        card! {
            cards::creature("Spirit of the Labyrinth", cost![1, W], pt!(3, 1))
                .subtype(SPIRIT);
            all(PLAYER).limit_draws_per_turn(1),
        }
    },
};
// no test_usage necessary
