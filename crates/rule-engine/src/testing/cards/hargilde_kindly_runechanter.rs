use crate::testing::prelude::*;

pub const HARGILDE_KINDLY_RUNECHANTER: Card = Card {
    name: TestCardName("Hargilde, Kindly Runechanter"),
    definition: || {
        card! {
            cards::creature("Hargilde, Kindly Runechanter", cost![2, W, U], pt!(2, 3))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::HUMAN);
            friends_forever(),
        }
    },
};
