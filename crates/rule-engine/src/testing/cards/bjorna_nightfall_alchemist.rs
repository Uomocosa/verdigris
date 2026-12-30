use crate::testing::prelude::*;

pub const BJORNA_NIGHTFALL_ALCHEMIST: Card = Card {
    name: TestCardName("Bjorna, Nightfall Alchemist"),
    definition: || {
        card! {
            cards::creature("Bjorna, Nightfall Alchemist", cost![U, R], pt!(1, 3))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::HUMAN);
            friends_forever(),
        }
    },
};
