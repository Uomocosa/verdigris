use crate::testing::prelude::*;

pub const AKROMA_VISION_OF_IXIDOR: Card = Card {
    name: TestCardName("Akroma, Vision of Ixidor"),
    definition: || {
        card! {
            cards::creature("Akroma, Vision of Ixidor", cost![5, W, W], pt!(6, 6))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::ANGEL);
            flying(),
            first_strike(),
            vigilance(),
            trample(),
            partner(),
        }
    },
};
