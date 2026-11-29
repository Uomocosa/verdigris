use crate::testing::prelude::*;

pub const SPIRIT_OF_THE_LABYRINTH: Card = Card {
    name: TestCardName("Spirit of the Labyrinth"),
    definition: || {
        card! {
            cards::creature("Spirit of the Labyrinth", cost![1, W], pt!(3, 1))
                .subtype(cards::SPIRIT);
            all(PLAYER).limit_draws_per_turn(1),
        }
    },
};
